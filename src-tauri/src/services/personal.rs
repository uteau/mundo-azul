//! Personal: guías (uno puede ser el dueño) y trabajadores con su sueldo
//! diario por vigencias (RF-05, RF-06, RN-25, RN-27, RN-42, RN-44).
//! Ver docs/02-diseno.md.

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::domain::vigencia::{Vigencia, VigenciaInput};
use crate::error::{AppError, AppResult};
use crate::services::vigencias::{self, TipoVigencia};

/// Rol de una persona. Se fija al crearla y no cambia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rol {
    Guia,
    Trabajador,
}

impl Rol {
    fn sql(self) -> &'static str {
        match self {
            Rol::Guia => "guia",
            Rol::Trabajador => "trabajador",
        }
    }

    fn desde_sql(s: &str) -> Rol {
        if s == "guia" {
            Rol::Guia
        } else {
            Rol::Trabajador
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Persona {
    pub id: i64,
    pub nombre: String,
    pub rol: Rol,
    pub es_dueno: bool,
    pub activo: bool,
    /// Sueldo diario vigente a la fecha pedida (hoy en el listado). Solo
    /// trabajadores; `None` si no tiene uno definido.
    pub sueldo_hoy: Option<i64>,
}

/// Crear (`id: None`) o editar una persona. Al editar, `rol` debe ser el
/// mismo con que se creó.
#[derive(Debug, Clone, Deserialize)]
pub struct PersonaInput {
    pub id: Option<i64>,
    pub nombre: String,
    pub rol: Rol,
    pub es_dueno: bool,
}

/// Personas por nombre, opcionalmente de un solo rol. Sin
/// `incluir_inactivos`, solo las que se ofrecen en registros nuevos (RN-44).
pub fn personal_listar(
    conn: &Connection,
    rol: Option<Rol>,
    incluir_inactivos: bool,
    hoy: NaiveDate,
) -> AppResult<Vec<Persona>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, rol, es_dueno, activo FROM personal
         WHERE (?1 IS NULL OR rol = ?1) AND (activo = 1 OR ?2)
         ORDER BY nombre COLLATE NOCASE",
    )?;
    let filas = stmt
        .query_map(params![rol.map(Rol::sql), incluir_inactivos], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, bool>(3)?,
                r.get::<_, bool>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    filas
        .into_iter()
        .map(|(id, nombre, rol, es_dueno, activo)| {
            let rol = Rol::desde_sql(&rol);
            let sueldo_hoy = match rol {
                Rol::Trabajador => {
                    vigencias::vigente_opcional(conn, TipoVigencia::Sueldo, id, hoy)?
                }
                Rol::Guia => None,
            };
            Ok(Persona {
                id,
                nombre,
                rol,
                es_dueno,
                activo,
                sueldo_hoy,
            })
        })
        .collect()
}

/// Crea o edita una persona. Devuelve su id.
///
/// RN-27: solo un guía puede ser dueño y hay como máximo uno; la marca solo
/// se pone o se quita en un guía sin asignaciones ni bonos.
pub fn personal_guardar(conn: &Connection, input: PersonaInput) -> AppResult<i64> {
    let nombre = input.nombre.trim();
    if nombre.is_empty() {
        return Err(AppError::validacion(
            "nombre",
            "Escribe el nombre de la persona.",
        ));
    }
    if input.es_dueno && input.rol != Rol::Guia {
        return Err(AppError::validacion(
            "es_dueno",
            "Solo un guía puede ser el dueño.",
        ));
    }
    if input.es_dueno {
        let otro: Option<(i64, String)> = conn
            .query_row(
                "SELECT id, nombre FROM personal WHERE es_dueno = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((otro_id, otro_nombre)) = otro {
            if Some(otro_id) != input.id {
                return Err(AppError::validacion(
                    "es_dueno",
                    format!("«{otro_nombre}» ya es el dueño; solo puede haber uno. Quítale la marca primero."),
                ));
            }
        }
    }
    match input.id {
        None => {
            conn.execute(
                "INSERT INTO personal (nombre, rol, es_dueno) VALUES (?1, ?2, ?3)",
                params![nombre, input.rol.sql(), input.es_dueno],
            )?;
            Ok(conn.last_insert_rowid())
        }
        Some(id) => {
            let actual = leer(conn, id)?;
            if actual.rol != input.rol {
                return Err(AppError::validacion(
                    "rol",
                    "El rol de una persona no cambia después de crearla. Si ahora cumple otro rol, créala de nuevo con ese rol.",
                ));
            }
            if actual.es_dueno != input.es_dueno && tiene_asignaciones_o_bonos(conn, id)? {
                return Err(AppError::validacion(
                    "es_dueno",
                    format!(
                        "«{}» ya tiene asignaciones o bonos registrados; la marca de dueño solo se cambia en un guía sin registros.",
                        actual.nombre
                    ),
                ));
            }
            conn.execute(
                "UPDATE personal SET nombre = ?1, es_dueno = ?2 WHERE id = ?3",
                params![nombre, input.es_dueno, id],
            )?;
            Ok(id)
        }
    }
}

/// Activa o desactiva una persona. Desactivada, no se ofrece en registros
/// nuevos pero conserva sus registros y sueldos (RN-44).
pub fn personal_set_activo(conn: &Connection, id: i64, activo: bool) -> AppResult<()> {
    let cambiadas = conn.execute(
        "UPDATE personal SET activo = ?1 WHERE id = ?2",
        params![activo, id],
    )?;
    if cambiadas == 0 {
        return Err(persona_no_existe());
    }
    Ok(())
}

/// RN-42: elimina una persona sin asignaciones, días trabajados ni bonos,
/// junto con sus sueldos. Con registros se rechaza: solo se puede desactivar.
pub fn personal_eliminar(conn: &mut Connection, id: i64) -> AppResult<()> {
    let tx = conn.transaction()?;
    let persona = leer(&tx, id)?;
    let con_registros: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM asignacion WHERE guia_id = ?1)
             OR EXISTS (SELECT 1 FROM dia_trabajado WHERE personal_id = ?1)
             OR EXISTS (SELECT 1 FROM bono WHERE personal_id = ?1)",
        [id],
        |r| r.get(0),
    )?;
    if con_registros {
        return Err(AppError::conflicto(format!(
            "«{}» tiene registros (asignaciones, días trabajados o bonos) y no se puede eliminar; desactívala para que no se ofrezca más.",
            persona.nombre
        )));
    }
    vigencias::eliminar_de(&tx, TipoVigencia::Sueldo, id)?;
    tx.execute("DELETE FROM personal WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(())
}

// Sueldos diarios: delegan en el mecanismo común de `vigencias`.

/// Sueldos del trabajador, del más reciente al más antiguo.
pub fn sueldos_listar(conn: &Connection, personal_id: i64) -> AppResult<Vec<Vigencia>> {
    vigencias::listar(conn, TipoVigencia::Sueldo, personal_id)
}

/// Agrega o corrige una vigencia de sueldo diario. Solo trabajadores.
pub fn sueldo_guardar(conn: &Connection, personal_id: i64, input: VigenciaInput) -> AppResult<i64> {
    let persona = leer(conn, personal_id)?;
    if persona.rol != Rol::Trabajador {
        return Err(AppError::validacion(
            "personal_id",
            format!(
                "«{}» es guía: los guías ganan por comisión, no por sueldo diario.",
                persona.nombre
            ),
        ));
    }
    vigencias::guardar(conn, TipoVigencia::Sueldo, personal_id, &input)
}

pub fn sueldo_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    vigencias::eliminar(conn, TipoVigencia::Sueldo, id)
}

/// RN-25: sueldo diario vigente a `fecha`; error que pide definirlo si no hay.
pub fn sueldo_vigente(conn: &Connection, personal_id: i64, fecha: NaiveDate) -> AppResult<i64> {
    vigencias::vigente(
        conn,
        TipoVigencia::Sueldo,
        personal_id,
        fecha,
        "personal_id",
    )
}

struct Fila {
    nombre: String,
    rol: Rol,
    es_dueno: bool,
}

fn leer(conn: &Connection, id: i64) -> AppResult<Fila> {
    conn.query_row(
        "SELECT nombre, rol, es_dueno FROM personal WHERE id = ?1",
        [id],
        |r| {
            Ok(Fila {
                nombre: r.get(0)?,
                rol: Rol::desde_sql(&r.get::<_, String>(1)?),
                es_dueno: r.get(2)?,
            })
        },
    )
    .optional()?
    .ok_or_else(persona_no_existe)
}

fn tiene_asignaciones_o_bonos(conn: &Connection, id: i64) -> AppResult<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM asignacion WHERE guia_id = ?1)
             OR EXISTS (SELECT 1 FROM bono WHERE personal_id = ?1)",
        [id],
        |r| r.get(0),
    )?)
}

fn persona_no_existe() -> AppError {
    AppError::no_encontrado("La persona ya no existe.")
}

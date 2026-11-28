//! Personal: guías (uno puede ser el dueño) y trabajadores con su sueldo
//! diario por vigencias (RF-05, RF-06, RN-25, RN-27, RN-42, RN-44).
//! Ver docs/02-diseno.md.

use chrono::NaiveDate;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef};
use rusqlite::{params, Connection, OptionalExtension, ToSql};
use serde::{Deserialize, Serialize};

use crate::domain::vigencia::{Vigencia, VigenciaInput};
use crate::domain::{fecha, monto};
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
}

impl ToSql for Rol {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.sql().into())
    }
}

/// Un valor desconocido en la columna `rol` es una falla de la base (error
/// interno), no un trabajador.
impl FromSql for Rol {
    fn column_result(valor: ValueRef<'_>) -> FromSqlResult<Self> {
        match valor.as_str()? {
            "guia" => Ok(Rol::Guia),
            "trabajador" => Ok(Rol::Trabajador),
            otro => Err(FromSqlError::Other(
                format!("rol desconocido «{otro}»").into(),
            )),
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
        .query_map(params![rol, incluir_inactivos], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Rol>(2)?,
                r.get::<_, bool>(3)?,
                r.get::<_, bool>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    filas
        .into_iter()
        .map(|(id, nombre, rol, es_dueno, activo)| {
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
                params![nombre, input.rol, input.es_dueno],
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
    activo: bool,
}

fn leer(conn: &Connection, id: i64) -> AppResult<Fila> {
    conn.query_row(
        "SELECT nombre, rol, es_dueno, activo FROM personal WHERE id = ?1",
        [id],
        |r| {
            Ok(Fila {
                nombre: r.get(0)?,
                rol: r.get(1)?,
                es_dueno: r.get(2)?,
                activo: r.get(3)?,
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

// Días trabajados (RF-08, RN-28, RN-29): un trabajador, una fecha, un monto.

/// Un día trabajado guardado.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiaTrabajado {
    pub id: i64,
    pub personal_id: i64,
    pub personal_nombre: String,
    pub fecha: NaiveDate,
    pub monto: i64,
}

/// Un trabajador marcado en el día, con el monto (propuesto o editado).
#[derive(Debug, Clone, Deserialize)]
pub struct DiaTrabajadoInput {
    pub personal_id: i64,
    pub monto: i64,
}

/// Registra los días trabajados de `fecha` en una transacción. Devuelve sus ids.
pub fn dias_trabajados_registrar(
    conn: &mut Connection,
    fecha: NaiveDate,
    entradas: &[DiaTrabajadoInput],
    hoy: NaiveDate,
) -> AppResult<Vec<i64>> {
    fecha::no_futura("fecha", fecha, hoy)?;
    let tx = conn.transaction()?;
    let mut ids = Vec::with_capacity(entradas.len());
    for (i, e) in entradas.iter().enumerate() {
        let persona = leer(&tx, e.personal_id)?;
        if persona.rol != Rol::Trabajador {
            return Err(AppError::validacion(
                "personal_id",
                format!(
                    "«{}» es guía: solo los trabajadores tienen días trabajados.",
                    persona.nombre
                ),
            ));
        }
        if !persona.activo {
            return Err(AppError::validacion(
                "personal_id",
                format!(
                    "«{}» está desactivado y no se le pueden registrar días nuevos.",
                    persona.nombre
                ),
            ));
        }
        monto_no_negativo(e.monto)?;
        let repetido = entradas[..i].iter().any(|o| o.personal_id == e.personal_id);
        let ya_registrado: bool = tx.query_row(
            "SELECT EXISTS (SELECT 1 FROM dia_trabajado WHERE personal_id = ?1 AND fecha = ?2)",
            params![e.personal_id, fecha],
            |r| r.get(0),
        )?;
        if repetido || ya_registrado {
            return Err(AppError::validacion(
                "personal_id",
                format!(
                    "«{}» ya tiene un día trabajado el {}; edita ese registro en vez de agregar otro.",
                    persona.nombre,
                    fecha.format("%d-%m-%Y")
                ),
            ));
        }
        // RN-25: sin sueldo vigente no hay día trabajado, aunque se edite el monto.
        sueldo_vigente(&tx, e.personal_id, fecha)?;
        tx.execute(
            "INSERT INTO dia_trabajado (personal_id, fecha, monto) VALUES (?1, ?2, ?3)",
            params![e.personal_id, fecha, e.monto],
        )?;
        ids.push(tx.last_insert_rowid());
    }
    tx.commit()?;
    Ok(ids)
}

/// Corrige el monto de un día trabajado (la persona y la fecha no cambian:
/// para eso se elimina y se vuelve a marcar).
pub fn dia_trabajado_actualizar(conn: &Connection, id: i64, monto: i64) -> AppResult<()> {
    monto_no_negativo(monto)?;
    let cambiadas = conn.execute(
        "UPDATE dia_trabajado SET monto = ?1 WHERE id = ?2",
        params![monto, id],
    )?;
    if cambiadas == 0 {
        return Err(dia_trabajado_no_existe());
    }
    Ok(())
}

pub fn dia_trabajado_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    if conn.execute("DELETE FROM dia_trabajado WHERE id = ?1", [id])? == 0 {
        return Err(dia_trabajado_no_existe());
    }
    Ok(())
}

fn dia_trabajado_no_existe() -> AppError {
    AppError::no_encontrado("El día trabajado ya no existe.")
}

/// Días trabajados entre `desde` y `hasta` (inclusive; `None` no limita),
/// por fecha y nombre.
pub fn dias_trabajados_listar(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    personal_id: Option<i64>,
) -> AppResult<Vec<DiaTrabajado>> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.personal_id, p.nombre, d.fecha, d.monto
         FROM dia_trabajado d JOIN personal p ON p.id = d.personal_id
         WHERE (?1 IS NULL OR d.fecha >= ?1) AND (?2 IS NULL OR d.fecha <= ?2) AND (?3 IS NULL OR d.personal_id = ?3)
         ORDER BY d.fecha, p.nombre COLLATE NOCASE",
    )?;
    let filas = stmt
        .query_map(params![desde, hasta, personal_id], |r| {
            Ok(DiaTrabajado {
                id: r.get(0)?,
                personal_id: r.get(1)?,
                personal_nombre: r.get(2)?,
                fecha: r.get(3)?,
                monto: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(filas)
}

/// Un trabajador que se ofrece para marcar en el día, con su sueldo vigente a
/// esa fecha como monto propuesto (`None` si no tiene uno definido).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrabajadorDelDia {
    pub personal_id: i64,
    pub nombre: String,
    pub monto_propuesto: Option<i64>,
}

/// Trabajadores activos (RN-44) con el sueldo vigente a `fecha` (RN-25).
pub fn trabajadores_del_dia(
    conn: &Connection,
    fecha: NaiveDate,
) -> AppResult<Vec<TrabajadorDelDia>> {
    Ok(personal_listar(conn, Some(Rol::Trabajador), false, fecha)?
        .into_iter()
        .map(|p| TrabajadorDelDia {
            personal_id: p.id,
            nombre: p.nombre,
            monto_propuesto: p.sueldo_hoy,
        })
        .collect())
}

fn monto_no_negativo(monto: i64) -> AppResult<()> {
    if monto < 0 {
        return Err(AppError::validacion(
            "monto",
            "El monto del día trabajado no puede ser negativo.",
        ));
    }
    Ok(())
}

// Bonos (RF-09, RN-27, RN-30): manuales, por persona y día.

/// Un bono guardado.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bono {
    pub id: i64,
    pub personal_id: i64,
    pub personal_nombre: String,
    pub rol: Rol,
    pub fecha: NaiveDate,
    pub monto: i64,
    pub nota: Option<String>,
}

/// Crear (`id: None`) o editar un bono.
#[derive(Debug, Clone, Deserialize)]
pub struct BonoInput {
    pub id: Option<i64>,
    pub personal_id: i64,
    pub fecha: NaiveDate,
    pub monto: i64,
    pub nota: Option<String>,
}

/// Crea o edita un bono. Se imputa a su `fecha`, no al día en que se ingresa.
///
/// RN-27: el dueño no recibe bonos. RN-44: una persona desactivada no recibe
/// bonos nuevos, pero los que ya tiene se pueden corregir.
pub fn bono_guardar(conn: &Connection, input: BonoInput, hoy: NaiveDate) -> AppResult<i64> {
    fecha::no_futura("fecha", input.fecha, hoy)?;
    let persona = leer(conn, input.personal_id)?;
    if persona.es_dueno {
        return Err(AppError::validacion(
            "personal_id",
            format!("«{}» es el dueño y no recibe bonos.", persona.nombre),
        ));
    }
    if !persona.activo {
        let persona_previa: Option<i64> = match input.id {
            Some(id) => conn
                .query_row("SELECT personal_id FROM bono WHERE id = ?1", [id], |r| {
                    r.get(0)
                })
                .optional()?,
            None => None,
        };
        if persona_previa != Some(input.personal_id) {
            return Err(AppError::validacion(
                "personal_id",
                format!(
                    "«{}» está desactivado y no se le pueden dar bonos nuevos.",
                    persona.nombre
                ),
            ));
        }
    }
    monto::positivo("El monto del bono", input.monto)?;
    let nota = input
        .nota
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty());
    match input.id {
        None => {
            conn.execute(
                "INSERT INTO bono (personal_id, fecha, monto, nota) VALUES (?1, ?2, ?3, ?4)",
                params![input.personal_id, input.fecha, input.monto, nota],
            )?;
            Ok(conn.last_insert_rowid())
        }
        Some(id) => {
            let cambiadas = conn.execute(
                "UPDATE bono SET personal_id = ?1, fecha = ?2, monto = ?3, nota = ?4 WHERE id = ?5",
                params![input.personal_id, input.fecha, input.monto, nota, id],
            )?;
            if cambiadas == 0 {
                return Err(bono_no_existe());
            }
            Ok(id)
        }
    }
}

/// Bonos entre `desde` y `hasta` (inclusive; `None` no limita), por fecha y
/// nombre.
pub fn bonos_listar(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    personal_id: Option<i64>,
) -> AppResult<Vec<Bono>> {
    let mut stmt = conn.prepare(
        "SELECT b.id, b.personal_id, p.nombre, p.rol, b.fecha, b.monto, b.nota
         FROM bono b JOIN personal p ON p.id = b.personal_id
         WHERE (?1 IS NULL OR b.fecha >= ?1) AND (?2 IS NULL OR b.fecha <= ?2) AND (?3 IS NULL OR b.personal_id = ?3)
         ORDER BY b.fecha, p.nombre COLLATE NOCASE, b.id",
    )?;
    let filas = stmt
        .query_map(params![desde, hasta, personal_id], |r| {
            Ok(Bono {
                id: r.get(0)?,
                personal_id: r.get(1)?,
                personal_nombre: r.get(2)?,
                rol: r.get(3)?,
                fecha: r.get(4)?,
                monto: r.get(5)?,
                nota: r.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(filas)
}

pub fn bono_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    if conn.execute("DELETE FROM bono WHERE id = ?1", [id])? == 0 {
        return Err(bono_no_existe());
    }
    Ok(())
}

fn bono_no_existe() -> AppError {
    AppError::no_encontrado("El bono ya no existe.")
}

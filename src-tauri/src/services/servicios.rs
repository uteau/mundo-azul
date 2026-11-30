//! Servicios con sus precios y comisiones por vigencia (RF-01–04, RN-22,
//! RN-23, RN-25, RN-42, RN-44). Ver docs/02-diseno.md.

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::domain::vigencia::{Vigencia, VigenciaInput};
use crate::error::{AppError, AppResult};
use crate::services::vigencias::{self, TipoVigencia};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Servicio {
    pub id: i64,
    pub nombre: String,
    pub activo: bool,
    /// Precio vigente a la fecha pedida (hoy en el listado), si hay.
    pub precio_hoy: Option<i64>,
    /// Comisión vigente a la fecha pedida, si hay.
    pub comision_hoy: Option<i64>,
}

/// Crear (`id: None`) o renombrar un servicio.
#[derive(Debug, Clone, Deserialize)]
pub struct ServicioInput {
    pub id: Option<i64>,
    pub nombre: String,
}

/// Servicios por nombre, con su precio y comisión vigentes a `hoy` (RF-04).
/// Sin `incluir_inactivos`, solo los que se ofrecen en registros nuevos
/// (RN-44).
pub fn servicios_listar(
    conn: &Connection,
    incluir_inactivos: bool,
    hoy: NaiveDate,
) -> AppResult<Vec<Servicio>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, activo FROM servicio
         WHERE activo = 1 OR ?1
         ORDER BY nombre COLLATE NOCASE",
    )?;
    let filas = stmt
        .query_map([incluir_inactivos], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    filas
        .into_iter()
        .map(|(id, nombre, activo)| {
            Ok(Servicio {
                id,
                nombre,
                activo,
                precio_hoy: vigencias::vigente_opcional(conn, TipoVigencia::Precio, id, hoy)?,
                comision_hoy: vigencias::vigente_opcional(conn, TipoVigencia::Comision, id, hoy)?,
            })
        })
        .collect()
}

/// Crea o renombra un servicio. El nombre es obligatorio y no se repite
/// (sin distinguir mayúsculas). Devuelve su id.
pub fn servicio_guardar(conn: &Connection, input: ServicioInput) -> AppResult<i64> {
    let nombre = input.nombre.trim();
    if nombre.is_empty() {
        return Err(AppError::validacion(
            "nombre",
            "Escribe el nombre del servicio.",
        ));
    }
    let repetido: Option<i64> = conn
        .query_row(
            "SELECT id FROM servicio WHERE nombre = ?1 COLLATE NOCASE",
            [nombre],
            |r| r.get(0),
        )
        .optional()?;
    if repetido.is_some() && repetido != input.id {
        return Err(AppError::validacion(
            "nombre",
            format!("Ya existe un servicio llamado «{nombre}»."),
        ));
    }
    match input.id {
        None => {
            conn.execute("INSERT INTO servicio (nombre) VALUES (?1)", [nombre])?;
            Ok(conn.last_insert_rowid())
        }
        Some(id) => {
            let cambiados = conn.execute(
                "UPDATE servicio SET nombre = ?1 WHERE id = ?2",
                params![nombre, id],
            )?;
            if cambiados == 0 {
                return Err(servicio_no_existe());
            }
            Ok(id)
        }
    }
}

/// Activa o desactiva un servicio. Desactivado, no se ofrece en registros
/// nuevos pero conserva sus registros y vigencias (RN-44).
pub fn servicio_set_activo(conn: &Connection, id: i64, activo: bool) -> AppResult<()> {
    let cambiados = conn.execute(
        "UPDATE servicio SET activo = ?1 WHERE id = ?2",
        params![activo, id],
    )?;
    if cambiados == 0 {
        return Err(servicio_no_existe());
    }
    Ok(())
}

/// RN-42: elimina un servicio sin ventas ni asignaciones, junto con sus
/// precios y comisiones. Con registros se rechaza: solo se puede desactivar.
pub fn servicio_eliminar(conn: &mut Connection, id: i64) -> AppResult<()> {
    let tx = conn.transaction()?;
    let nombre: String = tx
        .query_row("SELECT nombre FROM servicio WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .optional()?
        .ok_or_else(servicio_no_existe)?;
    let con_registros: bool = tx.query_row(
        "SELECT EXISTS (SELECT 1 FROM venta_item WHERE servicio_id = ?1)
             OR EXISTS (SELECT 1 FROM asignacion WHERE servicio_id = ?1)",
        [id],
        |r| r.get(0),
    )?;
    if con_registros {
        return Err(AppError::conflicto(format!(
            "«{nombre}» tiene ventas o asignaciones registradas y no se puede eliminar; desactívalo para que no se ofrezca más."
        )));
    }
    vigencias::eliminar_de(&tx, TipoVigencia::Precio, id)?;
    vigencias::eliminar_de(&tx, TipoVigencia::Comision, id)?;
    tx.execute("DELETE FROM servicio WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(())
}

// Precios y comisiones: delegan en el mecanismo común de `vigencias`.

/// Precios del servicio, del más reciente al más antiguo.
pub fn precios_listar(conn: &Connection, servicio_id: i64) -> AppResult<Vec<Vigencia>> {
    vigencias::listar(conn, TipoVigencia::Precio, servicio_id)
}

/// Agrega o corrige una vigencia de precio. Agregar no borra las anteriores.
pub fn precio_guardar(conn: &Connection, servicio_id: i64, input: VigenciaInput) -> AppResult<i64> {
    vigencias::guardar(conn, TipoVigencia::Precio, servicio_id, &input)
}

pub fn precio_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    vigencias::eliminar(conn, TipoVigencia::Precio, id)
}

/// RN-25: precio vigente a `fecha`; error que pide definirlo si no hay.
pub fn precio_vigente(conn: &Connection, servicio_id: i64, fecha: NaiveDate) -> AppResult<i64> {
    vigencias::vigente(
        conn,
        TipoVigencia::Precio,
        servicio_id,
        fecha,
        "servicio_id",
    )
}

/// Comisiones del servicio, de la más reciente a la más antigua.
pub fn comisiones_listar(conn: &Connection, servicio_id: i64) -> AppResult<Vec<Vigencia>> {
    vigencias::listar(conn, TipoVigencia::Comision, servicio_id)
}

/// Agrega o corrige una vigencia de comisión. Agregar no borra las anteriores.
pub fn comision_guardar(
    conn: &Connection,
    servicio_id: i64,
    input: VigenciaInput,
) -> AppResult<i64> {
    vigencias::guardar(conn, TipoVigencia::Comision, servicio_id, &input)
}

pub fn comision_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    vigencias::eliminar(conn, TipoVigencia::Comision, id)
}

/// RN-25: comisión vigente a `fecha`; error que pide definirla si no hay.
pub fn comision_vigente(conn: &Connection, servicio_id: i64, fecha: NaiveDate) -> AppResult<i64> {
    vigencias::vigente(
        conn,
        TipoVigencia::Comision,
        servicio_id,
        fecha,
        "servicio_id",
    )
}

fn servicio_no_existe() -> AppError {
    AppError::no_encontrado("El servicio ya no existe.")
}

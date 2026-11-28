//! Servicio de costos y categorías de costo (RF-20–22, RN-33–35).

use rusqlite::Connection;
use serde::Serialize;

use crate::error::AppResult;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CategoriaCosto {
    pub id: i64,
    pub nombre: String,
    /// Luz, agua y bencina: no se eliminan ni renombran (RN-34, RN-42).
    pub fija: bool,
    pub activa: bool,
}

/// Todas las categorías, las fijas primero y luego por nombre.
pub fn categorias_listar(conn: &Connection) -> AppResult<Vec<CategoriaCosto>> {
    let mut stmt = conn.prepare(
        "SELECT id, nombre, fija, activa FROM categoria_costo
         ORDER BY fija DESC, nombre COLLATE NOCASE",
    )?;
    let filas = stmt.query_map([], |r| {
        Ok(CategoriaCosto {
            id: r.get(0)?,
            nombre: r.get(1)?,
            fija: r.get(2)?,
            activa: r.get(3)?,
        })
    })?;
    Ok(filas.collect::<Result<_, _>>()?)
}

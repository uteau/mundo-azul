//! Servicio de costos y categorías de costo (RF-20–22, RN-33–35).

use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::domain::fecha;
use crate::error::{AppError, AppResult};
use crate::services::categorias::{self, Catalogo, Categoria};

pub type CategoriaCosto = Categoria;

const CATEGORIAS: Catalogo = Catalogo {
    tabla: "categoria_costo",
    col_activa: "activa",
    tiene_fija: true,
    tabla_registros: "costo",
    col_registro: "categoria_id",
    el_elemento: "La categoría",
    registros: "costos",
    falta: "Elija una categoría.",
};

/// Todas las categorías, las fijas primero y luego por nombre.
pub fn categorias_listar(conn: &Connection) -> AppResult<Vec<CategoriaCosto>> {
    categorias::listar(conn, &CATEGORIAS)
}

/// Crea (`id = None`) o renombra una categoría.
pub fn categoria_guardar(
    conn: &Connection,
    id: Option<i64>,
    nombre: &str,
) -> AppResult<CategoriaCosto> {
    categorias::guardar(conn, &CATEGORIAS, id, nombre)
}

/// Activa o desactiva una categoría, incluidas las fijas.
pub fn categoria_set_activa(conn: &Connection, id: i64, activa: bool) -> AppResult<CategoriaCosto> {
    categorias::set_activa(conn, &CATEGORIAS, id, activa)
}

/// Elimina una categoría sin costos; una fija o con costos se rechaza.
pub fn categoria_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    categorias::eliminar(conn, &CATEGORIAS, id)
}

/// Costo tal como lo envía el formulario. `id = None` crea uno nuevo.
#[derive(Debug, Clone, Deserialize)]
pub struct CostoInput {
    pub id: Option<i64>,
    /// Fecha de pago: el costo cuenta completo ese día (RN-35).
    pub fecha: NaiveDate,
    pub categoria_id: Option<i64>,
    pub monto: i64,
    pub descripcion: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Costo {
    pub id: i64,
    pub fecha: NaiveDate,
    pub categoria_id: i64,
    pub categoria_nombre: String,
    pub monto: i64,
    pub descripcion: Option<String>,
}

/// Filtros del listado; los extremos del rango son inclusivos.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FiltrosCostos {
    pub desde: Option<NaiveDate>,
    pub hasta: Option<NaiveDate>,
    pub categoria_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListadoCostos {
    /// Por fecha de pago, del más reciente al más antiguo.
    pub costos: Vec<Costo>,
    pub total: i64,
}

/// Registra un costo nuevo o actualiza uno existente.
pub fn costo_guardar(conn: &Connection, input: &CostoInput, hoy: NaiveDate) -> AppResult<Costo> {
    let anterior = input.id.map(|id| costo_obtener(conn, id)).transpose()?;
    fecha::no_futura("fecha", input.fecha, hoy)?;
    let categoria_id = categorias::validar_para_registro(
        conn,
        &CATEGORIAS,
        "categoria_id",
        input.categoria_id,
        anterior.map(|c| c.categoria_id),
    )?;
    if input.monto <= 0 {
        return Err(AppError::validacion(
            "monto",
            "El monto debe ser mayor que cero.",
        ));
    }
    let descripcion = input
        .descripcion
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty());
    let id = match input.id {
        Some(id) => {
            conn.execute(
                "UPDATE costo SET fecha = ?1, categoria_id = ?2, monto = ?3, descripcion = ?4
                 WHERE id = ?5",
                params![input.fecha, categoria_id, input.monto, descripcion, id],
            )?;
            id
        }
        None => {
            conn.execute(
                "INSERT INTO costo (fecha, categoria_id, monto, descripcion) VALUES (?1, ?2, ?3, ?4)",
                params![input.fecha, categoria_id, input.monto, descripcion],
            )?;
            conn.last_insert_rowid()
        }
    };
    costo_obtener(conn, id)
}

/// Elimina un costo (la pantalla pide confirmación antes).
pub fn costo_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    if conn.execute("DELETE FROM costo WHERE id = ?1", [id])? == 0 {
        return Err(AppError::no_encontrado("El costo no existe."));
    }
    Ok(())
}

/// Costos del rango y la categoría elegidos (cada filtro es opcional), con
/// su total (RF-22).
pub fn costos_listar(conn: &Connection, filtros: &FiltrosCostos) -> AppResult<ListadoCostos> {
    if let (Some(desde), Some(hasta)) = (filtros.desde, filtros.hasta) {
        if desde > hasta {
            return Err(AppError::validacion(
                "hasta",
                "El final del rango es anterior a su inicio.",
            ));
        }
    }
    let sql = format!(
        "{SELECT_COSTO}
         WHERE (?1 IS NULL OR c.fecha >= ?1) AND (?2 IS NULL OR c.fecha <= ?2)
           AND (?3 IS NULL OR c.categoria_id = ?3)
         ORDER BY c.fecha DESC, c.id DESC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let costos: Vec<Costo> = stmt
        .query_map(
            params![filtros.desde, filtros.hasta, filtros.categoria_id],
            fila_costo,
        )?
        .collect::<Result<_, _>>()?;
    let total = costos.iter().map(|c| c.monto).sum();
    Ok(ListadoCostos { costos, total })
}

fn costo_obtener(conn: &Connection, id: i64) -> AppResult<Costo> {
    conn.query_row(&format!("{SELECT_COSTO} WHERE c.id = ?1"), [id], fila_costo)
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => AppError::no_encontrado("El costo no existe."),
            otro => otro.into(),
        })
}

const SELECT_COSTO: &str = "SELECT c.id, c.fecha, c.categoria_id, k.nombre, c.monto, c.descripcion
     FROM costo c JOIN categoria_costo k ON k.id = c.categoria_id";

fn fila_costo(r: &rusqlite::Row<'_>) -> rusqlite::Result<Costo> {
    Ok(Costo {
        id: r.get(0)?,
        fecha: r.get(1)?,
        categoria_id: r.get(2)?,
        categoria_nombre: r.get(3)?,
        monto: r.get(4)?,
        descripcion: r.get(5)?,
    })
}

//! Servicio de otros ingresos y sus categorías: ingresos que no vienen de
//! vender un servicio de buceo (arriendo de equipos, carga de botellas, ...).

use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use crate::domain::fecha;
use crate::error::{AppError, AppResult};
use crate::services::categorias::{self, Catalogo, Categoria};

pub type CategoriaOtroIngreso = Categoria;

const CATEGORIAS: Catalogo = Catalogo {
    tabla: "categoria_otro_ingreso",
    col_activa: "activa",
    tiene_fija: false,
    tabla_registros: "otro_ingreso",
    col_registro: "categoria_id",
    el_elemento: "La categoría",
    registros: "otros ingresos",
    falta: "Elija una categoría.",
};

/// Todas las categorías, por nombre.
pub fn categorias_listar(conn: &Connection) -> AppResult<Vec<CategoriaOtroIngreso>> {
    categorias::listar(conn, &CATEGORIAS)
}

/// Crea (`id = None`) o renombra una categoría.
pub fn categoria_guardar(
    conn: &Connection,
    id: Option<i64>,
    nombre: &str,
) -> AppResult<CategoriaOtroIngreso> {
    categorias::guardar(conn, &CATEGORIAS, id, nombre)
}

/// Activa o desactiva una categoría.
pub fn categoria_set_activa(
    conn: &Connection,
    id: i64,
    activa: bool,
) -> AppResult<CategoriaOtroIngreso> {
    categorias::set_activa(conn, &CATEGORIAS, id, activa)
}

/// Elimina una categoría sin otros ingresos; una con registros se rechaza.
pub fn categoria_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    categorias::eliminar(conn, &CATEGORIAS, id)
}

/// Otro ingreso tal como lo envía el formulario. `id = None` crea uno nuevo.
#[derive(Debug, Clone, Deserialize)]
pub struct OtroIngresoInput {
    pub id: Option<i64>,
    pub fecha: NaiveDate,
    pub categoria_id: Option<i64>,
    pub monto: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OtroIngreso {
    pub id: i64,
    pub fecha: NaiveDate,
    pub categoria_id: i64,
    pub categoria_nombre: String,
    pub monto: i64,
}

/// Filtros del listado; los extremos del rango son inclusivos.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FiltrosOtrosIngresos {
    pub desde: Option<NaiveDate>,
    pub hasta: Option<NaiveDate>,
    pub categoria_id: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListadoOtrosIngresos {
    /// Por fecha, del más reciente al más antiguo.
    pub otros_ingresos: Vec<OtroIngreso>,
    pub total: i64,
}

/// Registra un otro ingreso nuevo o actualiza uno existente.
pub fn otro_ingreso_guardar(
    conn: &Connection,
    input: &OtroIngresoInput,
    hoy: NaiveDate,
) -> AppResult<OtroIngreso> {
    let anterior = input
        .id
        .map(|id| otro_ingreso_obtener(conn, id))
        .transpose()?;
    fecha::no_futura("fecha", input.fecha, hoy)?;
    let categoria_id = categorias::validar_para_registro(
        conn,
        &CATEGORIAS,
        "categoria_id",
        input.categoria_id,
        anterior.map(|o| o.categoria_id),
    )?;
    if input.monto <= 0 {
        return Err(AppError::validacion(
            "monto",
            "El monto debe ser mayor que cero.",
        ));
    }
    let id = match input.id {
        Some(id) => {
            conn.execute(
                "UPDATE otro_ingreso SET fecha = ?1, categoria_id = ?2, monto = ?3 WHERE id = ?4",
                params![input.fecha, categoria_id, input.monto, id],
            )?;
            id
        }
        None => {
            conn.execute(
                "INSERT INTO otro_ingreso (fecha, categoria_id, monto) VALUES (?1, ?2, ?3)",
                params![input.fecha, categoria_id, input.monto],
            )?;
            conn.last_insert_rowid()
        }
    };
    otro_ingreso_obtener(conn, id)
}

/// Elimina un otro ingreso (la pantalla pide confirmación antes).
pub fn otro_ingreso_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    if conn.execute("DELETE FROM otro_ingreso WHERE id = ?1", [id])? == 0 {
        return Err(AppError::no_encontrado("El otro ingreso no existe."));
    }
    Ok(())
}

/// Otros ingresos del rango y la categoría elegidos (cada filtro es
/// opcional), con su total.
pub fn otros_ingresos_listar(
    conn: &Connection,
    filtros: &FiltrosOtrosIngresos,
) -> AppResult<ListadoOtrosIngresos> {
    if let (Some(desde), Some(hasta)) = (filtros.desde, filtros.hasta) {
        if desde > hasta {
            return Err(AppError::validacion(
                "hasta",
                "El final del rango es anterior a su inicio.",
            ));
        }
    }
    let sql = format!(
        "{SELECT_OTRO_INGRESO}
         WHERE (?1 IS NULL OR o.fecha >= ?1) AND (?2 IS NULL OR o.fecha <= ?2)
           AND (?3 IS NULL OR o.categoria_id = ?3)
         ORDER BY o.fecha DESC, o.id DESC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let otros_ingresos: Vec<OtroIngreso> = stmt
        .query_map(
            params![filtros.desde, filtros.hasta, filtros.categoria_id],
            fila_otro_ingreso,
        )?
        .collect::<Result<_, _>>()?;
    let total = otros_ingresos.iter().map(|o| o.monto).sum();
    Ok(ListadoOtrosIngresos {
        otros_ingresos,
        total,
    })
}

fn otro_ingreso_obtener(conn: &Connection, id: i64) -> AppResult<OtroIngreso> {
    conn.query_row(
        &format!("{SELECT_OTRO_INGRESO} WHERE o.id = ?1"),
        [id],
        fila_otro_ingreso,
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::no_encontrado("El otro ingreso no existe.")
        }
        otro => otro.into(),
    })
}

const SELECT_OTRO_INGRESO: &str = "SELECT o.id, o.fecha, o.categoria_id, k.nombre, o.monto
     FROM otro_ingreso o JOIN categoria_otro_ingreso k ON k.id = o.categoria_id";

fn fila_otro_ingreso(r: &rusqlite::Row<'_>) -> rusqlite::Result<OtroIngreso> {
    Ok(OtroIngreso {
        id: r.get(0)?,
        fecha: r.get(1)?,
        categoria_id: r.get(2)?,
        categoria_nombre: r.get(3)?,
        monto: r.get(4)?,
    })
}

//! Catálogos de categorías que se crean al momento desde el formulario que
//! las usa: categorías de costo, categorías de otro ingreso y motivos de
//! descuento (RN-34, RN-36, RN-37, RN-42, RN-44).
//!
//! Cada área describe su tabla con un [`Catalogo`] constante y expone
//! funciones públicas delgadas que llaman a las de aquí. Las reglas son las
//! mismas para todas:
//! - el nombre es obligatorio y único sin distinguir mayúsculas;
//! - sin registros asociados se elimina; con registros solo se desactiva;
//! - una categoría fija (solo existe en costos) no se elimina ni se renombra,
//!   pero se desactiva;
//! - una inactiva no se acepta en registros nuevos, pero un registro existente
//!   que ya la tiene se puede guardar sin cambiarla ([`validar_para_registro`]).

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::error::{AppError, AppResult};

/// Describe la tabla de un catálogo. Los nombres de tabla y columna son
/// constantes del código, nunca datos del usuario.
#[derive(Debug, Clone, Copy)]
pub struct Catalogo {
    /// Tabla del catálogo: `categoria_costo`, `motivo_descuento`, ...
    pub tabla: &'static str,
    /// Columna de estado: `activa` o `activo`.
    pub col_activa: &'static str,
    /// Si la tabla tiene la columna `fija`.
    pub tiene_fija: bool,
    /// Tabla de los registros que usan el catálogo y su clave foránea.
    pub tabla_registros: &'static str,
    pub col_registro: &'static str,
    /// Fragmento de mensaje, sujeto de la frase: "La categoría", "El motivo".
    pub mensaje_el_elemento: &'static str,
    /// Fragmento de mensaje, los registros que lo usan: "costos", "ventas".
    pub mensaje_registros: &'static str,
    /// Mensaje cuando el registro no trae elemento: "Elija una categoría."
    pub mensaje_falta: &'static str,
}

/// Elemento de un catálogo, igual para todos los catálogos.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Categoria {
    pub id: i64,
    pub nombre: String,
    /// Luz, agua y bencina: no se eliminan ni renombran (RN-34, RN-42).
    /// Siempre `false` en los catálogos sin categorías fijas.
    pub fija: bool,
    pub activa: bool,
    /// Tiene registros asociados: no se puede eliminar, solo desactivar.
    pub en_uso: bool,
}

/// Todos los elementos, los fijos primero y luego por nombre.
pub fn listar(conn: &Connection, cat: &Catalogo) -> AppResult<Vec<Categoria>> {
    let sql = format!(
        "{} ORDER BY fija DESC, c.nombre COLLATE NOCASE",
        select(cat)
    );
    let mut stmt = conn.prepare(&sql)?;
    let filas = stmt.query_map([], fila)?;
    Ok(filas.collect::<Result<_, _>>()?)
}

pub fn obtener(conn: &Connection, cat: &Catalogo, id: i64) -> AppResult<Categoria> {
    let sql = format!("{} WHERE c.id = ?1", select(cat));
    conn.query_row(&sql, [id], fila)
        .optional()?
        .ok_or_else(|| AppError::no_encontrado(format!("{} no existe.", cat.mensaje_el_elemento)))
}

/// Crea (`id = None`) o renombra un elemento.
pub fn guardar(
    conn: &Connection,
    cat: &Catalogo,
    id: Option<i64>,
    nombre: &str,
) -> AppResult<Categoria> {
    let nombre = nombre.trim();
    if nombre.is_empty() {
        return Err(AppError::validacion("nombre", "Escriba un nombre."));
    }
    if let Some(id) = id {
        let actual = obtener(conn, cat, id)?;
        if actual.fija && actual.nombre != nombre {
            return Err(AppError::conflicto(format!(
                "{} \"{}\" es fija y no se puede renombrar.",
                cat.mensaje_el_elemento, actual.nombre
            )));
        }
    }
    let duplicado: Option<i64> = conn
        .query_row(
            &format!(
                "SELECT id FROM {} WHERE nombre = ?1 COLLATE NOCASE AND id IS NOT ?2",
                cat.tabla
            ),
            params![nombre, id],
            |r| r.get(0),
        )
        .optional()?;
    if duplicado.is_some() {
        return Err(AppError::validacion(
            "nombre",
            format!("Ya existe \"{nombre}\"."),
        ));
    }
    let id = match id {
        Some(id) => {
            conn.execute(
                &format!("UPDATE {} SET nombre = ?1 WHERE id = ?2", cat.tabla),
                params![nombre, id],
            )?;
            id
        }
        None => {
            conn.execute(
                &format!("INSERT INTO {} (nombre) VALUES (?1)", cat.tabla),
                [nombre],
            )?;
            conn.last_insert_rowid()
        }
    };
    obtener(conn, cat, id)
}

/// Activa o desactiva un elemento, fijo o no, con o sin registros.
pub fn set_activa(
    conn: &Connection,
    cat: &Catalogo,
    id: i64,
    activa: bool,
) -> AppResult<Categoria> {
    obtener(conn, cat, id)?;
    conn.execute(
        &format!(
            "UPDATE {} SET {} = ?1 WHERE id = ?2",
            cat.tabla, cat.col_activa
        ),
        params![activa, id],
    )?;
    obtener(conn, cat, id)
}

/// Elimina un elemento sin registros. Uno fijo o con registros se rechaza:
/// el administrador puede desactivarlo.
pub fn eliminar(conn: &Connection, cat: &Catalogo, id: i64) -> AppResult<()> {
    let actual = obtener(conn, cat, id)?;
    if actual.fija {
        return Err(AppError::conflicto(format!(
            "{} \"{}\" es fija y no se puede eliminar. Use «Desactivar».",
            cat.mensaje_el_elemento, actual.nombre
        )));
    }
    if actual.en_uso {
        return Err(AppError::conflicto(format!(
            "{} \"{}\" tiene {} asociados y no se puede eliminar. Use «Desactivar».",
            cat.mensaje_el_elemento, actual.nombre, cat.mensaje_registros
        )));
    }
    conn.execute(&format!("DELETE FROM {} WHERE id = ?1", cat.tabla), [id])?;
    Ok(())
}

/// Valida el elemento elegido para un registro (RN-44). `id` es el elegido
/// (`None` si no se eligió); `actual`, el que el registro ya tenía al
/// editarlo. Un elemento inactivo solo se acepta si es el mismo que ya tenía.
pub fn validar_para_registro(
    conn: &Connection,
    cat: &Catalogo,
    campo: &str,
    id: Option<i64>,
    actual: Option<i64>,
) -> AppResult<i64> {
    let id = id.ok_or_else(|| AppError::validacion(campo, cat.mensaje_falta))?;
    let elegido = obtener(conn, cat, id).map_err(|e| match e {
        AppError::NoEncontrado(m) => AppError::validacion(campo, m),
        otro => otro,
    })?;
    if !elegido.activa && actual != Some(id) {
        return Err(AppError::validacion(
            campo,
            format!(
                "\"{}\" se desactivó y no se ofrece en registros nuevos.",
                elegido.nombre
            ),
        ));
    }
    Ok(id)
}

fn select(cat: &Catalogo) -> String {
    format!(
        "SELECT c.id, c.nombre, {fija} AS fija, c.{activa},
                EXISTS (SELECT 1 FROM {reg} r WHERE r.{fk} = c.id)
         FROM {tabla} c",
        fija = if cat.tiene_fija { "c.fija" } else { "0" },
        activa = cat.col_activa,
        reg = cat.tabla_registros,
        fk = cat.col_registro,
        tabla = cat.tabla,
    )
}

fn fila(r: &rusqlite::Row<'_>) -> rusqlite::Result<Categoria> {
    Ok(Categoria {
        id: r.get(0)?,
        nombre: r.get(1)?,
        fija: r.get(2)?,
        activa: r.get(3)?,
        en_uso: r.get(4)?,
    })
}

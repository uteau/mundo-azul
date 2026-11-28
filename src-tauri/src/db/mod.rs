//! Conexión, PRAGMAs y migraciones.

use std::path::Path;
use std::sync::LazyLock;

use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};

use crate::error::AppResult;

pub mod datos_iniciales;

/// Migraciones versionadas, embebidas en el binario (RNF-10). Nunca edites
/// una migración publicada: agrega una nueva al final.
pub static MIGRACIONES: LazyLock<Migrations<'static>> =
    LazyLock::new(|| Migrations::new(vec![M::up(include_str!("migrations/001_inicial.sql"))]));

/// Abre (o crea) la base en `ruta`, en modo WAL y con claves foráneas, y le
/// aplica las migraciones pendientes. Crea la carpeta si no existe.
pub fn abrir(ruta: &Path) -> AppResult<Connection> {
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    let mut conn = Connection::open(ruta)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    preparar(&mut conn)?;
    Ok(conn)
}

/// Como `abrir`, pero si a la base le faltan los datos iniciales (recién
/// creada, o una creación cortada antes de cargarlos; ver
/// [`datos_iniciales::pendientes`]), después de las migraciones le carga
/// `datos` (D-14, requerimientos D-20). Una base con datos nunca los vuelve a
/// cargar. Si la carga falla en una base recién creada, la borra para que no
/// quede a medias; en ambos casos el siguiente inicio vuelve a intentarlo.
pub fn abrir_con_datos_iniciales(ruta: &Path, datos: &str) -> AppResult<Connection> {
    let nueva = !ruta.exists();
    let mut conn = abrir(ruta)?;
    if !datos_iniciales::pendientes(&conn)? {
        return Ok(conn);
    }
    match datos_iniciales::cargar(&mut conn, datos) {
        Ok(()) => Ok(conn),
        Err(e) => {
            drop(conn);
            if nueva {
                for sufijo in ["", "-wal", "-shm"] {
                    let mut archivo = ruta.as_os_str().to_owned();
                    archivo.push(sufijo);
                    let _ = std::fs::remove_file(archivo);
                }
            }
            Err(e)
        }
    }
}

/// Base en memoria con todas las migraciones: el arnés de las pruebas.
pub fn abrir_en_memoria() -> AppResult<Connection> {
    let mut conn = Connection::open_in_memory()?;
    preparar(&mut conn)?;
    Ok(conn)
}

fn preparar(conn: &mut Connection) -> AppResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    MIGRACIONES.to_latest(conn)?;
    Ok(())
}

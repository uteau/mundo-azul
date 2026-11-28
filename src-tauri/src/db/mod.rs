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

/// Como `abrir`, pero si la base no existía, después de las migraciones le
/// carga `datos` (D-14, requerimientos D-20). Una base existente nunca los
/// vuelve a cargar. Si la carga falla, borra la base recién creada para que
/// no quede a medias y el siguiente inicio vuelva a intentarlo.
pub fn abrir_con_datos_iniciales(ruta: &Path, datos: &str) -> AppResult<Connection> {
    if ruta.exists() {
        return abrir(ruta);
    }
    let mut conn = abrir(ruta)?;
    match datos_iniciales::cargar(&mut conn, datos) {
        Ok(()) => Ok(conn),
        Err(e) => {
            drop(conn);
            for sufijo in ["", "-wal", "-shm"] {
                let mut archivo = ruta.as_os_str().to_owned();
                archivo.push(sufijo);
                let _ = std::fs::remove_file(archivo);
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

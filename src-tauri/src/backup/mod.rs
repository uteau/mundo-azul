//! Respaldo con la API de backup de SQLite y rotación de versiones
//! (docs/02-diseno.md §5).
//!
//! `ejecutar` es la única operación de respaldo: la usan el botón "Respaldar
//! ahora" y el respaldo al cerrar. Registra su resultado en `configuracion`
//! para que la barra lateral lo muestre.

pub mod cierre;

use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::NaiveDateTime;
use rusqlite::backup::Backup;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

const CLAVE_CARPETA: &str = "backup.carpeta";
const CLAVE_MAX_VERSIONES: &str = "backup.max_versiones";
const CLAVE_ULTIMO_OK: &str = "backup.ultimo_ok";
const CLAVE_ULTIMO_ERROR: &str = "backup.ultimo_error";
/// Formato con que `serde` de chrono escribe un `NaiveDateTime`.
const FORMATO_FECHA_HORA: &str = "%Y-%m-%dT%H:%M:%S";

/// Versiones que se conservan si el administrador no eligió otra cantidad.
pub const MAX_VERSIONES_POR_DEFECTO: u32 = 30;

/// Resultado de un respaldo exitoso.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResultadoRespaldo {
    /// Ruta completa del archivo creado.
    pub archivo: String,
    pub fecha: NaiveDateTime,
    /// Problema que no impidió el respaldo, p. ej. que no se pudieron borrar
    /// las versiones antiguas; se reintenta en el próximo respaldo.
    pub aviso: Option<String>,
}

/// Último intento fallido, con el mensaje que vio (o verá) el administrador.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FalloRespaldo {
    pub fecha: NaiveDateTime,
    pub mensaje: String,
}

/// Lo que muestra la barra lateral. `ultimo_error` existe solo si el último
/// intento falló: un respaldo exitoso lo borra.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EstadoRespaldo {
    /// `None` si no hay carpeta configurada.
    pub carpeta: Option<String>,
    pub ultimo_ok: Option<NaiveDateTime>,
    pub ultimo_error: Option<FalloRespaldo>,
}

/// Carpeta de respaldo y cuántas versiones conservar.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConfigRespaldo {
    /// `None` si aún no se eligió.
    pub carpeta: Option<String>,
    pub max_versiones: u32,
}

pub fn config_obtener(conn: &Connection) -> AppResult<ConfigRespaldo> {
    Ok(ConfigRespaldo {
        carpeta: carpeta_configurada(conn)?,
        max_versiones: max_versiones(conn)?,
    })
}

/// Guarda la carpeta de respaldo y cuántas versiones conservar. La carpeta no
/// se exige existente aquí: se verifica al respaldar, porque una carpeta en la
/// nube puede faltar por momentos.
pub fn config_guardar(
    conn: &Connection,
    carpeta: &str,
    max_versiones: u32,
) -> AppResult<ConfigRespaldo> {
    let carpeta = carpeta.trim();
    if carpeta.is_empty() {
        return Err(AppError::validacion(
            "carpeta",
            "Elige una carpeta de respaldo.",
        ));
    }
    if max_versiones < 1 {
        return Err(AppError::validacion(
            "max_versiones",
            "Hay que conservar al menos una versión.",
        ));
    }
    guardar_valor(conn, CLAVE_CARPETA, carpeta)?;
    guardar_valor(conn, CLAVE_MAX_VERSIONES, &max_versiones.to_string())?;
    config_obtener(conn)
}

/// Estado para la barra lateral.
pub fn estado(conn: &Connection) -> AppResult<EstadoRespaldo> {
    let ultimo_ok = leer_valor(conn, CLAVE_ULTIMO_OK)?
        .and_then(|v| NaiveDateTime::parse_from_str(&v, FORMATO_FECHA_HORA).ok());
    let ultimo_error = leer_valor(conn, CLAVE_ULTIMO_ERROR)?
        .and_then(|v| serde_json::from_str::<FalloRespaldo>(&v).ok());
    Ok(EstadoRespaldo {
        carpeta: carpeta_configurada(conn)?,
        ultimo_ok,
        ultimo_error,
    })
}

/// Copia la base a la carpeta configurada como
/// `mundoazul-AAAAMMDD-HHMMSS.sqlite`, verifica la copia y rota las versiones.
/// `ahora` es la fecha y hora local. El resultado, éxito o fallo, queda
/// registrado para [`estado`]; la base principal solo se lee.
pub fn ejecutar(conn: &Connection, ahora: NaiveDateTime) -> AppResult<ResultadoRespaldo> {
    match respaldar(conn, ahora) {
        Ok(resultado) => {
            let fecha = ahora.format(FORMATO_FECHA_HORA).to_string();
            guardar_valor(conn, CLAVE_ULTIMO_OK, &fecha)?;
            conn.execute(
                "DELETE FROM configuracion WHERE clave = ?1",
                [CLAVE_ULTIMO_ERROR],
            )?;
            Ok(resultado)
        }
        Err(err) => {
            // Si ni siquiera se puede registrar el fallo, el error original
            // es el que importa al administrador.
            let _ = registrar_fallo(conn, ahora, err.to_string());
            Err(err)
        }
    }
}

/// Guarda `mensaje` como el último fallo; el último éxito se conserva.
fn registrar_fallo(conn: &Connection, fecha: NaiveDateTime, mensaje: String) -> AppResult<()> {
    let json = serde_json::to_string(&FalloRespaldo { fecha, mensaje })
        .map_err(|e| AppError::Interno(format!("estado del respaldo: {e}")))?;
    guardar_valor(conn, CLAVE_ULTIMO_ERROR, &json)
}

fn respaldar(conn: &Connection, ahora: NaiveDateTime) -> AppResult<ResultadoRespaldo> {
    let carpeta = match carpeta_configurada(conn)? {
        Some(c) => PathBuf::from(c),
        _ => {
            return Err(AppError::validacion(
                "carpeta",
                "No hay carpeta de respaldo configurada. Elígela en la sección Respaldo.",
            ))
        }
    };
    if !carpeta.is_dir() {
        return Err(AppError::validacion(
            "carpeta",
            format!(
                "La carpeta de respaldo {} no existe o no está disponible.",
                carpeta.display()
            ),
        ));
    }
    let nombre = format!("mundoazul-{}.sqlite", ahora.format("%Y%m%d-%H%M%S"));
    let destino = carpeta.join(&nombre);
    let temporal = carpeta.join(format!("{nombre}.tmp"));

    let copiada =
        copiar_verificada(conn, &temporal).and_then(|()| Ok(std::fs::rename(&temporal, &destino)?));
    if copiada.is_err() {
        // Nunca queda un temporal a medias; si no existe, no hay nada que borrar.
        let _ = std::fs::remove_file(&temporal);
    }
    copiada?;
    // El respaldo ya existe: un fallo al rotar no lo vuelve fallido.
    let aviso = max_versiones(conn)
        .and_then(|max| rotar(&carpeta, max))
        .err()
        .map(|e| {
            format!("El respaldo se creó, pero no se pudieron borrar las versiones antiguas: {e}")
        });

    Ok(ResultadoRespaldo {
        archivo: destino.to_string_lossy().into_owned(),
        fecha: ahora,
        aviso,
    })
}

/// Copia en línea hacia `temporal` y verifica la integridad de la copia.
fn copiar_verificada(origen: &Connection, temporal: &Path) -> AppResult<()> {
    let mut copia = Connection::open(temporal)?;
    Backup::new(origen, &mut copia)?.run_to_completion(100, Duration::from_millis(10), None)?;
    let integridad: String = copia.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    if integridad != "ok" {
        return Err(AppError::Interno(format!(
            "la copia no pasó la verificación de integridad: {integridad}"
        )));
    }
    // Un solo archivo, sin -wal ni -shm, para que la nube lo sincronice entero.
    copia.pragma_update(None, "journal_mode", "DELETE")?;
    Ok(())
}

/// Borra los respaldos más antiguos hasta dejar `max_versiones` y los
/// temporales que dejó un respaldo cortado (p. ej. por el tiempo límite al
/// cerrar). Solo toca archivos con el nombre exacto de un respaldo o de su
/// temporal; el nombre fechado ordena cronológicamente. Corre después del
/// renombrado, así que el temporal del respaldo en curso ya no existe.
fn rotar(carpeta: &Path, max_versiones: u32) -> AppResult<()> {
    let mut respaldos = Vec::new();
    for entrada in std::fs::read_dir(carpeta)?.filter_map(|e| e.ok()) {
        let Some(nombre) = entrada.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if es_nombre_de_respaldo(&nombre) {
            respaldos.push(entrada.path());
        } else if nombre
            .strip_suffix(".tmp")
            .is_some_and(es_nombre_de_respaldo)
        {
            // Si otro proceso lo tiene abierto, se reintenta en el próximo respaldo.
            let _ = std::fs::remove_file(entrada.path());
        }
    }
    respaldos.sort();
    let sobran = respaldos.len().saturating_sub(max_versiones as usize);
    for viejo in &respaldos[..sobran] {
        std::fs::remove_file(viejo)?;
    }
    Ok(())
}

/// `mundoazul-AAAAMMDD-HHMMSS.sqlite`.
fn es_nombre_de_respaldo(nombre: &str) -> bool {
    let Some(sello) = nombre
        .strip_prefix("mundoazul-")
        .and_then(|r| r.strip_suffix(".sqlite"))
    else {
        return false;
    };
    sello.len() == 15
        && sello
            .char_indices()
            .all(|(i, c)| if i == 8 { c == '-' } else { c.is_ascii_digit() })
}

fn carpeta_configurada(conn: &Connection) -> AppResult<Option<String>> {
    Ok(leer_valor(conn, CLAVE_CARPETA)?.filter(|c| !c.trim().is_empty()))
}

fn max_versiones(conn: &Connection) -> AppResult<u32> {
    Ok(leer_valor(conn, CLAVE_MAX_VERSIONES)?
        .and_then(|v| v.parse().ok())
        .unwrap_or(MAX_VERSIONES_POR_DEFECTO))
}

fn leer_valor(conn: &Connection, clave: &str) -> AppResult<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT valor FROM configuracion WHERE clave = ?1",
            [clave],
            |r| r.get(0),
        )
        .optional()?)
}

fn guardar_valor(conn: &Connection, clave: &str, valor: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO configuracion (clave, valor) VALUES (?1, ?2)
         ON CONFLICT (clave) DO UPDATE SET valor = excluded.valor",
        [clave, valor],
    )?;
    Ok(())
}

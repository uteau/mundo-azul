//! Error de dominio que devuelven los servicios y los comandos.
//!
//! Llega al frontend serializado como `{ code, message, field? }` y el
//! frontend muestra `message` en un toast, así que el mensaje va siempre en
//! español y pensado para el administrador. Los avisos (por ejemplo, un día
//! descuadrado) no son errores: se devuelven como datos.
//!
//! No agregues variantes por cada regla: usa los constructores con un mensaje
//! claro. Así los tickets no chocan editando este archivo.

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum AppError {
    /// Un dato no cumple una regla de negocio. `campo` apunta al campo del
    /// formulario cuando corresponde.
    #[error("{mensaje}")]
    Validacion {
        campo: Option<String>,
        mensaje: String,
    },
    /// El registro pedido no existe.
    #[error("{0}")]
    NoEncontrado(String),
    /// La operación choca con registros existentes (duplicado, elemento con
    /// registros que no se puede eliminar, etc.).
    #[error("{0}")]
    Conflicto(String),
    /// Falla técnica (base de datos, archivos). No es culpa del administrador.
    #[error("Error interno: {0}")]
    Interno(String),
}

impl AppError {
    pub fn validacion(campo: &str, mensaje: impl Into<String>) -> Self {
        AppError::Validacion {
            campo: Some(campo.to_string()),
            mensaje: mensaje.into(),
        }
    }

    pub fn no_encontrado(mensaje: impl Into<String>) -> Self {
        AppError::NoEncontrado(mensaje.into())
    }

    pub fn conflicto(mensaje: impl Into<String>) -> Self {
        AppError::Conflicto(mensaje.into())
    }

    /// Código estable para el frontend y para las pruebas.
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Validacion { .. } => "validacion",
            AppError::NoEncontrado(_) => "no_encontrado",
            AppError::Conflicto(_) => "conflicto",
            AppError::Interno(_) => "interno",
        }
    }

    pub fn campo(&self) -> Option<&str> {
        match self {
            AppError::Validacion { campo, .. } => campo.as_deref(),
            _ => None,
        }
    }
}

/// Para el `map_err` de una consulta de un solo registro: sin fila, el
/// registro no existe (`mensaje`); cualquier otra falla es interna.
pub fn no_encontrado_si_falta(mensaje: &'static str) -> impl FnOnce(rusqlite::Error) -> AppError {
    move |e| match e {
        rusqlite::Error::QueryReturnedNoRows => AppError::no_encontrado(mensaje),
        otro => otro.into(),
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(e: rusqlite::Error) -> Self {
        AppError::Interno(format!("base de datos: {e}"))
    }
}

impl From<rusqlite_migration::Error> for AppError {
    fn from(e: rusqlite_migration::Error) -> Self {
        AppError::Interno(format!("migraciones: {e}"))
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Interno(format!("archivo: {e}"))
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("AppError", 3)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.serialize_field("field", &self.campo())?;
        s.end()
    }
}

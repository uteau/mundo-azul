//! Arnés compartido por las pruebas de la costura de servicio.
//!
//! Cada archivo en `tests/` declara `mod comun;` y usa estas utilidades.
#![allow(dead_code)]

use chrono::NaiveDate;
use rusqlite::Connection;

/// Base SQLite en memoria con todas las migraciones aplicadas y claves
/// foráneas activas.
pub fn base() -> Connection {
    mundoazul_lib::db::abrir_en_memoria().expect("base en memoria")
}

/// Fecha desde texto ISO, para escribir escenarios legibles: `f("2026-03-15")`.
pub fn f(iso: &str) -> NaiveDate {
    NaiveDate::parse_from_str(iso, "%Y-%m-%d").expect("fecha ISO")
}

/// "Hoy" fijo de las pruebas. Las funciones de servicio lo reciben como
/// parámetro, así que una fecha posterior a esta es futura.
pub fn hoy() -> NaiveDate {
    f("2026-03-15")
}

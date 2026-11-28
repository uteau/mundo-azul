//! Comandos Tauri: deserializan, toman la conexión, llaman al servicio y
//! devuelven `AppResult<T>`. Sin reglas de negocio aquí.
//!
//! Cada comando nuevo se registra en `generate_handler!` de `lib.rs`.

use chrono::NaiveDate;

pub mod costos;
pub mod dia;
pub mod otros_ingresos;
pub mod personal;
pub mod reportes;
pub mod respaldo;
pub mod servicios;
pub mod ventas;

/// Fecha de hoy según el reloj local, para pasarla a los servicios.
pub fn hoy() -> NaiveDate {
    chrono::Local::now().date_naive()
}

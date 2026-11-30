//! Comandos Tauri: deserializan, toman la conexión, llaman al servicio y
//! devuelven `AppResult<T>`. Sin reglas de negocio aquí.
//!
//! Cada comando nuevo se registra en `generate_handler!` de `lib.rs`.

pub mod costos;
pub mod dia;
pub mod otros_ingresos;
pub mod personal;
pub mod reloj;
pub mod reportes;
pub mod respaldo;
pub mod servicios;
pub mod ventas;

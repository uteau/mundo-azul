//! Reglas de negocio. Cada función recibe `&Connection` (o `&mut` si abre una
//! transacción), y `hoy: NaiveDate` cuando valida fechas futuras. Devuelve
//! `AppResult<T>`. El SQL de cada área vive en su módulo.

pub mod categorias;
pub mod costos;
pub mod dia;
pub mod otros_ingresos;
pub mod personal;
pub mod servicios;
pub mod ventas;
pub mod vigencias;

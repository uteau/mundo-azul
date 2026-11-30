//! El reloj local, único lugar donde los comandos leen la fecha y la hora
//! para pasarlas a los servicios (las pruebas las fijan).

use chrono::{NaiveDate, NaiveDateTime, Timelike};

/// Fecha de hoy según el reloj local.
pub fn hoy() -> NaiveDate {
    chrono::Local::now().date_naive()
}

/// Fecha y hora local al segundo, para el nombre y el estado del respaldo.
pub fn ahora() -> NaiveDateTime {
    let ahora = chrono::Local::now().naive_local();
    ahora.with_nanosecond(0).unwrap_or(ahora)
}

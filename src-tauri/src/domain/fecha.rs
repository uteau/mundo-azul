//! Reglas comunes de fechas.

use chrono::NaiveDate;

use crate::error::{AppError, AppResult};

/// RN-01, RN-45: ventas, asignaciones, días trabajados, bonos, costos y otros
/// ingresos no aceptan una fecha posterior a hoy. Las vigencias sí.
///
/// `hoy` llega siempre como parámetro de la función de servicio (el comando lo
/// toma del reloj con `commands::hoy()`), para que las pruebas fijen el día.
pub fn no_futura(campo: &str, fecha: NaiveDate, hoy: NaiveDate) -> AppResult<()> {
    if fecha > hoy {
        return Err(AppError::validacion(
            campo,
            format!(
                "La fecha {} es posterior a hoy; no se pueden registrar hechos futuros.",
                fecha.format("%d-%m-%Y")
            ),
        ));
    }
    Ok(())
}

//! Reglas comunes de fechas.

use chrono::NaiveDate;

use crate::error::{AppError, AppResult};

/// RN-01, RN-45: ventas, asignaciones, días trabajados, bonos, costos y otros
/// ingresos no aceptan una fecha posterior a hoy. Las vigencias sí.
///
/// `hoy` llega siempre como parámetro de la función de servicio (el comando lo
/// toma del reloj con `commands::reloj::hoy()`), para que las pruebas fijen el día.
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

/// Un rango de filtro (extremos opcionales e inclusivos) no termina antes de
/// empezar.
pub fn rango(desde: Option<NaiveDate>, hasta: Option<NaiveDate>) -> AppResult<()> {
    if let (Some(desde), Some(hasta)) = (desde, hasta) {
        if desde > hasta {
            return Err(AppError::validacion(
                "hasta",
                "El final del rango es anterior a su inicio.",
            ));
        }
    }
    Ok(())
}

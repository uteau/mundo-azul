//! Reglas comunes de montos (enteros en pesos).

use crate::error::{AppError, AppResult};

/// Un costo, un otro ingreso o un bono tienen monto mayor que cero. `sujeto`
/// abre el mensaje: «El monto», «El monto del bono».
pub fn positivo(sujeto: &str, monto: i64) -> AppResult<()> {
    if monto <= 0 {
        return Err(AppError::validacion(
            "monto",
            format!("{sujeto} debe ser mayor que cero."),
        ));
    }
    Ok(())
}

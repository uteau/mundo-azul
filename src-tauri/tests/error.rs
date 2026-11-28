//! El error de dominio llega al frontend como `{ code, message, field }`.

use mundoazul_lib::AppError;
use serde_json::json;

#[test]
fn un_error_de_validacion_se_serializa_con_codigo_mensaje_y_campo() {
    let err = AppError::validacion("descuento", "El descuento supera el monto bruto.");

    assert_eq!(
        serde_json::to_value(&err).unwrap(),
        json!({
            "code": "validacion",
            "message": "El descuento supera el monto bruto.",
            "field": "descuento",
        })
    );
}

#[test]
fn un_error_sin_campo_se_serializa_con_campo_nulo() {
    let err = AppError::conflicto("El servicio tiene ventas; solo se puede desactivar.");

    assert_eq!(
        serde_json::to_value(&err).unwrap(),
        json!({
            "code": "conflicto",
            "message": "El servicio tiene ventas; solo se puede desactivar.",
            "field": null,
        })
    );
}

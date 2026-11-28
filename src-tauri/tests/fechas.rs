//! Regla común de fecha no futura (RN-01, RN-45). Cada servicio que registra
//! hechos la usa con el `hoy` que recibe, y prueba su propio rechazo.

mod comun;

use comun::{f, hoy};
use mundoazul_lib::domain::fecha;

#[test]
fn hoy_y_el_pasado_se_aceptan() {
    assert!(fecha::no_futura("fecha", hoy(), hoy()).is_ok());
    assert!(fecha::no_futura("fecha", f("2020-01-01"), hoy()).is_ok());
}

#[test]
fn una_fecha_posterior_a_hoy_se_rechaza_con_mensaje_legible() {
    let err = fecha::no_futura("fecha", f("2026-03-16"), hoy()).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("fecha"));
    assert_eq!(
        err.to_string(),
        "La fecha 16-03-2026 es posterior a hoy; no se pueden registrar hechos futuros."
    );
}

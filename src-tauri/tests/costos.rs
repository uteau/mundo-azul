//! Costos y categorías de costo.
//!
//! Prueba de ejemplo de la costura: arma la base con `comun::base()`, llama a
//! la función de servicio y verifica el resultado de negocio.

mod comun;

use mundoazul_lib::services::costos;

#[test]
fn una_base_nueva_trae_las_categorias_fijas_luz_agua_y_bencina() {
    let conn = comun::base();

    let categorias = costos::categorias_listar(&conn).unwrap();

    let fijas: Vec<&str> = categorias
        .iter()
        .filter(|c| c.fija && c.activa)
        .map(|c| c.nombre.as_str())
        .collect();
    assert_eq!(fijas, ["Agua", "Bencina", "Luz"]);
}

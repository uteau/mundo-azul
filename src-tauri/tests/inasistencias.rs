//! Inasistencias y abono retenido en las ventas (RN-06, RN-07, RN-09, RN-11,
//! RF-11, RF-14, ADR-0002).

mod comun;

use comun::{f, hoy};
use mundoazul_lib::services::ventas::{self, FiltrosVentas, ItemInput, VentaInput};

/// Un ítem con `inasistencias` personas que no se presentaron. `abono: None`
/// acepta el abono retenido propuesto; `Some` lo fija a mano.
fn item(servicio_id: i64, cantidad: i64, inasistencias: i64, abono: Option<i64>) -> ItemInput {
    ItemInput {
        servicio_id,
        cantidad,
        inasistencias,
        abono_retenido: abono,
    }
}

fn nueva(fecha: &str, items: Vec<ItemInput>) -> VentaInput {
    VentaInput {
        id: None,
        fecha: f(fecha),
        nota: None,
        items,
        ..Default::default()
    }
}

#[test]
fn una_venta_en_que_nadie_se_presento_tiene_bruto_y_neto_cero_y_su_ingreso_es_solo_el_abono() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);

    let id = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 3, 3, None)]),
        hoy(),
    )
    .unwrap();

    let venta = ventas::venta_obtener(&conn, id).unwrap();
    let i = &venta.items[0];
    assert_eq!((i.cantidad, i.inasistencias, i.bucearon), (3, 3, 0));
    // Abono propuesto: 50 % de 3 × 40.000.
    assert_eq!(i.abono_retenido, 60000);
    assert_eq!(venta.montos.bruto, 0);
    assert_eq!(venta.montos.neto, 0);
    assert_eq!(venta.montos.abonos, 60000);
    assert_eq!(venta.montos.ingreso, 60000);
}

#[test]
fn las_inasistencias_van_de_cero_a_la_cantidad_del_item() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);

    for aceptadas in [0, 2] {
        let venta = nueva("2026-03-05", vec![item(bautizo, 2, aceptadas, None)]);
        assert!(ventas::venta_guardar(&mut conn, venta, hoy()).is_ok());
    }
    for rechazadas in [-1, 3] {
        let venta = nueva("2026-03-05", vec![item(bautizo, 2, rechazadas, None)]);
        let err = ventas::venta_guardar(&mut conn, venta, hoy()).unwrap_err();
        assert_eq!(err.code(), "validacion");
        assert_eq!(err.campo(), Some("inasistencias"));
    }
}

#[test]
fn un_abono_retenido_sin_inasistencias_se_rechaza_y_uno_en_cero_se_acepta() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);

    let con_abono = nueva("2026-03-05", vec![item(bautizo, 2, 0, Some(10000))]);
    let err = ventas::venta_guardar(&mut conn, con_abono, hoy()).unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("abono_retenido"));

    let en_cero = nueva("2026-03-05", vec![item(bautizo, 2, 0, Some(0))]);
    let id = ventas::venta_guardar(&mut conn, en_cero, hoy()).unwrap();
    assert_eq!(ventas::venta_obtener(&conn, id).unwrap().montos.abonos, 0);
}

#[test]
fn un_abono_retenido_negativo_se_rechaza() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);

    let venta = nueva("2026-03-05", vec![item(bautizo, 2, 1, Some(-1))]);
    let err = ventas::venta_guardar(&mut conn, venta, hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("abono_retenido"));
}

#[test]
fn el_abono_propuesto_es_la_mitad_redondeada_y_el_administrador_puede_cambiarlo() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let charla = comun::servicio_con_precio(&conn, "Charla", "2026-01-01", 15001);

    let calculo = ventas::venta_calcular(
        &conn,
        &nueva(
            "2026-03-05",
            vec![item(bautizo, 4, 1, None), item(charla, 1, 1, None)],
        ),
        hoy(),
    )
    .unwrap();
    // 50 % de 40.000 y de 15.001 (7.500,5 se redondea a 7.501).
    let propuestos: Vec<i64> = calculo.items.iter().map(|i| i.abono_retenido).collect();
    assert_eq!(propuestos, vec![20000, 7501]);

    let id = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 4, 1, Some(40000))]),
        hoy(),
    )
    .unwrap();
    assert_eq!(
        ventas::venta_obtener(&conn, id).unwrap().items[0].abono_retenido,
        40000
    );
}

#[test]
fn el_resumen_en_vivo_suma_los_abonos_retenidos_al_neto_y_no_cuenta_las_inasistencias() {
    let conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-01-01", 250000);

    let calculo = ventas::venta_calcular(
        &conn,
        &nueva(
            "2026-03-05",
            vec![item(bautizo, 3, 1, Some(15000)), item(curso, 2, 0, None)],
        ),
        hoy(),
    )
    .unwrap();

    let bucearon: Vec<i64> = calculo.items.iter().map(|i| i.bucearon).collect();
    assert_eq!(bucearon, vec![2, 2]);
    // Bruto: 2 × 40.000 + 2 × 250.000; abonos: 15.000.
    assert_eq!(calculo.montos.bruto, 580000);
    assert_eq!(calculo.montos.neto, 580000);
    assert_eq!(calculo.montos.abonos, 15000);
    assert_eq!(calculo.montos.ingreso, 595000);
}

#[test]
fn editar_las_inasistencias_de_una_venta_recalcula_sus_montos() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let id = comun::vender(&mut conn, bautizo, 3, "2026-03-05");

    ventas::venta_guardar(
        &mut conn,
        VentaInput {
            id: Some(id),
            ..nueva("2026-03-05", vec![item(bautizo, 3, 2, None)])
        },
        hoy(),
    )
    .unwrap();

    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!(venta.montos.bruto, 40000);
    assert_eq!(venta.montos.abonos, 40000);
    assert_eq!(venta.montos.ingreso, 80000);
}

#[test]
fn el_listado_filtra_las_ventas_con_y_sin_inasistencias() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-01-01", 250000);
    let sin = comun::vender(&mut conn, bautizo, 2, "2026-03-01");
    let con = ventas::venta_guardar(
        &mut conn,
        nueva(
            "2026-03-02",
            vec![item(bautizo, 2, 0, None), item(curso, 1, 1, None)],
        ),
        hoy(),
    )
    .unwrap();

    let ids = |con_inasistencias: Option<bool>| -> Vec<i64> {
        let filtros = FiltrosVentas {
            con_inasistencias,
            ..FiltrosVentas::default()
        };
        ventas::ventas_listar(&conn, &filtros)
            .unwrap()
            .iter()
            .map(|v| v.id)
            .collect()
    };
    assert_eq!(ids(Some(true)), vec![con]);
    assert_eq!(ids(Some(false)), vec![sin]);
    assert_eq!(ids(None), vec![con, sin]);
}

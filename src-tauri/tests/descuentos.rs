//! Descuento con motivo en las ventas y catálogo de motivos (RN-12–14, RN-37,
//! RN-42, RN-44, RF-14).

mod comun;

use comun::{f, hoy};
use mundoazul_lib::services::ventas::{self, FiltrosVentas, ItemInput, VentaInput};

fn item(servicio_id: i64, cantidad: i64, inasistencias: i64) -> ItemInput {
    ItemInput {
        servicio_id,
        cantidad,
        inasistencias,
        ..Default::default()
    }
}

/// Una venta nueva del 05-03-2026 con `descuento` y `motivo`.
fn con_descuento(items: Vec<ItemInput>, descuento: i64, motivo: Option<i64>) -> VentaInput {
    VentaInput {
        fecha: f("2026-03-05"),
        items,
        descuento,
        motivo_descuento_id: motivo,
        ..Default::default()
    }
}

fn motivo(conn: &rusqlite::Connection, nombre: &str) -> i64 {
    ventas::motivo_guardar(conn, None, nombre).unwrap().id
}

#[test]
fn el_descuento_rebaja_el_neto_pero_no_los_abonos() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");

    // 3 personas, 1 no se presentó: bruto 80.000, abono propuesto 20.000.
    let id = ventas::venta_guardar(
        &mut conn,
        con_descuento(vec![item(bautizo, 3, 1)], 10000, Some(promo)),
        hoy(),
    )
    .unwrap();

    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!(venta.descuento, 10000);
    assert_eq!(venta.motivo_descuento_id, Some(promo));
    assert_eq!(venta.montos.bruto, 80000);
    assert_eq!(venta.montos.descuento, 10000);
    assert_eq!(venta.montos.neto, 70000);
    assert_eq!(venta.montos.abonos, 20000);
    assert_eq!(venta.montos.ingreso, 90000);
}

#[test]
fn el_descuento_puede_llegar_al_bruto_de_quienes_bucearon_pero_no_superarlo() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");

    // Bruto 80.000: el abono retenido no cuenta para el tope.
    let igual = con_descuento(vec![item(bautizo, 3, 1)], 80000, Some(promo));
    let venta = ventas::venta_calcular(&conn, &igual, hoy()).unwrap();
    assert_eq!(venta.montos.neto, 0);
    assert!(ventas::venta_guardar(&mut conn, igual, hoy()).is_ok());

    let mayor = con_descuento(vec![item(bautizo, 3, 1)], 80001, Some(promo));
    let err = ventas::venta_guardar(&mut conn, mayor, hoy()).unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("descuento"));

    let negativo = con_descuento(vec![item(bautizo, 3, 1)], -1, Some(promo));
    let err = ventas::venta_guardar(&mut conn, negativo, hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("descuento"));
}

#[test]
fn todo_descuento_mayor_que_cero_exige_motivo_y_sin_descuento_no_lleva_motivo() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");

    let sin_motivo = con_descuento(vec![item(bautizo, 2, 0)], 5000, None);
    let err = ventas::venta_guardar(&mut conn, sin_motivo, hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("motivo_descuento_id"));

    let motivo_sin_descuento = con_descuento(vec![item(bautizo, 2, 0)], 0, Some(promo));
    let err = ventas::venta_guardar(&mut conn, motivo_sin_descuento, hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("motivo_descuento_id"));

    for aceptada in [
        con_descuento(vec![item(bautizo, 2, 0)], 5000, Some(promo)),
        con_descuento(vec![item(bautizo, 2, 0)], 0, None),
    ] {
        assert!(ventas::venta_guardar(&mut conn, aceptada, hoy()).is_ok());
    }
}

#[test]
fn subir_las_inasistencias_vuelve_a_validar_el_descuento_contra_el_nuevo_bruto() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");
    // Bruto 120.000, descuento 50.000.
    let id = ventas::venta_guardar(
        &mut conn,
        con_descuento(vec![item(bautizo, 3, 0)], 50000, Some(promo)),
        hoy(),
    )
    .unwrap();

    // Con 1 inasistencia el bruto baja a 80.000: el descuento todavía cabe.
    let una = VentaInput {
        id: Some(id),
        ..con_descuento(vec![item(bautizo, 3, 1)], 50000, Some(promo))
    };
    assert!(ventas::venta_guardar(&mut conn, una, hoy()).is_ok());

    // Con 2 el bruto es 40.000 < 50.000: se rechaza y la venta queda como estaba.
    let dos = VentaInput {
        id: Some(id),
        ..con_descuento(vec![item(bautizo, 3, 2)], 50000, Some(promo))
    };
    let err = ventas::venta_guardar(&mut conn, dos, hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("descuento"));
    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!(venta.items[0].inasistencias, 1);
    assert_eq!(venta.montos.neto, 30000);
}

#[test]
fn un_motivo_sin_ventas_se_elimina_y_uno_con_ventas_solo_se_desactiva() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");
    let cumple = motivo(&conn, "Cumpleaños");
    ventas::venta_guardar(
        &mut conn,
        con_descuento(vec![item(bautizo, 2, 0)], 5000, Some(promo)),
        hoy(),
    )
    .unwrap();

    let motivos = ventas::motivos_listar(&conn).unwrap();
    let nombres: Vec<(&str, bool)> = motivos
        .iter()
        .map(|m| (m.nombre.as_str(), m.en_uso))
        .collect();
    assert_eq!(nombres, vec![("Cumpleaños", false), ("Promoción", true)]);

    assert!(ventas::motivo_eliminar(&conn, cumple).is_ok());
    let err = ventas::motivo_eliminar(&conn, promo).unwrap_err();
    assert_eq!(err.code(), "conflicto");

    let desactivado = ventas::motivo_set_activo(&conn, promo, false).unwrap();
    assert!(!desactivado.activa);
    let nombres: Vec<String> = ventas::motivos_listar(&conn)
        .unwrap()
        .into_iter()
        .map(|m| m.nombre)
        .collect();
    assert_eq!(nombres, vec!["Promoción"]);
}

#[test]
fn el_nombre_de_un_motivo_es_obligatorio_y_unico() {
    let conn = comun::base();
    motivo(&conn, "Promoción");

    let err = ventas::motivo_guardar(&conn, None, "  promoción ").unwrap_err();
    assert_eq!(err.campo(), Some("nombre"));
    let err = ventas::motivo_guardar(&conn, None, "  ").unwrap_err();
    assert_eq!(err.campo(), Some("nombre"));
    assert!(ventas::motivo_guardar(&conn, None, "Fecha especial").is_ok());
}

#[test]
fn una_venta_con_un_motivo_desactivado_se_edita_conservandolo_pero_una_nueva_no_lo_usa() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");
    let id = ventas::venta_guardar(
        &mut conn,
        con_descuento(vec![item(bautizo, 2, 0)], 5000, Some(promo)),
        hoy(),
    )
    .unwrap();
    ventas::motivo_set_activo(&conn, promo, false).unwrap();

    let edicion = VentaInput {
        id: Some(id),
        nota: Some("Pagó en efectivo".into()),
        ..con_descuento(vec![item(bautizo, 2, 0)], 6000, Some(promo))
    };
    ventas::venta_guardar(&mut conn, edicion, hoy()).unwrap();
    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!(venta.motivo_descuento_id, Some(promo));
    assert_eq!(venta.motivo_descuento_nombre.as_deref(), Some("Promoción"));
    assert_eq!(venta.descuento, 6000);

    let otra = con_descuento(vec![item(bautizo, 2, 0)], 5000, Some(promo));
    let err = ventas::venta_guardar(&mut conn, otra, hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("motivo_descuento_id"));
}

#[test]
fn quitar_el_descuento_de_una_venta_libera_su_motivo() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");
    let id = ventas::venta_guardar(
        &mut conn,
        con_descuento(vec![item(bautizo, 2, 0)], 5000, Some(promo)),
        hoy(),
    )
    .unwrap();

    let sin = VentaInput {
        id: Some(id),
        ..con_descuento(vec![item(bautizo, 2, 0)], 0, None)
    };
    ventas::venta_guardar(&mut conn, sin, hoy()).unwrap();

    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!((venta.descuento, venta.motivo_descuento_id), (0, None));
    assert_eq!(venta.montos.neto, 80000);
    assert!(ventas::motivo_eliminar(&conn, promo).is_ok());
}

#[test]
fn el_listado_filtra_las_ventas_con_y_sin_descuento() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let promo = motivo(&conn, "Promoción");
    let con = ventas::venta_guardar(
        &mut conn,
        con_descuento(vec![item(bautizo, 2, 0)], 5000, Some(promo)),
        hoy(),
    )
    .unwrap();
    let sin = comun::vender(&mut conn, bautizo, 2, "2026-03-04");

    let ids = |con_descuento: Option<bool>| -> Vec<i64> {
        let filtros = FiltrosVentas {
            con_descuento,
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

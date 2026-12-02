//! Dashboard: ventas por servicio en personas que bucearon y monto neto, por día
//! o mes (ticket 14, RF-27, RN-16), verificadas contra el dataset de
//! referencia.

mod comun;

use comun::f;
use comun::referencia::{self, esperado};
use mundoazul_lib::domain::periodo::Periodo;
use mundoazul_lib::reports::dashboard::{self, DashVentasPorServicio};

/// (servicio, personas, neto) de la lista de un reporte o bucket.
fn filas(r: &[dashboard::PorServicio<dashboard::VentasServicio>]) -> Vec<(&str, i64, i64)> {
    r.iter()
        .map(|s| (s.nombre.as_str(), s.cifras.personas, s.cifras.neto))
        .collect()
}

fn mensual(conn: &rusqlite::Connection, servicio_ids: &[i64]) -> DashVentasPorServicio {
    let (desde, hasta) = referencia::rango();
    dashboard::dash_ventas_por_servicio(conn, desde, hasta, Periodo::Mes, servicio_ids).unwrap()
}

#[test]
fn personas_que_bucearon_y_neto_por_servicio_coinciden_con_el_calculo_a_mano() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);

    let reporte = mensual(&conn, &[]);

    let esperadas: Vec<_> = esperado::SERVICIOS
        .iter()
        .map(|s| (s.nombre, s.personas, s.neto))
        .collect();
    assert_eq!(filas(&reporte.servicios), esperadas);
    assert_eq!(reporte.periodos.len(), 1);
    assert_eq!(reporte.periodos[0].periodo, "2026-03");
    assert_eq!(filas(&reporte.periodos[0].servicios), esperadas);
    assert_eq!(reporte.total.personas, 50);
    assert_eq!(reporte.total.neto, esperado::VENTAS_NETAS);
}

#[test]
fn la_suma_del_neto_por_servicio_es_el_total_de_ventas_netas_del_periodo() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let ventas =
        dashboard::dash_ventas_por_servicio(&conn, desde, hasta, Periodo::Dia, &[]).unwrap();
    let utilidad = dashboard::dash_utilidad(&conn, desde, hasta, Periodo::Dia).unwrap();

    assert_eq!(ventas.periodos.len(), utilidad.periodos.len());
    for (v, u) in ventas.periodos.iter().zip(utilidad.periodos.iter()) {
        assert_eq!(v.periodo, u.periodo);
        let suma: i64 = v.servicios.iter().map(|s| s.cifras.neto).sum();
        assert_eq!(suma, u.cifras.ventas_netas, "{}", v.periodo);
        assert_eq!(v.cifras.neto, u.cifras.ventas_netas, "{}", v.periodo);
    }
    let suma: i64 = ventas.servicios.iter().map(|s| s.cifras.neto).sum();
    assert_eq!(suma, esperado::VENTAS_NETAS);
    assert_eq!(utilidad.total.ventas_netas, esperado::VENTAS_NETAS);
}

#[test]
fn por_dia_reparte_el_descuento_y_muestra_los_dias_vacios_en_cero() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let reporte =
        dashboard::dash_ventas_por_servicio(&conn, desde, hasta, Periodo::Dia, &[]).unwrap();

    assert_eq!(reporte.periodos.len(), 14);
    let dia = |clave: &str| {
        reporte
            .periodos
            .iter()
            .find(|p| p.periodo == clave)
            .expect("bucket del día")
    };
    // 03-03: V3 (B 3 × 40.000, I 2 × 30.000, descuento 10.000 → B 6.667,
    // I 3.333) y V4 (C 1 × 250.000).
    assert_eq!(
        filas(&dia("2026-03-03").servicios),
        vec![
            ("Bautizo", 3, 113_333),
            ("Curso Open Water", 1, 250_000),
            ("Inmersión guiada", 2, 56_667),
        ]
    );
    // 04-03: V6 de Bautizo sin nadie que buceara; V5 con una inasistencia.
    assert_eq!(
        filas(&dia("2026-03-04").servicios),
        vec![
            ("Bautizo", 0, 0),
            ("Curso Open Water", 0, 0),
            ("Inmersión guiada", 3, 90_000),
        ]
    );
    // El domingo 08-03 no tiene registros.
    let domingo = dia("2026-03-08");
    assert_eq!((domingo.cifras.personas, domingo.cifras.neto), (0, 0));
    assert_eq!(
        filas(&domingo.servicios),
        vec![
            ("Bautizo", 0, 0),
            ("Curso Open Water", 0, 0),
            ("Inmersión guiada", 0, 0),
        ]
    );
}

#[test]
fn el_filtro_de_servicio_deja_solo_los_servicios_elegidos() {
    let mut conn = comun::base();
    let ids = referencia::cargar(&mut conn);

    let reporte = mensual(&conn, &[ids.curso, ids.bautizo]);

    assert_eq!(
        filas(&reporte.servicios),
        vec![("Bautizo", 20, 816_712), ("Curso Open Water", 2, 488_372)]
    );
    assert_eq!(reporte.total.personas, 22);
    assert_eq!(reporte.total.neto, 816_712 + 488_372);
}

#[test]
fn sin_datos_ni_extremos_no_hay_periodos_ni_servicios() {
    let conn = comun::base();
    let reporte =
        dashboard::dash_ventas_por_servicio(&conn, None, None, Periodo::Mes, &[]).unwrap();
    assert!(reporte.periodos.is_empty());
    assert!(reporte.servicios.is_empty());
    assert_eq!((reporte.total.personas, reporte.total.neto), (0, 0));
}

#[test]
fn rechaza_un_rango_que_termina_antes_de_empezar() {
    let conn = comun::base();
    let error = dashboard::dash_ventas_por_servicio(
        &conn,
        Some(f("2026-03-14")),
        Some(f("2026-03-01")),
        Periodo::Dia,
        &[],
    )
    .unwrap_err();
    assert_eq!(error.code(), "validacion");
}

//! Dashboard: margen por servicio = ventas netas del servicio (descuento
//! repartido) − comisiones de ese servicio (ticket 14, RF-32, RN-40),
//! verificado contra el dataset de referencia.

mod comun;

use comun::f;
use comun::referencia::{self, esperado};
use mundoazul_lib::domain::periodo::Periodo;
use mundoazul_lib::reports::dashboard::{self, MargenServicio, PorServicio};

/// (servicio, neto, comisiones, margen).
fn filas(r: &[PorServicio<MargenServicio>]) -> Vec<(&str, i64, i64, i64)> {
    r.iter()
        .map(|s| {
            (
                s.nombre.as_str(),
                s.cifras.neto,
                s.cifras.comisiones,
                s.cifras.margen,
            )
        })
        .collect()
}

#[test]
fn el_margen_por_servicio_coincide_con_el_calculo_a_mano() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let reporte = dashboard::dash_margen_servicio(&conn, desde, hasta, Periodo::Mes, &[]).unwrap();

    let esperadas: Vec<_> = esperado::SERVICIOS
        .iter()
        .map(|s| (s.nombre, s.neto, s.comisiones, s.margen))
        .collect();
    assert_eq!(filas(&reporte.servicios), esperadas);
    assert_eq!(reporte.periodos.len(), 1);
    assert_eq!(filas(&reporte.periodos[0].servicios), esperadas);
    // El abono retenido no entra: 2.128.000 − 319.000.
    assert_eq!(
        (
            reporte.total.neto,
            reporte.total.comisiones,
            reporte.total.margen
        ),
        (esperado::VENTAS_NETAS, 319_000, 1_809_000)
    );
}

#[test]
fn el_dueno_aporta_comision_0_y_cada_comision_cae_en_el_dia_de_su_asignacion() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let reporte = dashboard::dash_margen_servicio(&conn, desde, hasta, Periodo::Dia, &[]).unwrap();
    let dia = |clave: &str| {
        let p = reporte
            .periodos
            .iter()
            .find(|p| p.periodo == clave)
            .expect("bucket del día");
        filas(&p.servicios)
    };

    // 03-03: Diego (dueño) lleva los 3 de Bautizo; Ana, 2 de Inmersión y 1
    // de Curso.
    assert_eq!(
        dia("2026-03-03"),
        vec![
            ("Bautizo", 113_333, 0, 113_333),
            ("Curso Open Water", 250_000, 40_000, 210_000),
            ("Inmersión guiada", 56_667, 10_000, 46_667),
        ]
    );
    // 12-03: solo Diego, con 2 de Bautizo.
    assert_eq!(
        dia("2026-03-12"),
        vec![
            ("Bautizo", 90_000, 0, 90_000),
            ("Curso Open Water", 0, 0, 0),
            ("Inmersión guiada", 0, 0, 0),
        ]
    );
    // 04-03: V6 no tiene bruto pero retiene 20.000 de abono, que no entra.
    assert_eq!(
        dia("2026-03-04"),
        vec![
            ("Bautizo", 0, 0, 0),
            ("Curso Open Water", 0, 0, 0),
            ("Inmersión guiada", 90_000, 15_000, 75_000),
        ]
    );
    assert_eq!(reporte.periodos.len(), 14);
}

#[test]
fn el_filtro_de_servicio_deja_solo_los_servicios_elegidos() {
    let mut conn = comun::base();
    let ids = referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let reporte =
        dashboard::dash_margen_servicio(&conn, desde, hasta, Periodo::Mes, &[ids.inmersion])
            .unwrap();

    assert_eq!(
        filas(&reporte.servicios),
        vec![("Inmersión guiada", 822_916, 127_000, 695_916)]
    );
    assert_eq!(reporte.total.margen, 695_916);
}

#[test]
fn un_servicio_con_comisiones_y_sin_ventas_tiene_margen_negativo() {
    let mut conn = comun::base();
    let ids = referencia::cargar(&mut conn);

    // 13-03: solo hay registros de Carla (bono) y Rosa; se asigna un Curso
    // sin venta (día descuadrado).
    comun::asignar(&mut conn, ids.ana, ids.curso, 1, "2026-03-13");

    let reporte = dashboard::dash_margen_servicio(
        &conn,
        Some(f("2026-03-13")),
        Some(f("2026-03-13")),
        Periodo::Dia,
        &[],
    )
    .unwrap();

    assert_eq!(
        filas(&reporte.servicios),
        vec![("Curso Open Water", 0, 40_000, -40_000)]
    );
    assert_eq!(reporte.total.margen, -40_000);
}

#[test]
fn rechaza_un_rango_que_termina_antes_de_empezar() {
    let conn = comun::base();
    let error = dashboard::dash_margen_servicio(
        &conn,
        Some(f("2026-03-14")),
        Some(f("2026-03-01")),
        Periodo::Mes,
        &[],
    )
    .unwrap_err();
    assert_eq!(error.code(), "validacion");
}

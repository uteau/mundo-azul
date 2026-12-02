//! Dashboard: utilidad por período (ticket 13, RF-31, RN-38, RN-39, RN-41),
//! verificada contra el dataset de referencia.

mod comun;

use comun::f;
use comun::referencia::{self, esperado};
use mundoazul_lib::domain::periodo::Periodo;
use mundoazul_lib::reports::dashboard::{self, Utilidad, UtilidadPeriodo};

fn cifras(u: &Utilidad) -> (i64, i64, i64, i64, i64, i64, i64) {
    (
        u.ventas_netas,
        u.abonos_retenidos,
        u.otros_ingresos,
        u.ingresos,
        u.remuneraciones,
        u.costos,
        u.utilidad,
    )
}

#[test]
fn la_utilidad_diaria_coincide_con_el_calculo_a_mano_incluidos_los_dias_vacios() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let reporte = dashboard::dash_utilidad(&conn, desde, hasta, Periodo::Dia).unwrap();

    let obtenido: Vec<_> = reporte
        .periodos
        .iter()
        .map(|p: &UtilidadPeriodo| (p.periodo.clone(), cifras(&p.cifras)))
        .collect();
    let esperado_dias: Vec<_> = esperado::DIAS
        .iter()
        .map(|d| {
            (
                d.fecha.to_string(),
                (
                    d.ventas_netas,
                    d.abonos,
                    d.otros_ingresos,
                    d.ingresos,
                    d.remuneraciones,
                    d.costos,
                    d.utilidad,
                ),
            )
        })
        .collect();
    assert_eq!(obtenido, esperado_dias);

    assert_eq!(cifras(&reporte.total), totales_de_referencia());
}

fn totales_de_referencia() -> (i64, i64, i64, i64, i64, i64, i64) {
    (
        esperado::VENTAS_NETAS,
        esperado::ABONOS_RETENIDOS,
        esperado::OTROS_INGRESOS,
        esperado::INGRESOS,
        esperado::REMUNERACIONES,
        esperado::COSTOS,
        esperado::UTILIDAD,
    )
}

#[test]
fn la_utilidad_mensual_muestra_los_meses_sin_datos_en_cero() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);

    let reporte = dashboard::dash_utilidad(
        &conn,
        Some(f("2026-02-01")),
        Some(f("2026-04-30")),
        Periodo::Mes,
    )
    .unwrap();

    let obtenido: Vec<_> = reporte
        .periodos
        .iter()
        .map(|p| (p.periodo.as_str(), cifras(&p.cifras)))
        .collect();
    assert_eq!(
        obtenido,
        vec![
            ("2026-02", (0, 0, 0, 0, 0, 0, 0)),
            ("2026-03", totales_de_referencia()),
            ("2026-04", (0, 0, 0, 0, 0, 0, 0)),
        ]
    );
    assert_eq!(cifras(&reporte.total), totales_de_referencia());
}

#[test]
fn un_mes_cortado_por_el_rango_solo_suma_los_dias_dentro_del_rango() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);

    // Del 09-03 al 14-03: la segunda semana del escenario.
    let reporte = dashboard::dash_utilidad(
        &conn,
        Some(f("2026-03-09")),
        Some(f("2026-03-14")),
        Periodo::Mes,
    )
    .unwrap();

    let segunda_semana: i64 = esperado::DIAS[8..].iter().map(|d| d.utilidad).sum();
    assert_eq!(
        segunda_semana,
        87_000 + 256_500 + 106_000 + 30_000 - 27_000 + 101_000
    );
    assert_eq!(reporte.periodos.len(), 1);
    assert_eq!(reporte.periodos[0].periodo, "2026-03");
    assert_eq!(reporte.periodos[0].cifras.utilidad, segunda_semana);
    assert_eq!(reporte.total.utilidad, segunda_semana);
}

#[test]
fn sin_extremos_el_rango_va_del_primer_al_ultimo_hecho_registrado() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);

    let reporte = dashboard::dash_utilidad(&conn, None, None, Periodo::Dia).unwrap();

    // El 01-03 no tiene registros: el primer hecho es del 02-03.
    let fechas: Vec<_> = reporte
        .periodos
        .iter()
        .map(|p| p.periodo.as_str())
        .collect();
    let esperadas: Vec<_> = esperado::DIAS[1..].iter().map(|d| d.fecha).collect();
    assert_eq!(fechas, esperadas);
    assert_eq!(cifras(&reporte.total), totales_de_referencia());
}

#[test]
fn sin_datos_ni_extremos_no_hay_periodos() {
    let conn = comun::base();
    let reporte = dashboard::dash_utilidad(&conn, None, None, Periodo::Mes).unwrap();
    assert!(reporte.periodos.is_empty());
    assert_eq!(cifras(&reporte.total), (0, 0, 0, 0, 0, 0, 0));
}

#[test]
fn rechaza_un_rango_que_termina_antes_de_empezar() {
    let conn = comun::base();
    let error = dashboard::dash_utilidad(
        &conn,
        Some(f("2026-03-14")),
        Some(f("2026-03-01")),
        Periodo::Dia,
    )
    .unwrap_err();
    assert_eq!(error.code(), "validacion");
}

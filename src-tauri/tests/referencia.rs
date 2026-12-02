//! Dataset de referencia (ticket 12): las remuneraciones y los registros del
//! escenario coinciden con los totales calculados a mano en
//! `comun/referencia.rs`.

mod comun;

use std::collections::BTreeMap;

use chrono::NaiveDate;
use comun::f;
use comun::referencia::{self, esperado};
use mundoazul_lib::reports::remuneraciones;
use mundoazul_lib::services::costos::{self, FiltrosCostos};
use mundoazul_lib::services::dia;
use mundoazul_lib::services::otros_ingresos::{self, FiltrosOtrosIngresos};
use mundoazul_lib::services::ventas::{self, FiltrosVentas, Venta};

#[test]
fn las_remuneraciones_coinciden_con_el_calculo_a_mano() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let guias = remuneraciones::remuneraciones_guias(&conn, desde, hasta).unwrap();
    let por_guia: Vec<_> = guias
        .guias
        .iter()
        .map(|g| (g.nombre.as_str(), g.comisiones, g.bonos, g.total))
        .collect();
    let esperado_guias: Vec<_> = esperado::GUIAS
        .iter()
        .map(|g| (g.nombre, g.base, g.bonos, g.total))
        .collect();
    assert_eq!(por_guia, esperado_guias);
    assert_eq!(guias.total, esperado::TOTAL_GUIAS);

    let trabajadores = remuneraciones::remuneraciones_trabajadores(&conn, desde, hasta).unwrap();
    let por_trabajador: Vec<_> = trabajadores
        .trabajadores
        .iter()
        .map(|t| (t.nombre.as_str(), t.sueldos, t.bonos, t.total))
        .collect();
    let esperado_trabajadores: Vec<_> = esperado::TRABAJADORES
        .iter()
        .map(|t| (t.nombre, t.base, t.bonos, t.total))
        .collect();
    assert_eq!(por_trabajador, esperado_trabajadores);
    assert_eq!(trabajadores.total, esperado::TOTAL_TRABAJADORES);

    assert_eq!(guias.total + trabajadores.total, esperado::REMUNERACIONES);
}

#[test]
fn las_remuneraciones_de_cada_dia_coinciden_con_el_calculo_a_mano() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let guias = remuneraciones::remuneraciones_guias(&conn, desde, hasta).unwrap();
    let trabajadores = remuneraciones::remuneraciones_trabajadores(&conn, desde, hasta).unwrap();
    let mut por_dia: BTreeMap<NaiveDate, i64> = BTreeMap::new();
    for d in guias.guias.iter().flat_map(|g| &g.dias) {
        *por_dia.entry(d.fecha).or_default() += d.total;
    }
    for d in trabajadores.trabajadores.iter().flat_map(|t| &t.dias) {
        *por_dia.entry(d.fecha).or_default() += d.total;
    }

    for dia in &esperado::DIAS {
        let fecha = f(dia.fecha);
        assert_eq!(
            por_dia.get(&fecha).copied().unwrap_or(0),
            dia.remuneraciones,
            "remuneraciones del {fecha}"
        );
    }
}

#[test]
fn las_ventas_registradas_coinciden_con_el_calculo_a_mano() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let lista = ventas::ventas_listar(
        &conn,
        &FiltrosVentas {
            desde,
            hasta,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(lista.len() as i64, esperado::VENTAS);
    let suma = |m: fn(&Venta) -> i64| lista.iter().map(m).sum::<i64>();
    assert_eq!(suma(|v| v.montos.bruto), esperado::VENTAS_BRUTAS);
    assert_eq!(suma(|v| v.montos.descuento), esperado::DESCUENTOS);
    assert_eq!(suma(|v| v.montos.neto), esperado::VENTAS_NETAS);
    assert_eq!(suma(|v| v.montos.abonos), esperado::ABONOS_RETENIDOS);

    // Por día: neto y abonos.
    for dia in &esperado::DIAS {
        let del_dia: Vec<_> = lista.iter().filter(|v| v.fecha == f(dia.fecha)).collect();
        let neto: i64 = del_dia.iter().map(|v| v.montos.neto).sum();
        let abonos: i64 = del_dia.iter().map(|v| v.montos.abonos).sum();
        assert_eq!(
            (neto, abonos),
            (dia.ventas_netas, dia.abonos),
            "ventas del {}",
            dia.fecha
        );
    }

    // Por servicio: personas, inasistencias, bruto y abonos (el reparto del
    // descuento lo verifican los reportes por servicio).
    for s in &esperado::SERVICIOS {
        let items: Vec<_> = lista
            .iter()
            .flat_map(|v| &v.items)
            .filter(|i| i.servicio_nombre == s.nombre)
            .collect();
        let obtenido = (
            items.iter().map(|i| i.bucearon).sum::<i64>(),
            items.iter().map(|i| i.inasistencias).sum::<i64>(),
            items.iter().map(|i| i.bruto).sum::<i64>(),
            items.iter().map(|i| i.abono_retenido).sum::<i64>(),
        );
        assert_eq!(
            obtenido,
            (s.personas, s.inasistencias, s.bruto, s.abonos),
            "{}",
            s.nombre
        );
    }

    // Descuentos por motivo.
    for &(motivo, cantidad, monto) in &esperado::DESCUENTOS_POR_MOTIVO {
        let con_motivo: Vec<_> = lista
            .iter()
            .filter(|v| v.motivo_descuento_nombre.as_deref() == Some(motivo))
            .collect();
        let total: i64 = con_motivo.iter().map(|v| v.descuento).sum();
        assert_eq!(
            (con_motivo.len() as i64, total),
            (cantidad, monto),
            "{motivo}"
        );
    }
}

#[test]
fn los_costos_y_otros_ingresos_coinciden_con_el_calculo_a_mano() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);
    let (desde, hasta) = referencia::rango();

    let c = costos::costos_listar(
        &conn,
        &FiltrosCostos {
            desde,
            hasta,
            categoria_id: None,
        },
    )
    .unwrap();
    assert_eq!(c.total, esperado::COSTOS);
    let o = otros_ingresos::otros_ingresos_listar(
        &conn,
        &FiltrosOtrosIngresos {
            desde,
            hasta,
            categoria_id: None,
        },
    )
    .unwrap();
    assert_eq!(o.total, esperado::OTROS_INGRESOS);

    let mut costos_por_categoria: BTreeMap<&str, i64> = BTreeMap::new();
    for costo in &c.costos {
        *costos_por_categoria
            .entry(&costo.categoria_nombre)
            .or_default() += costo.monto;
    }
    assert_eq!(
        costos_por_categoria.into_iter().collect::<Vec<_>>(),
        esperado::COSTOS_POR_CATEGORIA.to_vec()
    );
    let mut otros_por_categoria: BTreeMap<&str, i64> = BTreeMap::new();
    for otro in &o.otros_ingresos {
        *otros_por_categoria
            .entry(&otro.categoria_nombre)
            .or_default() += otro.monto;
    }
    assert_eq!(
        otros_por_categoria.into_iter().collect::<Vec<_>>(),
        esperado::OTROS_INGRESOS_POR_CATEGORIA.to_vec()
    );

    for dia in &esperado::DIAS {
        let fecha = f(dia.fecha);
        let costos_del_dia: i64 = c
            .costos
            .iter()
            .filter(|x| x.fecha == fecha)
            .map(|x| x.monto)
            .sum();
        let otros_del_dia: i64 = o
            .otros_ingresos
            .iter()
            .filter(|x| x.fecha == fecha)
            .map(|x| x.monto)
            .sum();
        assert_eq!(
            (costos_del_dia, otros_del_dia),
            (dia.costos, dia.otros_ingresos),
            "{fecha}"
        );
    }
}

#[test]
fn solo_el_dia_descuadrado_del_escenario_aparece_como_descuadrado() {
    let mut conn = comun::base();
    referencia::cargar(&mut conn);

    let descuadrados =
        dia::dias_descuadrados(&conn, f(esperado::DESDE), f(esperado::HASTA)).unwrap();

    let obtenido: Vec<_> = descuadrados
        .iter()
        .flat_map(|d| {
            d.servicios
                .iter()
                .map(move |s| (d.fecha, s.servicio_nombre.as_str(), s.bucearon, s.asignadas))
        })
        .collect();
    let esperados: Vec<_> = esperado::DESCUADRES
        .iter()
        .map(|&(fecha, servicio, bucearon, asignadas)| (f(fecha), servicio, bucearon, asignadas))
        .collect();
    assert_eq!(obtenido, esperados);
}

/// Revisa la aritmética del cálculo a mano: las filas de cada tabla suman sus
/// totales y cada fila cumple RN-38, RN-39 y RN-40. No llama a la aplicación.
#[test]
fn los_totales_a_mano_son_consistentes_entre_si() {
    use esperado::*;
    let suma = |it: &mut dyn Iterator<Item = i64>| it.sum::<i64>();

    assert_eq!(VENTAS_BRUTAS - DESCUENTOS, VENTAS_NETAS);
    assert_eq!(VENTAS_NETAS + ABONOS_RETENIDOS + OTROS_INGRESOS, INGRESOS);
    assert_eq!(COMISIONES + SUELDOS + BONOS, REMUNERACIONES);
    assert_eq!(TOTAL_GUIAS + TOTAL_TRABAJADORES, REMUNERACIONES);
    assert_eq!(INGRESOS - REMUNERACIONES - COSTOS, UTILIDAD);

    for s in &SERVICIOS {
        assert_eq!(s.bruto - s.descuento, s.neto, "{}", s.nombre);
        assert_eq!(s.neto - s.comisiones, s.margen, "{}", s.nombre);
    }
    assert_eq!(
        suma(&mut SERVICIOS.iter().map(|s| s.personas)),
        PERSONAS_QUE_BUCEARON
    );
    assert_eq!(
        suma(&mut SERVICIOS.iter().map(|s| s.inasistencias)),
        INASISTENCIAS
    );
    assert_eq!(suma(&mut SERVICIOS.iter().map(|s| s.bruto)), VENTAS_BRUTAS);
    assert_eq!(suma(&mut SERVICIOS.iter().map(|s| s.descuento)), DESCUENTOS);
    assert_eq!(suma(&mut SERVICIOS.iter().map(|s| s.neto)), VENTAS_NETAS);
    assert_eq!(
        suma(&mut SERVICIOS.iter().map(|s| s.abonos)),
        ABONOS_RETENIDOS
    );
    assert_eq!(
        suma(&mut SERVICIOS.iter().map(|s| s.comisiones)),
        COMISIONES
    );

    for p in GUIAS.iter().chain(&TRABAJADORES) {
        assert_eq!(p.base + p.bonos, p.total, "{}", p.nombre);
    }
    assert_eq!(suma(&mut GUIAS.iter().map(|p| p.base)), COMISIONES);
    assert_eq!(suma(&mut GUIAS.iter().map(|p| p.total)), TOTAL_GUIAS);
    assert_eq!(suma(&mut TRABAJADORES.iter().map(|p| p.base)), SUELDOS);
    assert_eq!(
        suma(&mut TRABAJADORES.iter().map(|p| p.total)),
        TOTAL_TRABAJADORES
    );
    assert_eq!(
        suma(&mut GUIAS.iter().chain(&TRABAJADORES).map(|p| p.bonos)),
        BONOS
    );

    assert_eq!(suma(&mut COSTOS_POR_CATEGORIA.iter().map(|c| c.1)), COSTOS);
    assert_eq!(
        suma(&mut OTROS_INGRESOS_POR_CATEGORIA.iter().map(|c| c.1)),
        OTROS_INGRESOS
    );
    assert_eq!(
        suma(&mut DESCUENTOS_POR_MOTIVO.iter().map(|d| d.2)),
        DESCUENTOS
    );

    for d in &DIAS {
        assert_eq!(
            d.ventas_netas + d.abonos + d.otros_ingresos,
            d.ingresos,
            "{}",
            d.fecha
        );
        assert_eq!(
            d.ingresos - d.remuneraciones - d.costos,
            d.utilidad,
            "{}",
            d.fecha
        );
    }
    assert_eq!(suma(&mut DIAS.iter().map(|d| d.ventas_netas)), VENTAS_NETAS);
    assert_eq!(suma(&mut DIAS.iter().map(|d| d.abonos)), ABONOS_RETENIDOS);
    assert_eq!(
        suma(&mut DIAS.iter().map(|d| d.otros_ingresos)),
        OTROS_INGRESOS
    );
    assert_eq!(
        suma(&mut DIAS.iter().map(|d| d.remuneraciones)),
        REMUNERACIONES
    );
    assert_eq!(suma(&mut DIAS.iter().map(|d| d.costos)), COSTOS);
    assert_eq!(suma(&mut DIAS.iter().map(|d| d.utilidad)), UTILIDAD);
}

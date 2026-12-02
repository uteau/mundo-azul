//! Reparto del descuento de una venta entre sus ítems (RN-16): proporcional
//! al bruto de cada ítem, por mayor resto, de modo que la suma por servicio
//! sea exactamente el neto. Se prueba guardando la venta y leyéndola en el
//! reporte de ventas por servicio, como pide la costura de servicio.

mod comun;

use comun::{f, hoy};
use mundoazul_lib::domain::periodo::Periodo;
use mundoazul_lib::reports::dashboard;
use mundoazul_lib::services::ventas::{self, ItemInput, VentaInput};

/// Un ítem de la venta: precio unitario, cantidad e inasistencias.
struct Item {
    precio: i64,
    cantidad: i64,
    inasistencias: i64,
}

fn item(precio: i64, cantidad: i64) -> Item {
    Item {
        precio,
        cantidad,
        inasistencias: 0,
    }
}

/// Un ítem en el que nadie se presentó: su bruto es 0.
fn nadie_buceo(precio: i64, cantidad: i64) -> Item {
    Item {
        precio,
        cantidad,
        inasistencias: cantidad,
    }
}

/// Lo que muestra el reporte de una venta guardada.
struct Resultado {
    /// Neto de cada servicio en el reporte, en el orden de los ítems.
    netos: Vec<i64>,
    /// Neto de la venta guardada y obtenida.
    neto_venta: i64,
}

/// Guarda, en una base nueva, una venta del 05-03-2026 con un servicio
/// distinto por ítem ("Servicio 1", "Servicio 2", …, en el orden de los
/// ítems) y `descuento`, y lee el neto por servicio en el reporte de ventas
/// por servicio de ese día.
fn vender_y_reportar(items: &[Item], descuento: i64) -> Resultado {
    let mut conn = comun::base();
    let items: Vec<ItemInput> = items
        .iter()
        .enumerate()
        .map(|(i, it)| ItemInput {
            servicio_id: comun::servicio_con_precio(
                &conn,
                &format!("Servicio {}", i + 1),
                "2026-01-01",
                it.precio,
            ),
            cantidad: it.cantidad,
            inasistencias: it.inasistencias,
            ..Default::default()
        })
        .collect();
    let motivo =
        (descuento > 0).then(|| ventas::motivo_guardar(&conn, None, "Promoción").unwrap().id);
    let id = ventas::venta_guardar(
        &mut conn,
        VentaInput {
            fecha: f("2026-03-05"),
            items,
            descuento,
            motivo_descuento_id: motivo,
            ..Default::default()
        },
        hoy(),
    )
    .unwrap();

    let dia = Some(f("2026-03-05"));
    let reporte = dashboard::dash_ventas_por_servicio(&conn, dia, dia, Periodo::Dia, &[]).unwrap();
    Resultado {
        netos: reporte.servicios.iter().map(|s| s.cifras.neto).collect(),
        neto_venta: ventas::venta_obtener(&conn, id).unwrap().montos.neto,
    }
}

#[test]
fn el_peso_que_falta_va_al_item_de_mayor_resto() {
    // V3 del dataset de referencia: brutos 120.000 y 60.000, descuento
    // 10.000 → partes 6.666,67 y 3.333,33 → 6.667 y 3.333.
    let r = vender_y_reportar(&[item(40_000, 3), item(30_000, 2)], 10_000);
    assert_eq!(r.netos, vec![113_333, 56_667]);

    // V11: brutos 90.000, 90.000 y 250.000, descuento 20.000 → partes
    // 4.186,05 + 4.186,05 + 11.627,91 → 4.186, 4.186 y 11.628.
    let r = vender_y_reportar(
        &[item(90_000, 1), item(90_000, 1), item(250_000, 1)],
        20_000,
    );
    assert_eq!(r.netos, vec![85_814, 85_814, 238_372]);
}

#[test]
fn la_suma_por_servicio_siempre_es_el_neto_de_la_venta() {
    let casos: Vec<(Vec<Item>, i64)> = vec![
        (vec![item(1, 1), item(1, 1), item(1, 1)], 2),
        (vec![item(1, 1), item(1, 1), item(1, 1)], 1),
        (
            vec![
                item(30_000, 1),
                item(45_000, 1),
                item(250_000, 1),
                nadie_buceo(40_000, 2),
            ],
            9_999,
        ),
        (
            vec![
                item(7, 1),
                item(11, 1),
                item(13, 1),
                item(17, 1),
                item(19, 1),
            ],
            66,
        ),
        (vec![item(100_000, 1), item(1, 1)], 99_999),
        ((0..7).map(|_| item(3, 1)).collect(), 5),
        (
            vec![item(250_000, 1), item(250_000, 1), item(250_000, 1)],
            1,
        ),
        (vec![item(180_000, 1), nadie_buceo(90_000, 1)], 0),
    ];
    for (items, descuento) in casos {
        let brutos: Vec<i64> = items
            .iter()
            .map(|i| (i.cantidad - i.inasistencias) * i.precio)
            .collect();
        let r = vender_y_reportar(&items, descuento);
        assert_eq!(r.netos.len(), items.len(), "{brutos:?}");
        assert_eq!(
            r.netos.iter().sum::<i64>(),
            r.neto_venta,
            "{brutos:?} / {descuento}"
        );
        for (neto, bruto) in r.netos.iter().zip(&brutos) {
            assert!(
                *neto >= 0 && neto <= bruto,
                "{brutos:?} / {descuento} → {:?}",
                r.netos
            );
        }
    }
}

#[test]
fn un_solo_item_se_lleva_todo_el_descuento() {
    let r = vender_y_reportar(&[item(180_000, 1)], 5_000);
    assert_eq!(r.netos, vec![175_000]);
    assert_eq!(r.neto_venta, 175_000);
}

#[test]
fn con_bruto_0_no_se_reparte_nada() {
    // Nadie se presentó: la venta no puede tener descuento (RN-12).
    let r = vender_y_reportar(&[nadie_buceo(40_000, 2)], 0);
    assert_eq!(r.netos, vec![0]);
    let r = vender_y_reportar(&[nadie_buceo(40_000, 2), nadie_buceo(30_000, 1)], 0);
    assert_eq!(r.netos, vec![0, 0]);
    // Un ítem sin personas que bucearon no recibe parte del descuento.
    let r = vender_y_reportar(&[nadie_buceo(40_000, 1), item(90_000, 1)], 3_000);
    assert_eq!(r.netos, vec![0, 87_000]);
}

#[test]
fn con_restos_empatados_el_peso_va_al_primer_item() {
    // Brutos 10, 10 y 10, descuento 2: partes de 0,67 cada una; los tres
    // empatan y los 2 pesos van a los dos primeros.
    let r = vender_y_reportar(&[item(10, 1), item(10, 1), item(10, 1)], 2);
    assert_eq!(r.netos, vec![9, 9, 10]);
    // Brutos 4, 3 y 3, descuento 5: partes 2 + 1,5 + 1,5; sobra 1 peso y el
    // 2.º y el 3.º empatan con resto 0,5, así que va al 2.º.
    let r = vender_y_reportar(&[item(4, 1), item(3, 1), item(3, 1)], 5);
    assert_eq!(r.netos, vec![2, 1, 2]);
}

#[test]
fn sin_descuento_cada_servicio_queda_con_su_bruto() {
    let r = vender_y_reportar(&[item(40_000, 1), item(30_000, 1)], 0);
    assert_eq!(r.netos, vec![40_000, 30_000]);
}

//! Reparto del descuento de una venta entre sus ítems (RN-16): proporcional
//! al bruto de cada ítem, por mayor resto, de modo que la suma por servicio
//! sea exactamente el neto.

use mundoazul_lib::domain::venta::repartir_descuento;

#[test]
fn el_peso_que_falta_va_al_item_de_mayor_resto() {
    // V3 del dataset de referencia: 6.666,67 y 3.333,33.
    assert_eq!(
        repartir_descuento(&[120_000, 60_000], 10_000),
        vec![6_667, 3_333]
    );
    // V11: 4.186,05 + 4.186,05 + 11.627,91.
    assert_eq!(
        repartir_descuento(&[90_000, 90_000, 250_000], 20_000),
        vec![4_186, 4_186, 11_628]
    );
}

#[test]
fn la_suma_de_las_partes_siempre_es_el_descuento() {
    let casos: &[(&[i64], i64)] = &[
        (&[1, 1, 1], 2),
        (&[1, 1, 1], 1),
        (&[30_000, 45_000, 250_000, 0], 9_999),
        (&[7, 11, 13, 17, 19], 66),
        (&[100_000, 1], 99_999),
        (&[3, 3, 3, 3, 3, 3, 3], 5),
        (&[250_000, 250_000, 250_000], 1),
        (&[180_000, 0], 0),
    ];
    for (brutos, descuento) in casos {
        let partes = repartir_descuento(brutos, *descuento);
        assert_eq!(partes.len(), brutos.len(), "{brutos:?}");
        assert_eq!(
            partes.iter().sum::<i64>(),
            *descuento,
            "{brutos:?} / {descuento}"
        );
        for (parte, bruto) in partes.iter().zip(brutos.iter()) {
            assert!(
                *parte >= 0 && parte <= bruto,
                "{brutos:?} / {descuento} → {partes:?}"
            );
        }
    }
}

#[test]
fn un_solo_item_se_lleva_todo_el_descuento() {
    assert_eq!(repartir_descuento(&[180_000], 5_000), vec![5_000]);
}

#[test]
fn con_bruto_0_no_se_reparte_nada() {
    // Nadie se presentó: la venta no puede tener descuento (RN-12).
    assert_eq!(repartir_descuento(&[0], 0), vec![0]);
    assert_eq!(repartir_descuento(&[0, 0], 0), vec![0, 0]);
    // Un ítem sin personas que bucearon no recibe parte del descuento.
    assert_eq!(repartir_descuento(&[0, 90_000], 3_000), vec![0, 3_000]);
}

#[test]
fn con_restos_empatados_el_peso_va_al_primer_item() {
    // 0,67 cada uno: los tres empatan; sobran 2 pesos para los dos primeros.
    assert_eq!(repartir_descuento(&[10, 10, 10], 2), vec![1, 1, 0]);
    // 2 + 1,5 + 1,5: sobra 1 peso y el 2.º y el 3.º empatan con resto 0,5.
    assert_eq!(repartir_descuento(&[4, 3, 3], 5), vec![2, 2, 1]);
}

#[test]
fn sin_descuento_todas_las_partes_son_0() {
    assert_eq!(repartir_descuento(&[40_000, 30_000], 0), vec![0, 0]);
}

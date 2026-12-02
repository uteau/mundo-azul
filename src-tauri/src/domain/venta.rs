//! Cálculo de una venta y reparto del descuento (docs/02-diseno.md §3.4).
//!
//! Los montos de una venta no se guardan (D-13): se derivan siempre de sus
//! ítems y su descuento con `calcular`.

use serde::Serialize;

/// Lo que el cálculo necesita de un ítem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemCalculo {
    pub cantidad: i64,
    pub precio_unitario: i64,
    pub inasistencias: i64,
    pub abono_retenido: i64,
}

impl ItemCalculo {
    /// Personas que se presentaron.
    pub fn bucearon(&self) -> i64 {
        self.cantidad - self.inasistencias
    }

    /// Lo que pagan las personas que bucearon, antes del descuento.
    pub fn bruto(&self) -> i64 {
        self.bucearon() * self.precio_unitario
    }
}

/// Abono retenido que se propone para un ítem (RN-07): el 50 % de lo que
/// pagaban las personas que no se presentaron, redondeado hacia arriba en
/// medio peso. Sin inasistencias es 0.
pub fn abono_propuesto(inasistencias: i64, precio_unitario: i64) -> i64 {
    (inasistencias * precio_unitario + 1) / 2
}

/// Montos derivados de una venta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Montos {
    /// Σ bucearon × precio unitario.
    pub bruto: i64,
    pub descuento: i64,
    /// bruto − descuento.
    pub neto: i64,
    /// Σ abonos retenidos.
    pub abonos: i64,
    /// neto + abonos.
    pub ingreso: i64,
}

pub fn calcular(items: &[ItemCalculo], descuento: i64) -> Montos {
    let bruto = items.iter().map(ItemCalculo::bruto).sum();
    let abonos = items.iter().map(|i| i.abono_retenido).sum();
    let neto = bruto - descuento;
    Montos {
        bruto,
        descuento,
        neto,
        abonos,
        ingreso: neto + abonos,
    }
}

/// Reparte `descuento` entre ítems de bruto `brutos` en proporción a su bruto
/// (RN-16), por **mayor resto**: cada ítem recibe la parte entera de
/// `descuento × bruto / Σ bruto` y los pesos que faltan van, de a uno, a los
/// ítems de mayor resto; ante restos iguales, al que viene primero. La suma
/// de las partes es exactamente `descuento`.
///
/// Con Σ bruto 0 la venta no tiene descuento (RN-12) y todas las partes son 0.
pub(crate) fn repartir_descuento(brutos: &[i64], descuento: i64) -> Vec<i64> {
    let total: i128 = brutos.iter().map(|&b| i128::from(b)).sum();
    if total == 0 {
        return vec![0; brutos.len()];
    }
    let d = i128::from(descuento);
    let mut partes = Vec::with_capacity(brutos.len());
    let mut restos = Vec::with_capacity(brutos.len());
    for (i, &b) in brutos.iter().enumerate() {
        let producto = d * i128::from(b);
        partes.push((producto / total) as i64);
        restos.push((producto % total, i));
    }
    let faltan = descuento - partes.iter().sum::<i64>();
    // Mayor resto primero; a igual resto, el de menor posición.
    restos.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, i) in restos.iter().take(faltan as usize) {
        partes[i] += 1;
    }
    partes
}

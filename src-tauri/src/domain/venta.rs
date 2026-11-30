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

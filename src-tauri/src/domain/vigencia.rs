//! Valor vigente a una fecha para precios, comisiones y sueldos (RN-25).
//! Cálculos puros, sin base de datos.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Un valor (precio, comisión o sueldo diario) que rige desde una fecha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vigencia {
    pub id: i64,
    pub vigente_desde: NaiveDate,
    pub valor: i64,
}

/// Lo que el editor envía para agregar (`id: None`) o corregir una vigencia.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct VigenciaInput {
    pub id: Option<i64>,
    pub vigente_desde: NaiveDate,
    pub valor: i64,
}

/// RN-25: la vigencia más reciente cuyo inicio es ≤ `fecha`, o `None` si
/// todas empiezan después.
pub fn vigente_a(vigencias: &[Vigencia], fecha: NaiveDate) -> Option<&Vigencia> {
    vigencias
        .iter()
        .filter(|v| v.vigente_desde <= fecha)
        .max_by_key(|v| v.vigente_desde)
}

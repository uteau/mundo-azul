//! Agrupación por período: diario o mensual (RF-27).

use chrono::{Datelike, Months, NaiveDate};
use serde::{Deserialize, Serialize};

/// Cómo se agrupan las cifras del dashboard en el tiempo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Periodo {
    /// Un bucket por día: clave `aaaa-mm-dd`.
    Dia,
    /// Un bucket por mes calendario: clave `aaaa-mm`.
    Mes,
}

impl Periodo {
    /// Clave del bucket al que pertenece `fecha`.
    pub fn clave(self, fecha: NaiveDate) -> String {
        match self {
            Periodo::Dia => fecha.format("%Y-%m-%d").to_string(),
            Periodo::Mes => fecha.format("%Y-%m").to_string(),
        }
    }

    /// Claves de todos los buckets entre `desde` y `hasta` (inclusive), en
    /// orden, tengan o no datos. Un mes cortado por el rango es un bucket.
    pub fn claves(self, desde: NaiveDate, hasta: NaiveDate) -> Vec<String> {
        let mut claves = Vec::new();
        let mut actual = match self {
            Periodo::Dia => desde,
            Periodo::Mes => desde.with_day(1).expect("día 1 existe"),
        };
        while actual <= hasta {
            claves.push(self.clave(actual));
            actual = match self {
                Periodo::Dia => actual.succ_opt(),
                Periodo::Mes => actual.checked_add_months(Months::new(1)),
            }
            .expect("fecha dentro del calendario");
        }
        claves
    }
}

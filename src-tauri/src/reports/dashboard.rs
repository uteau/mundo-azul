//! Reportes de dashboard. Ver docs/02-diseno.md §3.4.
//!
//! Todas las cifras se imputan por la fecha del hecho (RN-41): la venta por
//! su fecha de actividad, la comisión por la fecha de la asignación, el
//! sueldo por el día trabajado, el bono, el costo y el otro ingreso por su
//! fecha.

use std::collections::BTreeMap;
use std::ops::AddAssign;

use chrono::NaiveDate;
use rusqlite::Connection;
use serde::Serialize;

use crate::domain::fecha;
use crate::domain::periodo::Periodo;
use crate::error::AppResult;

/// Ingresos, remuneraciones, costos y utilidad de una ventana de tiempo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Utilidad {
    /// Σ (bruto − descuento) de las ventas.
    pub ventas_netas: i64,
    pub abonos_retenidos: i64,
    pub otros_ingresos: i64,
    /// `ventas_netas + abonos_retenidos + otros_ingresos` (RN-38).
    pub ingresos: i64,
    /// Comisiones + días trabajados + bonos; el dueño no suma (RN-27).
    pub remuneraciones: i64,
    pub costos: i64,
    /// `ingresos − remuneraciones − costos` (RN-39).
    pub utilidad: i64,
}

impl Utilidad {
    fn cerrar(mut self) -> Self {
        self.ingresos = self.ventas_netas + self.abonos_retenidos + self.otros_ingresos;
        self.utilidad = self.ingresos - self.remuneraciones - self.costos;
        self
    }
}

impl AddAssign for Utilidad {
    fn add_assign(&mut self, o: Self) {
        self.ventas_netas += o.ventas_netas;
        self.abonos_retenidos += o.abonos_retenidos;
        self.otros_ingresos += o.otros_ingresos;
        self.ingresos += o.ingresos;
        self.remuneraciones += o.remuneraciones;
        self.costos += o.costos;
        self.utilidad += o.utilidad;
    }
}

/// Un bucket del gráfico de utilidad.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UtilidadPeriodo {
    /// `aaaa-mm-dd` (diario) o `aaaa-mm` (mensual).
    pub periodo: String,
    #[serde(flatten)]
    pub cifras: Utilidad,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DashUtilidad {
    /// Todos los buckets del rango en orden, también los vacíos (en 0).
    pub periodos: Vec<UtilidadPeriodo>,
    pub total: Utilidad,
}

const RANGO: &str = "(?1 IS NULL OR fecha >= ?1) AND (?2 IS NULL OR fecha <= ?2)";

/// Utilidad por período entre `desde` y `hasta` (inclusive). Un extremo
/// `None` se toma del primer o último hecho registrado; sin extremos ni
/// datos no hay buckets.
pub fn dash_utilidad(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
) -> AppResult<DashUtilidad> {
    fecha::rango(desde, hasta)?;

    let mut por_dia: BTreeMap<NaiveDate, Utilidad> = BTreeMap::new();
    let mut sumar = |sql: &str, campo: fn(&mut Utilidad) -> &mut i64| -> AppResult<()> {
        let mut stmt = conn.prepare(sql)?;
        let filas = stmt
            .query_map(rusqlite::params![desde, hasta], |r| {
                Ok((r.get::<_, NaiveDate>(0)?, r.get::<_, i64>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for (dia, monto) in filas {
            *campo(por_dia.entry(dia).or_default()) += monto;
        }
        Ok(())
    };

    sumar(
        &format!(
            "SELECT fecha, SUM(bruto) - descuento FROM v_venta_item
             WHERE {RANGO} GROUP BY venta_id"
        ),
        |u| &mut u.ventas_netas,
    )?;
    sumar(
        &format!(
            "SELECT fecha, SUM(abono_retenido) FROM v_venta_item WHERE {RANGO} GROUP BY fecha"
        ),
        |u| &mut u.abonos_retenidos,
    )?;
    sumar(
        &format!("SELECT fecha, SUM(monto) FROM otro_ingreso WHERE {RANGO} GROUP BY fecha"),
        |u| &mut u.otros_ingresos,
    )?;
    sumar(
        &format!("SELECT fecha, SUM(monto) FROM costo WHERE {RANGO} GROUP BY fecha"),
        |u| &mut u.costos,
    )?;
    // RN-27: el dueño no cobra comisión ni recibe bonos.
    sumar(
        &format!(
            "SELECT fecha, SUM(c.total) FROM v_comision_detalle c
             JOIN personal p ON p.id = c.guia_id
             WHERE p.es_dueno = 0 AND {RANGO} GROUP BY fecha"
        ),
        |u| &mut u.remuneraciones,
    )?;
    sumar(
        &format!("SELECT fecha, SUM(monto) FROM dia_trabajado WHERE {RANGO} GROUP BY fecha"),
        |u| &mut u.remuneraciones,
    )?;
    sumar(
        &format!(
            "SELECT fecha, SUM(monto) FROM bono b JOIN personal p ON p.id = b.personal_id
             WHERE p.es_dueno = 0 AND {RANGO} GROUP BY fecha"
        ),
        |u| &mut u.remuneraciones,
    )?;

    let primero = desde.or_else(|| por_dia.keys().next().copied());
    let ultimo = hasta.or_else(|| por_dia.keys().next_back().copied());
    let mut buckets: BTreeMap<String, Utilidad> = match (primero, ultimo) {
        (Some(a), Some(b)) if a <= b => periodo
            .claves(a, b)
            .into_iter()
            .map(|c| (c, Utilidad::default()))
            .collect(),
        _ => BTreeMap::new(),
    };
    let mut total = Utilidad::default();
    for (dia, cifras) in por_dia {
        let cifras = cifras.cerrar();
        *buckets.entry(periodo.clave(dia)).or_default() += cifras;
        total += cifras;
    }

    Ok(DashUtilidad {
        periodos: buckets
            .into_iter()
            .map(|(periodo, cifras)| UtilidadPeriodo { periodo, cifras })
            .collect(),
        total,
    })
}

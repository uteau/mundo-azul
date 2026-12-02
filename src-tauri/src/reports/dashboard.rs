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
use crate::domain::venta::repartir_descuento;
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
    /// Completa `ingresos` y `utilidad` a partir de las demás cifras.
    fn con_ingresos_y_utilidad(mut self) -> Self {
        self.ingresos = self.ventas_netas + self.abonos_retenidos + self.otros_ingresos;
        self.utilidad = self.ingresos - self.remuneraciones - self.costos;
        self
    }
}

impl AddAssign for Utilidad {
    fn add_assign(&mut self, otra: Self) {
        self.ventas_netas += otra.ventas_netas;
        self.abonos_retenidos += otra.abonos_retenidos;
        self.otros_ingresos += otra.otros_ingresos;
        self.ingresos += otra.ingresos;
        self.remuneraciones += otra.remuneraciones;
        self.costos += otra.costos;
        self.utilidad += otra.utilidad;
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

/// Claves de todos los buckets del rango, en orden. Un extremo `None` se
/// toma del primer o último de `fechas` (las de los hechos registrados); sin
/// extremos ni hechos no hay buckets.
fn claves_del_rango(
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
    fechas: impl Iterator<Item = NaiveDate> + Clone,
) -> Vec<String> {
    let primero = desde.or_else(|| fechas.clone().min());
    let ultimo = hasta.or_else(|| fechas.max());
    match (primero, ultimo) {
        (Some(a), Some(b)) if a <= b => periodo.claves(a, b),
        _ => Vec::new(),
    }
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

    // El descuento es uno por venta: se resta una vez del bruto de sus ítems.
    sumar(
        &format!(
            "SELECT fecha, SUM(neto) FROM (
                 SELECT fecha, SUM(bruto) - descuento AS neto FROM v_venta_item
                 WHERE {RANGO} GROUP BY venta_id, fecha, descuento
             ) GROUP BY fecha"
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
    sumar(
        &format!("SELECT fecha, SUM(monto) FROM dia_trabajado WHERE {RANGO} GROUP BY fecha"),
        |u| &mut u.remuneraciones,
    )?;
    sumar(
        &format!(
            "SELECT fecha, SUM(monto) FROM bono b {} WHERE {RANGO} GROUP BY fecha",
            super::sin_dueno("b.personal_id")
        ),
        |u| &mut u.remuneraciones,
    )?;
    for ((dia, _), total) in comisiones_por_dia_y_servicio(conn, desde, hasta)? {
        por_dia.entry(dia).or_default().remuneraciones += total;
    }

    let mut buckets: BTreeMap<String, Utilidad> =
        claves_del_rango(desde, hasta, periodo, por_dia.keys().copied())
            .into_iter()
            .map(|c| (c, Utilidad::default()))
            .collect();
    let mut total = Utilidad::default();
    for (dia, cifras) in por_dia {
        let cifras = cifras.con_ingresos_y_utilidad();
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

// ---------------------------------------------------------------------------
// Reportes por servicio: ventas (RF-27) y margen (RF-32).
// ---------------------------------------------------------------------------

/// Personas que bucearon y monto neto de un servicio.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct VentasServicio {
    /// Personas que bucearon (sin inasistencias).
    pub personas: i64,
    /// Bruto del servicio menos su parte del descuento (RN-16).
    pub neto: i64,
}

impl AddAssign for VentasServicio {
    fn add_assign(&mut self, o: Self) {
        self.personas += o.personas;
        self.neto += o.neto;
    }
}

/// Las cifras `C` de un servicio.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PorServicio<C> {
    pub servicio_id: i64,
    pub nombre: String,
    #[serde(flatten)]
    pub cifras: C,
}

/// Un bucket: las cifras de cada servicio del reporte y su suma.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PeriodoPorServicio<C> {
    /// `aaaa-mm-dd` (diario) o `aaaa-mm` (mensual).
    pub periodo: String,
    /// Los mismos servicios que [`DashPorServicio::servicios`], en el mismo
    /// orden, también los que no tienen cifras en el bucket (en 0).
    pub servicios: Vec<PorServicio<C>>,
    #[serde(flatten)]
    pub cifras: C,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DashPorServicio<C> {
    /// Todos los buckets del rango en orden, también los vacíos (en 0).
    pub periodos: Vec<PeriodoPorServicio<C>>,
    /// Totales del rango por servicio, ordenados por nombre. Solo los
    /// servicios con cifras en el rango (y entre los elegidos, si se filtró).
    pub servicios: Vec<PorServicio<C>>,
    pub total: C,
}

/// Margen de un servicio (RN-40). El abono retenido no entra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct MargenServicio {
    /// Ventas netas del servicio, con el descuento repartido (RN-16).
    pub neto: i64,
    /// Σ personas × comisión de las asignaciones del servicio; el dueño
    /// aporta 0 (RN-27).
    pub comisiones: i64,
    /// `neto − comisiones`.
    pub margen: i64,
}

impl AddAssign for MargenServicio {
    fn add_assign(&mut self, o: Self) {
        self.neto += o.neto;
        self.comisiones += o.comisiones;
        self.margen += o.margen;
    }
}

pub type DashVentasPorServicio = DashPorServicio<VentasServicio>;
pub type DashMargenServicio = DashPorServicio<MargenServicio>;

/// Margen por servicio entre `desde` y `hasta` (inclusive): ventas netas del
/// servicio (descuento repartido, RN-16) menos las comisiones de sus
/// asignaciones (RN-40), la venta por su fecha y la comisión por la de su
/// asignación. `servicio_ids` vacío = todos los servicios.
pub fn dash_margen_servicio(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
    servicio_ids: &[i64],
) -> AppResult<DashMargenServicio> {
    fecha::rango(desde, hasta)?;
    let mut por_dia_y_servicio: BTreeMap<(NaiveDate, i64), MargenServicio> = BTreeMap::new();
    for (clave, v) in ventas_por_dia_y_servicio(conn, desde, hasta)? {
        por_dia_y_servicio.entry(clave).or_default().neto += v.neto;
    }
    for (clave, total) in comisiones_por_dia_y_servicio(conn, desde, hasta)? {
        por_dia_y_servicio.entry(clave).or_default().comisiones += total;
    }
    for m in por_dia_y_servicio.values_mut() {
        m.margen = m.neto - m.comisiones;
    }
    agrupar_por_servicio(
        conn,
        desde,
        hasta,
        periodo,
        servicio_ids,
        por_dia_y_servicio,
    )
}

/// Comisiones por día de la asignación y servicio; el dueño no cobra (RN-27).
fn comisiones_por_dia_y_servicio(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> AppResult<Vec<((NaiveDate, i64), i64)>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT fecha, servicio_id, SUM(c.total) FROM v_comision_detalle c {}
         WHERE {RANGO} GROUP BY fecha, servicio_id",
        super::sin_dueno("c.guia_id")
    ))?;
    let filas = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok(((r.get(0)?, r.get(1)?), r.get(2)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(filas)
}

/// Ventas por servicio entre `desde` y `hasta` (inclusive): personas que
/// bucearon y neto, con el descuento de cada venta repartido entre sus ítems
/// por mayor resto (RN-16), así que la suma de los servicios es el total de
/// ventas netas. `servicio_ids` vacío = todos los servicios.
pub fn dash_ventas_por_servicio(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
    servicio_ids: &[i64],
) -> AppResult<DashVentasPorServicio> {
    fecha::rango(desde, hasta)?;
    let por_dia_y_servicio = ventas_por_dia_y_servicio(conn, desde, hasta)?;
    agrupar_por_servicio(
        conn,
        desde,
        hasta,
        periodo,
        servicio_ids,
        por_dia_y_servicio,
    )
}

/// Personas que bucearon y neto por día y servicio, con el descuento de cada
/// venta repartido entre sus ítems.
fn ventas_por_dia_y_servicio(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> AppResult<BTreeMap<(NaiveDate, i64), VentasServicio>> {
    struct Item {
        venta_id: i64,
        fecha: NaiveDate,
        descuento: i64,
        servicio_id: i64,
        bucearon: i64,
        bruto: i64,
    }
    let mut stmt = conn.prepare(&format!(
        "SELECT venta_id, fecha, descuento, servicio_id, bucearon, bruto FROM v_venta_item
         WHERE {RANGO} ORDER BY venta_id, item_id"
    ))?;
    let items = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok(Item {
                venta_id: r.get(0)?,
                fecha: r.get(1)?,
                descuento: r.get(2)?,
                servicio_id: r.get(3)?,
                bucearon: r.get(4)?,
                bruto: r.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut por_dia_y_servicio: BTreeMap<(NaiveDate, i64), VentasServicio> = BTreeMap::new();
    for venta in items.chunk_by(|a, b| a.venta_id == b.venta_id) {
        let brutos: Vec<i64> = venta.iter().map(|i| i.bruto).collect();
        let partes = repartir_descuento(&brutos, venta[0].descuento);
        for (item, parte) in venta.iter().zip(partes) {
            *por_dia_y_servicio
                .entry((item.fecha, item.servicio_id))
                .or_default() += VentasServicio {
                personas: item.bucearon,
                neto: item.bruto - parte,
            };
        }
    }
    Ok(por_dia_y_servicio)
}

/// Arma el reporte por servicio a partir de las cifras por día y servicio:
/// filtra por `servicio_ids` (vacío = todos), ordena los servicios por nombre
/// y suma las cifras en los buckets del rango.
fn agrupar_por_servicio<C: Copy + Default + AddAssign>(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
    servicio_ids: &[i64],
    mut por_dia_y_servicio: BTreeMap<(NaiveDate, i64), C>,
) -> AppResult<DashPorServicio<C>> {
    if !servicio_ids.is_empty() {
        por_dia_y_servicio.retain(|(_, s), _| servicio_ids.contains(s));
    }

    let mut totales: BTreeMap<i64, C> = BTreeMap::new();
    for (&(_, s), &c) in &por_dia_y_servicio {
        *totales.entry(s).or_default() += c;
    }
    let mut stmt = conn.prepare("SELECT nombre FROM servicio WHERE id = ?1")?;
    let mut servicios = Vec::with_capacity(totales.len());
    for (servicio_id, cifras) in totales {
        let nombre: String = stmt.query_row([servicio_id], |r| r.get(0))?;
        servicios.push(PorServicio {
            servicio_id,
            nombre,
            cifras,
        });
    }
    servicios.sort_by(|a, b| {
        a.nombre
            .cmp(&b.nombre)
            .then(a.servicio_id.cmp(&b.servicio_id))
    });
    let posicion: BTreeMap<i64, usize> = servicios
        .iter()
        .enumerate()
        .map(|(i, s)| (s.servicio_id, i))
        .collect();

    let vacio = |periodo: String| PeriodoPorServicio {
        periodo,
        servicios: servicios
            .iter()
            .map(|s| PorServicio {
                servicio_id: s.servicio_id,
                nombre: s.nombre.clone(),
                cifras: C::default(),
            })
            .collect(),
        cifras: C::default(),
    };
    let mut buckets: BTreeMap<String, PeriodoPorServicio<C>> = claves_del_rango(
        desde,
        hasta,
        periodo,
        por_dia_y_servicio.keys().map(|&(d, _)| d),
    )
    .into_iter()
    .map(|c| (c.clone(), vacio(c)))
    .collect();
    let mut total = C::default();
    for ((dia, servicio_id), cifras) in por_dia_y_servicio {
        let clave = periodo.clave(dia);
        let bucket = buckets.entry(clave.clone()).or_insert_with(|| vacio(clave));
        bucket.servicios[posicion[&servicio_id]].cifras += cifras;
        bucket.cifras += cifras;
        total += cifras;
    }

    Ok(DashPorServicio {
        periodos: buckets.into_values().collect(),
        servicios,
        total,
    })
}

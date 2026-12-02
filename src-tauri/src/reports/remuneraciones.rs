//! Reportes de remuneraciones: cuánto ganó cada guía y cada trabajador por
//! día (RN-26–28, RN-31). Ver docs/02-diseno.md §3.4.
//!
//! El sistema calcula lo ganado; no registra si ya se pagó (RN-31). Las
//! inasistencias y los descuentos no intervienen: las comisiones salen de la
//! comisión guardada en cada asignación (ADR-0003).

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rusqlite::Connection;
use serde::Serialize;

use crate::domain::fecha;
use crate::error::AppResult;

/// Lo que ganó un guía por un servicio en un día.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ServicioGuia {
    pub servicio_id: i64,
    pub servicio_nombre: String,
    pub personas: i64,
    /// Comisión por persona guardada en la asignación.
    pub comision: i64,
    /// `personas × comision`.
    pub subtotal: i64,
}

/// Lo que ganó un guía en un día.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiaGuia {
    pub fecha: NaiveDate,
    pub servicios: Vec<ServicioGuia>,
    pub comisiones: i64,
    pub bonos: i64,
    pub total: i64,
}

/// Lo que ganó un guía en el rango.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemuneracionGuia {
    pub guia_id: i64,
    pub nombre: String,
    pub es_dueno: bool,
    pub dias: Vec<DiaGuia>,
    pub comisiones: i64,
    pub bonos: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemuneracionesGuias {
    /// Guías con asignaciones o bonos en el rango, por nombre.
    pub guias: Vec<RemuneracionGuia>,
    pub total: i64,
}

/// Pago de cada guía por día entre `desde` y `hasta` (inclusive; `None` no
/// limita). Pago del día = Σ (comisión guardada × personas) + bonos (RN-26).
/// El dueño aparece con 0 (RN-27).
pub fn remuneraciones_guias(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> AppResult<RemuneracionesGuias> {
    fecha::rango(desde, hasta)?;

    struct Acumulado {
        nombre: String,
        es_dueno: bool,
        dias: BTreeMap<NaiveDate, DiaGuia>,
    }
    let mut por_guia: BTreeMap<i64, Acumulado> = BTreeMap::new();
    fn dia<'a>(
        por_guia: &'a mut BTreeMap<i64, Acumulado>,
        guia_id: i64,
        nombre: String,
        es_dueno: bool,
        fecha: NaiveDate,
    ) -> &'a mut DiaGuia {
        por_guia
            .entry(guia_id)
            .or_insert_with(|| Acumulado {
                nombre,
                es_dueno,
                dias: BTreeMap::new(),
            })
            .dias
            .entry(fecha)
            .or_insert_with(|| DiaGuia {
                fecha,
                servicios: Vec::new(),
                comisiones: 0,
                bonos: 0,
                total: 0,
            })
    }

    let mut stmt = conn.prepare(
        "SELECT a.guia_id, p.nombre, p.es_dueno, a.fecha, a.servicio_id, s.nombre,
                a.cantidad, a.comision
         FROM asignacion a
         JOIN personal p ON p.id = a.guia_id
         JOIN servicio s ON s.id = a.servicio_id
         WHERE (?1 IS NULL OR a.fecha >= ?1) AND (?2 IS NULL OR a.fecha <= ?2)
         ORDER BY s.nombre COLLATE NOCASE",
    )?;
    let asignaciones = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, bool>(2)?,
                r.get::<_, NaiveDate>(3)?,
                ServicioGuia {
                    servicio_id: r.get(4)?,
                    servicio_nombre: r.get(5)?,
                    personas: r.get(6)?,
                    comision: r.get(7)?,
                    subtotal: 0,
                },
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (guia_id, nombre, es_dueno, fecha, mut servicio) in asignaciones {
        // RN-27: el dueño no cobra comisión, aunque la fila diga otra cosa.
        if es_dueno {
            servicio.comision = 0;
        }
        servicio.subtotal = servicio.personas * servicio.comision;
        let d = dia(&mut por_guia, guia_id, nombre, es_dueno, fecha);
        d.comisiones += servicio.subtotal;
        d.servicios.push(servicio);
    }

    let mut stmt = conn.prepare(
        "SELECT b.personal_id, p.nombre, p.es_dueno, b.fecha, SUM(b.monto)
         FROM bono b JOIN personal p ON p.id = b.personal_id
         WHERE p.rol = 'guia' AND p.es_dueno = 0 -- RN-27: el dueño no recibe bonos
           AND (?1 IS NULL OR b.fecha >= ?1) AND (?2 IS NULL OR b.fecha <= ?2)
         GROUP BY b.personal_id, b.fecha",
    )?;
    let bonos = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i64>(4)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (guia_id, nombre, es_dueno, fecha, monto) in bonos {
        dia(&mut por_guia, guia_id, nombre, es_dueno, fecha).bonos += monto;
    }

    let mut guias: Vec<RemuneracionGuia> = por_guia
        .into_iter()
        .map(|(guia_id, acc)| {
            let dias: Vec<DiaGuia> = acc
                .dias
                .into_values()
                .map(|mut d| {
                    d.total = d.comisiones + d.bonos;
                    d
                })
                .collect();
            let comisiones = dias.iter().map(|d| d.comisiones).sum();
            let bonos = dias.iter().map(|d| d.bonos).sum();
            RemuneracionGuia {
                guia_id,
                nombre: acc.nombre,
                es_dueno: acc.es_dueno,
                dias,
                comisiones,
                bonos,
                total: comisiones + bonos,
            }
        })
        .collect();
    guias.sort_by_key(|g| g.nombre.to_lowercase());
    let total = guias.iter().map(|g| g.total).sum();
    Ok(RemuneracionesGuias { guias, total })
}

/// Lo que ganó un trabajador en un día.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiaTrabajador {
    pub fecha: NaiveDate,
    /// Monto del día trabajado (0 si solo recibió un bono ese día).
    pub sueldo: i64,
    pub bonos: i64,
    pub total: i64,
}

/// Lo que ganó un trabajador en el rango.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemuneracionTrabajador {
    pub personal_id: i64,
    pub nombre: String,
    pub dias: Vec<DiaTrabajador>,
    pub sueldos: i64,
    pub bonos: i64,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RemuneracionesTrabajadores {
    /// Trabajadores con días trabajados o bonos en el rango, por nombre.
    pub trabajadores: Vec<RemuneracionTrabajador>,
    pub total: i64,
}

/// Pago de cada trabajador por día entre `desde` y `hasta` (inclusive; `None`
/// no limita). Pago del día = monto del día trabajado + bonos (RN-28).
pub fn remuneraciones_trabajadores(
    conn: &Connection,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> AppResult<RemuneracionesTrabajadores> {
    fecha::rango(desde, hasta)?;

    // (trabajador, fecha) → (sueldo, bonos); los nombres aparte.
    let mut nombres: BTreeMap<i64, String> = BTreeMap::new();
    let mut dias: BTreeMap<(i64, NaiveDate), (i64, i64)> = BTreeMap::new();

    let mut stmt = conn.prepare(
        "SELECT d.personal_id, p.nombre, d.fecha, d.monto
         FROM dia_trabajado d JOIN personal p ON p.id = d.personal_id
         WHERE (?1 IS NULL OR d.fecha >= ?1) AND (?2 IS NULL OR d.fecha <= ?2)",
    )?;
    let filas = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, i64>(3)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (id, nombre, fecha, monto) in filas {
        nombres.insert(id, nombre);
        dias.entry((id, fecha)).or_default().0 += monto;
    }

    let mut stmt = conn.prepare(
        "SELECT b.personal_id, p.nombre, b.fecha, SUM(b.monto)
         FROM bono b JOIN personal p ON p.id = b.personal_id
         WHERE p.rol = 'trabajador'
           AND (?1 IS NULL OR b.fecha >= ?1) AND (?2 IS NULL OR b.fecha <= ?2)
         GROUP BY b.personal_id, b.fecha",
    )?;
    let filas = stmt
        .query_map(rusqlite::params![desde, hasta], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, i64>(3)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (id, nombre, fecha, monto) in filas {
        nombres.insert(id, nombre);
        dias.entry((id, fecha)).or_default().1 += monto;
    }

    let mut trabajadores: Vec<RemuneracionTrabajador> = nombres
        .into_iter()
        .map(|(personal_id, nombre)| {
            let dias: Vec<DiaTrabajador> = dias
                .range((personal_id, NaiveDate::MIN)..=(personal_id, NaiveDate::MAX))
                .map(|(&(_, fecha), &(sueldo, bonos))| DiaTrabajador {
                    fecha,
                    sueldo,
                    bonos,
                    total: sueldo + bonos,
                })
                .collect();
            let sueldos = dias.iter().map(|d| d.sueldo).sum();
            let bonos = dias.iter().map(|d| d.bonos).sum();
            RemuneracionTrabajador {
                personal_id,
                nombre,
                dias,
                sueldos,
                bonos,
                total: sueldos + bonos,
            }
        })
        .collect();
    trabajadores.sort_by_key(|t| t.nombre.to_lowercase());
    let total = trabajadores.iter().map(|t| t.total).sum();
    Ok(RemuneracionesTrabajadores { trabajadores, total })
}

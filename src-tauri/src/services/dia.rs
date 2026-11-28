//! Día: lo registrado en una fecha, asignaciones guía × servicio y cuadre por
//! servicio (RF-15–17, RN-17–20, RN-23, ADR-0001, ADR-0003). Ver
//! docs/02-diseno.md §3.4 y §5.
//!
//! No hay salidas ni tope por guía: una asignación es (fecha, guía, servicio,
//! cantidad, comisión). Las del día se guardan como reemplazo del conjunto.

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::domain::fecha;
use crate::error::{AppError, AppResult};
use crate::services::personal::{self, Bono, DiaTrabajado, TrabajadorDelDia};
use crate::services::servicios;
use crate::services::ventas::{self, FiltrosVentas, Venta};

/// Una fila del editor guía × servicio.
#[derive(Debug, Clone, Deserialize)]
pub struct AsignacionInput {
    pub guia_id: i64,
    pub servicio_id: i64,
    pub cantidad: i64,
}

/// Una asignación guardada, con la comisión copiada al registrarla.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Asignacion {
    pub guia_id: i64,
    pub guia_nombre: String,
    pub servicio_id: i64,
    pub servicio_nombre: String,
    pub cantidad: i64,
    pub comision: i64,
}

/// Cuadre de un servicio en un día (RN-20): personas que bucearon según las
/// ventas contra personas asignadas a guías.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CuadreServicio {
    pub servicio_id: i64,
    pub servicio_nombre: String,
    pub bucearon: i64,
    pub asignadas: i64,
    /// `asignadas − bucearon`: 0 cuadra, > 0 sobran asignadas, < 0 faltan.
    pub diferencia: i64,
}

/// Un día con algún servicio descuadrado y esos servicios.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DiaDescuadrado {
    pub fecha: NaiveDate,
    pub servicios: Vec<CuadreServicio>,
}

/// Todo lo del día para la pantalla Día.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Dia {
    pub fecha: NaiveDate,
    pub ventas: Vec<Venta>,
    pub asignaciones: Vec<Asignacion>,
    /// Un renglón por servicio con ventas o asignaciones en el día.
    pub cuadre: Vec<CuadreServicio>,
    pub dias_trabajados: Vec<DiaTrabajado>,
    /// Trabajadores activos para marcar, con el sueldo vigente a la fecha.
    pub trabajadores: Vec<TrabajadorDelDia>,
    pub bonos: Vec<Bono>,
}

/// Ventas, asignaciones y cuadre de `fecha`.
pub fn dia_obtener(conn: &Connection, fecha: NaiveDate) -> AppResult<Dia> {
    let ventas = ventas::ventas_listar(
        conn,
        &FiltrosVentas {
            desde: Some(fecha),
            hasta: Some(fecha),
            ..Default::default()
        },
    )?;
    Ok(Dia {
        fecha,
        ventas,
        asignaciones: leer_asignaciones(conn, fecha)?,
        cuadre: cuadre(conn, fecha)?,
        dias_trabajados: personal::dias_trabajados_listar(conn, Some(fecha), Some(fecha), None)?,
        trabajadores: personal::trabajadores_del_dia(conn, fecha)?,
        bonos: personal::bonos_listar(conn, Some(fecha), Some(fecha), None)?,
    })
}

/// Reemplaza todas las asignaciones de `fecha` por `asignaciones`, en una
/// transacción. Devuelve el cuadre del día ya guardado.
pub fn asignaciones_guardar(
    conn: &mut Connection,
    fecha: NaiveDate,
    asignaciones: &[AsignacionInput],
    hoy: NaiveDate,
) -> AppResult<Vec<CuadreServicio>> {
    fecha::no_futura("fecha", fecha, hoy)?;
    let tx = conn.transaction()?;
    let guardadas = leer_asignaciones(&tx, fecha)?;
    let mut filas: Vec<(&AsignacionInput, i64)> = Vec::with_capacity(asignaciones.len());
    for entrada in asignaciones {
        let guia = guia(&tx, entrada.guia_id)?;
        let (servicio_nombre, servicio_activo) = servicio(&tx, entrada.servicio_id)?;
        // RN-44: un inactivo se conserva si ya estaba en el día guardado.
        if !guia.activo && !guardadas.iter().any(|g| g.guia_id == entrada.guia_id) {
            return Err(AppError::validacion(
                "guia_id",
                format!(
                    "«{}» está desactivado y no se le pueden dar asignaciones nuevas.",
                    guia.nombre
                ),
            ));
        }
        if !servicio_activo
            && !guardadas
                .iter()
                .any(|g| g.servicio_id == entrada.servicio_id)
        {
            return Err(AppError::validacion(
                "servicio_id",
                format!("«{servicio_nombre}» está desactivado y no se puede asignar."),
            ));
        }
        if filas
            .iter()
            .any(|(f, _)| f.guia_id == entrada.guia_id && f.servicio_id == entrada.servicio_id)
        {
            return Err(AppError::validacion(
                "asignaciones",
                format!(
                    "«{}» tiene dos filas de «{servicio_nombre}»; junta sus personas en una sola.",
                    guia.nombre
                ),
            ));
        }
        if entrada.cantidad < 1 {
            return Err(AppError::validacion(
                "cantidad",
                format!(
                    "La asignación de «{}» en «{servicio_nombre}» debe tener al menos una persona.",
                    guia.nombre
                ),
            ));
        }
        let previa = guardadas
            .iter()
            .find(|g| g.guia_id == entrada.guia_id && g.servicio_id == entrada.servicio_id);
        let comision = match previa {
            Some(p) => p.comision,
            None if guia.es_dueno => 0,
            None => servicios::comision_vigente(&tx, entrada.servicio_id, fecha)?,
        };
        filas.push((entrada, comision));
    }
    tx.execute("DELETE FROM asignacion WHERE fecha = ?1", [fecha])?;
    for (entrada, comision) in filas {
        tx.execute(
            "INSERT INTO asignacion (fecha, guia_id, servicio_id, cantidad, comision)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                fecha,
                entrada.guia_id,
                entrada.servicio_id,
                entrada.cantidad,
                comision
            ],
        )?;
    }
    let cuadre = cuadre(&tx, fecha)?;
    tx.commit()?;
    Ok(cuadre)
}

struct Guia {
    nombre: String,
    es_dueno: bool,
    activo: bool,
}

/// RN-17: la persona existe y es guía.
fn guia(conn: &Connection, id: i64) -> AppResult<Guia> {
    let (nombre, rol, es_dueno, activo): (String, String, bool, bool) = conn
        .query_row(
            "SELECT nombre, rol, es_dueno, activo FROM personal WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .ok_or_else(|| AppError::no_encontrado("La persona ya no existe."))?;
    if rol != "guia" {
        return Err(AppError::validacion(
            "guia_id",
            format!("«{nombre}» no es guía; solo los guías reciben asignaciones."),
        ));
    }
    Ok(Guia {
        nombre,
        es_dueno,
        activo,
    })
}

/// Nombre y estado de un servicio.
fn servicio(conn: &Connection, id: i64) -> AppResult<(String, bool)> {
    conn.query_row(
        "SELECT nombre, activo FROM servicio WHERE id = ?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()?
    .ok_or_else(|| AppError::no_encontrado("El servicio ya no existe."))
}

fn leer_asignaciones(conn: &Connection, fecha: NaiveDate) -> AppResult<Vec<Asignacion>> {
    let mut stmt = conn.prepare(
        "SELECT a.guia_id, p.nombre, a.servicio_id, s.nombre, a.cantidad, a.comision
         FROM asignacion a
         JOIN personal p ON p.id = a.guia_id
         JOIN servicio s ON s.id = a.servicio_id
         WHERE a.fecha = ?1
         ORDER BY p.nombre COLLATE NOCASE, s.nombre COLLATE NOCASE",
    )?;
    let filas = stmt
        .query_map([fecha], |r| {
            Ok(Asignacion {
                guia_id: r.get(0)?,
                guia_nombre: r.get(1)?,
                servicio_id: r.get(2)?,
                servicio_nombre: r.get(3)?,
                cantidad: r.get(4)?,
                comision: r.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(filas)
}

/// RN-20: días entre `desde` y `hasta` (inclusive) con algún servicio
/// descuadrado, del más antiguo al más reciente, con solo esos servicios.
pub fn dias_descuadrados(
    conn: &Connection,
    desde: NaiveDate,
    hasta: NaiveDate,
) -> AppResult<Vec<DiaDescuadrado>> {
    let mut dias: Vec<DiaDescuadrado> = Vec::new();
    for (fecha, fila) in cuadre_por_dia(conn, desde, hasta, true)? {
        match dias.last_mut() {
            Some(d) if d.fecha == fecha => d.servicios.push(fila),
            _ => dias.push(DiaDescuadrado {
                fecha,
                servicios: vec![fila],
            }),
        }
    }
    Ok(dias)
}

/// Cuadre por servicio de `fecha`: todo servicio con ventas o asignaciones.
fn cuadre(conn: &Connection, fecha: NaiveDate) -> AppResult<Vec<CuadreServicio>> {
    Ok(cuadre_por_dia(conn, fecha, fecha, false)?
        .into_iter()
        .map(|(_, fila)| fila)
        .collect())
}

/// Σ bucearon (ventas) y Σ asignadas por día y servicio en el rango, por
/// fecha y nombre de servicio. `solo_descuadres` deja fuera los que cuadran.
fn cuadre_por_dia(
    conn: &Connection,
    desde: NaiveDate,
    hasta: NaiveDate,
    solo_descuadres: bool,
) -> AppResult<Vec<(NaiveDate, CuadreServicio)>> {
    let mut stmt = conn.prepare(
        "SELECT c.fecha, c.servicio_id, s.nombre, SUM(c.bucearon), SUM(c.asignadas) FROM (
           SELECT fecha, servicio_id, bucearon, 0 AS asignadas FROM v_venta_item
           WHERE fecha BETWEEN ?1 AND ?2
           UNION ALL
           SELECT fecha, servicio_id, 0, cantidad FROM asignacion
           WHERE fecha BETWEEN ?1 AND ?2
         ) c JOIN servicio s ON s.id = c.servicio_id
         GROUP BY c.fecha, c.servicio_id
         HAVING NOT ?3 OR SUM(c.bucearon) <> SUM(c.asignadas)
         ORDER BY c.fecha, s.nombre COLLATE NOCASE",
    )?;
    let filas = stmt
        .query_map(params![desde, hasta, solo_descuadres], |r| {
            let bucearon: i64 = r.get(3)?;
            let asignadas: i64 = r.get(4)?;
            Ok((
                r.get(0)?,
                CuadreServicio {
                    servicio_id: r.get(1)?,
                    servicio_nombre: r.get(2)?,
                    bucearon,
                    asignadas,
                    diferencia: asignadas - bucearon,
                },
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(filas)
}

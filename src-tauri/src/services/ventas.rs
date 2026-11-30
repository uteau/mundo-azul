//! Ventas: registrar, editar, calcular, listar y eliminar (RF-10, RF-11,
//! RF-14, RN-01–03, RN-44, D-13). Ver docs/02-diseno.md §3.3–3.4.

use std::collections::HashMap;

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::domain::fecha;
use crate::domain::venta::{self, ItemCalculo, Montos};
use crate::error::{AppError, AppResult};
use crate::services::categorias::{self, Catalogo, Categoria};
use crate::services::servicios;

pub type MotivoDescuento = Categoria;

const MOTIVOS: Catalogo = Catalogo {
    tabla: "motivo_descuento",
    col_activa: "activo",
    tiene_fija: false,
    tabla_registros: "venta",
    col_registro: "motivo_descuento_id",
    mensaje_el_elemento: "El motivo",
    mensaje_registros: "ventas",
    mensaje_falta: "Elija un motivo para el descuento.",
};

/// Todos los motivos de descuento, por nombre.
pub fn motivos_listar(conn: &Connection) -> AppResult<Vec<MotivoDescuento>> {
    categorias::listar(conn, &MOTIVOS)
}

/// Crea (`id = None`) o renombra un motivo de descuento.
pub fn motivo_guardar(
    conn: &Connection,
    id: Option<i64>,
    nombre: &str,
) -> AppResult<MotivoDescuento> {
    categorias::guardar(conn, &MOTIVOS, id, nombre)
}

/// Activa o desactiva un motivo (RN-37, RN-44).
pub fn motivo_set_activo(conn: &Connection, id: i64, activo: bool) -> AppResult<MotivoDescuento> {
    categorias::set_activa(conn, &MOTIVOS, id, activo)
}

/// Elimina un motivo sin ventas; uno con ventas se rechaza (RN-42).
pub fn motivo_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    categorias::eliminar(conn, &MOTIVOS, id)
}

/// Una venta tal como la envía el formulario. `id: None` registra una nueva.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct VentaInput {
    pub id: Option<i64>,
    pub fecha: NaiveDate,
    pub nota: Option<String>,
    pub items: Vec<ItemInput>,
    /// Descuento en pesos sobre lo que pagan quienes bucearon (RN-12, RN-13).
    #[serde(default)]
    pub descuento: i64,
    /// Obligatorio si y solo si `descuento > 0` (RN-14).
    #[serde(default)]
    pub motivo_descuento_id: Option<i64>,
}

/// Un ítem del formulario. El precio unitario no viene: lo fija el servicio.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ItemInput {
    pub servicio_id: i64,
    pub cantidad: i64,
    /// Personas del ítem que no se presentaron (RN-06).
    #[serde(default)]
    pub inasistencias: i64,
    /// Abono retenido de las inasistencias (RN-07). `None` toma el propuesto
    /// (`venta::abono_propuesto`); `Some` es el que fijó el administrador.
    #[serde(default)]
    pub abono_retenido: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Venta {
    pub id: i64,
    pub fecha: NaiveDate,
    pub nota: Option<String>,
    pub descuento: i64,
    pub motivo_descuento_id: Option<i64>,
    pub motivo_descuento_nombre: Option<String>,
    pub items: Vec<VentaItem>,
    pub montos: Montos,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VentaItem {
    pub servicio_id: i64,
    pub servicio_nombre: String,
    pub cantidad: i64,
    pub precio_unitario: i64,
    pub inasistencias: i64,
    pub abono_retenido: i64,
    pub bucearon: i64,
    pub bruto: i64,
}

/// Una venta validada, con sus precios resueltos y sus montos: lo que se
/// guardaría. El formulario la usa como resumen en vivo (`venta_calcular`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VentaCalculada {
    pub items: Vec<VentaItem>,
    /// Motivo validado: `None` sin descuento.
    pub motivo_descuento_id: Option<i64>,
    pub montos: Montos,
    /// Al editar: la fecha cambió, así que todos los ítems toman el precio
    /// vigente a la nueva fecha (RN-03). El formulario lo avisa.
    pub precios_por_cambio_de_fecha: bool,
}

/// Valida la venta y resuelve sus precios sin guardar nada (previsualización).
pub fn venta_calcular(
    conn: &Connection,
    input: &VentaInput,
    hoy: NaiveDate,
) -> AppResult<VentaCalculada> {
    preparar(conn, input, hoy)
}

/// Registra (`id: None`) o edita una venta con sus ítems en una sola
/// transacción, revalidando todas las reglas. Devuelve su id.
pub fn venta_guardar(conn: &mut Connection, input: VentaInput, hoy: NaiveDate) -> AppResult<i64> {
    let tx = conn.transaction()?;
    let calculada = preparar(&tx, &input, hoy)?;
    let nota = input
        .nota
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty());
    let id = match input.id {
        None => {
            tx.execute(
                "INSERT INTO venta (fecha, nota, descuento, motivo_descuento_id)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    input.fecha,
                    nota,
                    calculada.montos.descuento,
                    calculada.motivo_descuento_id
                ],
            )?;
            tx.last_insert_rowid()
        }
        Some(id) => {
            tx.execute(
                "UPDATE venta SET fecha = ?1, nota = ?2, descuento = ?3,
                        motivo_descuento_id = ?4, actualizada_en = datetime('now')
                 WHERE id = ?5",
                params![
                    input.fecha,
                    nota,
                    calculada.montos.descuento,
                    calculada.motivo_descuento_id,
                    id
                ],
            )?;
            tx.execute("DELETE FROM venta_item WHERE venta_id = ?1", [id])?;
            id
        }
    };
    for item in &calculada.items {
        tx.execute(
            "INSERT INTO venta_item
               (venta_id, servicio_id, cantidad, precio_unitario, inasistencias, abono_retenido)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                item.servicio_id,
                item.cantidad,
                item.precio_unitario,
                item.inasistencias,
                item.abono_retenido
            ],
        )?;
    }
    tx.commit()?;
    Ok(id)
}

/// Todas las reglas de una venta (RN-01–03, RN-06–07, RN-11, RN-44) y sus montos.
///
/// Precio de cada ítem (RN-03): al editar sin cambiar la fecha, un ítem cuyo
/// servicio ya estaba en la venta conserva el precio guardado; un servicio
/// nuevo en la venta, o cualquier ítem si cambió la fecha, toma el vigente.
fn preparar(conn: &Connection, input: &VentaInput, hoy: NaiveDate) -> AppResult<VentaCalculada> {
    fecha::no_futura("fecha", input.fecha, hoy)?;
    if input.items.is_empty() {
        return Err(AppError::validacion(
            "items",
            "Agrega al menos un servicio a la venta.",
        ));
    }
    let anterior = input.id.map(|id| venta_obtener(conn, id)).transpose()?;
    let misma_fecha = anterior.as_ref().is_some_and(|a| a.fecha == input.fecha);
    let guardado = |servicio_id: i64| {
        anterior
            .as_ref()
            .and_then(|a| a.items.iter().find(|i| i.servicio_id == servicio_id))
    };

    let mut items: Vec<VentaItem> = Vec::with_capacity(input.items.len());
    for entrada in &input.items {
        let (nombre, activo) = servicio(conn, entrada.servicio_id)?;
        if items.iter().any(|i| i.servicio_id == entrada.servicio_id) {
            return Err(AppError::validacion(
                "items",
                format!("«{nombre}» está dos veces; junta sus personas en un solo ítem."),
            ));
        }
        if entrada.cantidad < 1 {
            return Err(AppError::validacion(
                "cantidad",
                format!("«{nombre}» debe tener al menos una persona."),
            ));
        }
        let previo = guardado(entrada.servicio_id);
        if !activo && previo.is_none() {
            return Err(AppError::validacion(
                "servicio_id",
                format!("«{nombre}» está desactivado y no se puede agregar a una venta."),
            ));
        }
        let precio_unitario = match previo {
            Some(p) if misma_fecha => p.precio_unitario,
            _ => servicios::precio_vigente(conn, entrada.servicio_id, input.fecha)?,
        };
        if entrada.inasistencias < 0 || entrada.inasistencias > entrada.cantidad {
            return Err(AppError::validacion(
                "inasistencias",
                format!(
                    "Las inasistencias de «{nombre}» deben estar entre 0 y {} personas.",
                    entrada.cantidad
                ),
            ));
        }
        let abono_retenido = match entrada.abono_retenido {
            None => venta::abono_propuesto(entrada.inasistencias, precio_unitario),
            Some(a) if a < 0 => {
                return Err(AppError::validacion(
                    "abono_retenido",
                    format!("El abono retenido de «{nombre}» no puede ser negativo."),
                ))
            }
            Some(a) if a > 0 && entrada.inasistencias == 0 => {
                return Err(AppError::validacion(
                    "abono_retenido",
                    format!("«{nombre}» no tiene inasistencias: no puede tener abono retenido."),
                ))
            }
            Some(a) => a,
        };
        let calculo = ItemCalculo {
            cantidad: entrada.cantidad,
            precio_unitario,
            inasistencias: entrada.inasistencias,
            abono_retenido,
        };
        items.push(VentaItem::desde(entrada.servicio_id, nombre, calculo));
    }

    let calculos: Vec<ItemCalculo> = items.iter().map(VentaItem::calculo).collect();
    let montos = venta::calcular(&calculos, input.descuento);
    if input.descuento < 0 || input.descuento > montos.bruto {
        return Err(AppError::validacion(
            "descuento",
            format!(
                "El descuento debe estar entre $ 0 y el monto bruto de quienes bucearon ($ {}).",
                formato_pesos(montos.bruto)
            ),
        ));
    }
    let motivo_descuento_id = if input.descuento == 0 {
        if input.motivo_descuento_id.is_some() {
            return Err(AppError::validacion(
                "motivo_descuento_id",
                "Una venta sin descuento no lleva motivo.",
            ));
        }
        None
    } else {
        Some(categorias::validar_para_registro(
            conn,
            &MOTIVOS,
            "motivo_descuento_id",
            input.motivo_descuento_id,
            anterior.as_ref().and_then(|a| a.motivo_descuento_id),
        )?)
    };
    Ok(VentaCalculada {
        montos,
        items,
        motivo_descuento_id,
        precios_por_cambio_de_fecha: anterior.is_some() && !misma_fecha,
    })
}

/// Monto no negativo con separador de miles: `1234567` → `1.234.567`.
fn formato_pesos(monto: i64) -> String {
    let digitos = monto.to_string();
    let mut s = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            s.push('.');
        }
        s.push(c);
    }
    s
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

/// Una venta con sus ítems y montos derivados.
pub fn venta_obtener(conn: &Connection, id: i64) -> AppResult<Venta> {
    leer_ventas(conn, "v.id = ?1", &[&id])?
        .pop()
        .ok_or_else(venta_no_existe)
}

/// Filtros del listado de ventas (RF-14). `None` no filtra.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FiltrosVentas {
    pub desde: Option<NaiveDate>,
    pub hasta: Option<NaiveDate>,
    /// Solo las ventas que tienen un ítem de este servicio.
    pub servicio_id: Option<i64>,
    /// `true`: solo las que tienen algún ítem con inasistencias; `false`:
    /// solo las que no tienen ninguna.
    pub con_inasistencias: Option<bool>,
    /// `true`: solo las ventas con descuento; `false`: solo las sin descuento.
    pub con_descuento: Option<bool>,
}

/// Ventas que cumplen los filtros, de la más reciente a la más antigua, con
/// sus ítems y montos derivados.
pub fn ventas_listar(conn: &Connection, filtros: &FiltrosVentas) -> AppResult<Vec<Venta>> {
    leer_ventas(
        conn,
        "(?1 IS NULL OR v.fecha >= ?1)
         AND (?2 IS NULL OR v.fecha <= ?2)
         AND (?3 IS NULL OR EXISTS (
               SELECT 1 FROM venta_item f WHERE f.venta_id = v.id AND f.servicio_id = ?3))
         AND (?4 IS NULL OR ?4 = EXISTS (
               SELECT 1 FROM venta_item f WHERE f.venta_id = v.id AND f.inasistencias > 0))
         AND (?5 IS NULL OR ?5 = (v.descuento > 0))",
        &[
            &filtros.desde,
            &filtros.hasta,
            &filtros.servicio_id,
            &filtros.con_inasistencias,
            &filtros.con_descuento,
        ],
    )
}

/// Lee las ventas que cumplen `condicion` (sobre `venta v`) con todos sus
/// ítems, en dos consultas. Orden: fecha descendente, luego id descendente.
fn leer_ventas(
    conn: &Connection,
    condicion: &str,
    parametros: &[&dyn rusqlite::ToSql],
) -> AppResult<Vec<Venta>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT v.id, v.fecha, v.nota, v.descuento, v.motivo_descuento_id, m.nombre
         FROM venta v
         LEFT JOIN motivo_descuento m ON m.id = v.motivo_descuento_id
         WHERE {condicion}
         ORDER BY v.fecha DESC, v.id DESC"
    ))?;
    let mut ventas = stmt
        .query_map(parametros, |r| {
            Ok(Venta {
                id: r.get(0)?,
                fecha: r.get(1)?,
                nota: r.get(2)?,
                descuento: r.get(3)?,
                motivo_descuento_id: r.get(4)?,
                motivo_descuento_nombre: r.get(5)?,
                items: Vec::new(),
                montos: Montos::default(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut stmt = conn.prepare(&format!(
        "SELECT vi.venta_id, vi.servicio_id, s.nombre, vi.cantidad, vi.precio_unitario,
                vi.inasistencias, vi.abono_retenido
         FROM venta v
         JOIN venta_item vi ON vi.venta_id = v.id
         JOIN servicio s ON s.id = vi.servicio_id
         WHERE {condicion}
         ORDER BY vi.id"
    ))?;
    let mut por_venta: HashMap<i64, Vec<VentaItem>> = HashMap::new();
    let filas = stmt.query_map(parametros, |r| {
        let calculo = ItemCalculo {
            cantidad: r.get(3)?,
            precio_unitario: r.get(4)?,
            inasistencias: r.get(5)?,
            abono_retenido: r.get(6)?,
        };
        Ok((
            r.get::<_, i64>(0)?,
            VentaItem::desde(r.get(1)?, r.get(2)?, calculo),
        ))
    })?;
    for fila in filas {
        let (venta_id, item) = fila?;
        por_venta.entry(venta_id).or_default().push(item);
    }

    for v in &mut ventas {
        v.items = por_venta.remove(&v.id).unwrap_or_default();
        let calculos: Vec<ItemCalculo> = v.items.iter().map(VentaItem::calculo).collect();
        v.montos = venta::calcular(&calculos, v.descuento);
    }
    Ok(ventas)
}

impl VentaItem {
    fn desde(servicio_id: i64, servicio_nombre: String, calculo: ItemCalculo) -> Self {
        VentaItem {
            servicio_id,
            servicio_nombre,
            cantidad: calculo.cantidad,
            precio_unitario: calculo.precio_unitario,
            inasistencias: calculo.inasistencias,
            abono_retenido: calculo.abono_retenido,
            bucearon: calculo.bucearon(),
            bruto: calculo.bruto(),
        }
    }

    fn calculo(&self) -> ItemCalculo {
        ItemCalculo {
            cantidad: self.cantidad,
            precio_unitario: self.precio_unitario,
            inasistencias: self.inasistencias,
            abono_retenido: self.abono_retenido,
        }
    }
}

/// Elimina una venta con sus ítems. La confirmación la pide la pantalla.
pub fn venta_eliminar(conn: &Connection, id: i64) -> AppResult<()> {
    if conn.execute("DELETE FROM venta WHERE id = ?1", [id])? == 0 {
        return Err(venta_no_existe());
    }
    Ok(())
}

fn venta_no_existe() -> AppError {
    AppError::no_encontrado("La venta ya no existe.")
}

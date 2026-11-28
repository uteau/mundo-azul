//! Datos iniciales del administrador (D-14, requerimientos D-20): servicios
//! con precios y comisiones, personal con sueldos, categorías y motivos.
//!
//! Se cargan una sola vez, al crear la base (`db::abrir_con_datos_iniciales`;
//! ver [`pendientes`]),
//! con las mismas funciones de servicio que usan las pantallas y en una sola
//! transacción: si algo no cumple una regla, no queda nada cargado. El formato
//! está documentado en `src-tauri/datos/README.md`.

use rusqlite::Connection;
use serde::Deserialize;

use crate::domain::vigencia::VigenciaInput;
use crate::error::{AppError, AppResult};
use crate::services::personal::{self, PersonaInput, Rol};
use crate::services::servicios::{self, ServicioInput};
use crate::services::{costos, otros_ingresos, ventas};

/// Los datos embebidos en esta compilación. `build.rs` elige el archivo real
/// (`datos/datos-iniciales.json`) si existe; si no, en desarrollo, el ejemplo
/// ficticio (`datos/datos-iniciales.ejemplo.json`).
pub const EMBEBIDOS: &str = include_str!(env!("MUNDOAZUL_DATOS_INICIALES"));

/// Marca en `configuracion`, escrita en la misma transacción que la carga.
const CLAVE_CARGADOS: &str = "datos_iniciales.cargados";

/// Si a la base le faltan los datos iniciales: no tiene la marca de carga ni
/// ningún registro. Así una carga cortada (p. ej. el proceso muere tras las
/// migraciones) se completa en la apertura siguiente, y una base con datos,
/// marcada o no, nunca los vuelve a recibir.
pub fn pendientes(conn: &Connection) -> AppResult<bool> {
    let pendientes = conn.query_row(
        "SELECT NOT EXISTS (SELECT 1 FROM configuracion WHERE clave = ?1)
            AND NOT EXISTS (SELECT 1 FROM servicio)
            AND NOT EXISTS (SELECT 1 FROM personal)
            AND NOT EXISTS (SELECT 1 FROM motivo_descuento)
            AND NOT EXISTS (SELECT 1 FROM categoria_costo WHERE NOT fija)
            AND NOT EXISTS (SELECT 1 FROM costo)
            AND NOT EXISTS (SELECT 1 FROM categoria_otro_ingreso)",
        [CLAVE_CARGADOS],
        |r| r.get(0),
    )?;
    Ok(pendientes)
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DatosIniciales {
    #[serde(default)]
    servicios: Vec<ServicioInicial>,
    #[serde(default)]
    personal: Vec<PersonaInicial>,
    #[serde(default)]
    categorias_costo: Vec<String>,
    #[serde(default)]
    categorias_otro_ingreso: Vec<String>,
    #[serde(default)]
    motivos_descuento: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ServicioInicial {
    nombre: String,
    #[serde(default)]
    precios: Vec<VigenciaInicial>,
    #[serde(default)]
    comisiones: Vec<VigenciaInicial>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonaInicial {
    nombre: String,
    rol: Rol,
    #[serde(default)]
    es_dueno: bool,
    #[serde(default)]
    sueldos: Vec<VigenciaInicial>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VigenciaInicial {
    vigente_desde: chrono::NaiveDate,
    valor: i64,
}

impl VigenciaInicial {
    fn input(&self) -> VigenciaInput {
        VigenciaInput {
            id: None,
            vigente_desde: self.vigente_desde,
            valor: self.valor,
        }
    }
}

/// Carga los datos iniciales `json` en `conn`, en una transacción. Un archivo
/// mal escrito o un dato que no cumple las reglas de negocio se rechaza con
/// un error de validación (campo `datos_iniciales`) que dice qué corregir, y
/// no deja nada cargado.
pub fn cargar(conn: &mut Connection, json: &str) -> AppResult<()> {
    let datos: DatosIniciales = serde_json::from_str(json).map_err(|e| {
        invalido(format!(
            "El archivo de datos iniciales está mal escrito: {e}."
        ))
    })?;
    let tx = conn.transaction()?;

    for s in &datos.servicios {
        let en = |e: AppError| en_contexto(&format!("el servicio «{}»", s.nombre), e);
        if s.precios.is_empty() {
            return Err(invalido(format!(
                "En los datos iniciales, el servicio «{}» no tiene precio: agrégale al menos uno.",
                s.nombre
            )));
        }
        let id = servicios::servicio_guardar(
            &tx,
            ServicioInput {
                id: None,
                nombre: s.nombre.clone(),
            },
        )
        .map_err(en)?;
        for p in &s.precios {
            servicios::precio_guardar(&tx, id, p.input()).map_err(en)?;
        }
        for c in &s.comisiones {
            servicios::comision_guardar(&tx, id, c.input()).map_err(en)?;
        }
    }

    for p in &datos.personal {
        let en = |e: AppError| en_contexto(&format!("la persona «{}»", p.nombre), e);
        let id = personal::personal_guardar(
            &tx,
            PersonaInput {
                id: None,
                nombre: p.nombre.clone(),
                rol: p.rol,
                es_dueno: p.es_dueno,
            },
        )
        .map_err(en)?;
        for s in &p.sueldos {
            personal::sueldo_guardar(&tx, id, s.input()).map_err(en)?;
        }
    }

    for nombre in &datos.categorias_costo {
        costos::categoria_guardar(&tx, None, nombre)
            .map_err(|e| en_contexto(&format!("la categoría de costo «{nombre}»"), e))?;
    }
    for nombre in &datos.categorias_otro_ingreso {
        otros_ingresos::categoria_guardar(&tx, None, nombre)
            .map_err(|e| en_contexto(&format!("la categoría de otro ingreso «{nombre}»"), e))?;
    }
    for nombre in &datos.motivos_descuento {
        ventas::motivo_guardar(&tx, None, nombre)
            .map_err(|e| en_contexto(&format!("el motivo de descuento «{nombre}»"), e))?;
    }

    tx.execute(
        "INSERT INTO configuracion (clave, valor) VALUES (?1, '1')
         ON CONFLICT (clave) DO NOTHING",
        [CLAVE_CARGADOS],
    )?;
    tx.commit()?;
    Ok(())
}

fn invalido(mensaje: String) -> AppError {
    AppError::validacion("datos_iniciales", mensaje)
}

/// El error de un servicio, con el elemento de los datos iniciales que lo
/// causó. Las fallas técnicas se devuelven tal cual.
fn en_contexto(elemento: &str, e: AppError) -> AppError {
    match e {
        AppError::Interno(_) => e,
        otro => invalido(format!("En los datos iniciales, {elemento}: {otro}")),
    }
}

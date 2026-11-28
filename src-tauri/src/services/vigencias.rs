//! Mecanismo común de vigencias para precio, comisión y sueldo (RN-22–25).
//!
//! Cada `TipoVigencia` sabe en qué tabla vive y a qué elemento pertenece
//! (servicio o persona). Los servicios de cada área (`servicios`, `personal`)
//! exponen funciones con nombre propio que delegan aquí.
//!
//! Las vigencias se agregan, corrigen y eliminan sin validar registros: los
//! registros guardan una copia del valor aplicado (ADR-0003).

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension};

use crate::domain::vigencia::{self, Vigencia, VigenciaInput};
use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoVigencia {
    /// `precio_servicio`, de un servicio.
    Precio,
    /// `comision`, de un servicio.
    Comision,
    /// `sueldo_trabajador`, de un trabajador.
    Sueldo,
}

struct Tabla {
    tabla: &'static str,
    /// Columna que apunta al dueño de la vigencia.
    dueno: &'static str,
    valor: &'static str,
    tabla_dueno: &'static str,
    /// "precio", "comisión", "sueldo diario", para los mensajes.
    nombre_valor: &'static str,
    /// "El servicio", "El trabajador".
    nombre_dueno: &'static str,
    /// Pantalla donde se define el valor.
    pantalla: &'static str,
}

impl TipoVigencia {
    fn tabla(self) -> Tabla {
        match self {
            TipoVigencia::Precio => Tabla {
                tabla: "precio_servicio",
                dueno: "servicio_id",
                valor: "precio",
                tabla_dueno: "servicio",
                nombre_valor: "precio",
                nombre_dueno: "El servicio",
                pantalla: "Servicios",
            },
            TipoVigencia::Comision => Tabla {
                tabla: "comision",
                dueno: "servicio_id",
                valor: "monto",
                tabla_dueno: "servicio",
                nombre_valor: "comisión",
                nombre_dueno: "El servicio",
                pantalla: "Servicios",
            },
            TipoVigencia::Sueldo => Tabla {
                tabla: "sueldo_trabajador",
                dueno: "personal_id",
                valor: "monto_diario",
                tabla_dueno: "personal",
                nombre_valor: "sueldo diario",
                nombre_dueno: "El trabajador",
                pantalla: "Personal",
            },
        }
    }
}

/// Vigencias de un elemento, de la más reciente a la más antigua.
pub fn listar(conn: &Connection, tipo: TipoVigencia, dueno_id: i64) -> AppResult<Vec<Vigencia>> {
    let t = tipo.tabla();
    let mut stmt = conn.prepare(&format!(
        "SELECT id, vigente_desde, {valor} FROM {tabla}
         WHERE {dueno} = ?1 ORDER BY vigente_desde DESC",
        valor = t.valor,
        tabla = t.tabla,
        dueno = t.dueno,
    ))?;
    let filas = stmt.query_map([dueno_id], |r| {
        Ok(Vigencia {
            id: r.get(0)?,
            vigente_desde: r.get(1)?,
            valor: r.get(2)?,
        })
    })?;
    Ok(filas.collect::<Result<_, _>>()?)
}

/// Agrega una vigencia (`id: None`) o corrige una existente del mismo dueño.
/// La fecha puede ser pasada o futura (RN-25, RN-45). Devuelve su id.
pub fn guardar(
    conn: &Connection,
    tipo: TipoVigencia,
    dueno_id: i64,
    input: &VigenciaInput,
) -> AppResult<i64> {
    let t = tipo.tabla();
    nombre_dueno(conn, &t, dueno_id)?;
    if input.valor < 0 {
        return Err(AppError::validacion(
            "valor",
            "El valor no puede ser negativo.",
        ));
    }
    let repetida: Option<i64> = conn
        .query_row(
            &format!(
                "SELECT id FROM {tabla} WHERE {dueno} = ?1 AND vigente_desde = ?2",
                tabla = t.tabla,
                dueno = t.dueno,
            ),
            params![dueno_id, input.vigente_desde],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(otra) = repetida {
        if Some(otra) != input.id {
            return Err(AppError::validacion(
                "vigente_desde",
                format!(
                    "Ya hay una vigencia de {} desde el {}; corrígela en vez de agregar otra.",
                    t.nombre_valor,
                    fecha_txt(input.vigente_desde)
                ),
            ));
        }
    }

    match input.id {
        None => {
            conn.execute(
                &format!(
                    "INSERT INTO {tabla} ({dueno}, vigente_desde, {valor}) VALUES (?1, ?2, ?3)",
                    tabla = t.tabla,
                    dueno = t.dueno,
                    valor = t.valor,
                ),
                params![dueno_id, input.vigente_desde, input.valor],
            )?;
            Ok(conn.last_insert_rowid())
        }
        Some(id) => {
            let cambiadas = conn.execute(
                &format!(
                    "UPDATE {tabla} SET vigente_desde = ?1, {valor} = ?2
                     WHERE id = ?3 AND {dueno} = ?4",
                    tabla = t.tabla,
                    dueno = t.dueno,
                    valor = t.valor,
                ),
                params![input.vigente_desde, input.valor, id, dueno_id],
            )?;
            if cambiadas == 0 {
                return Err(AppError::no_encontrado("La vigencia ya no existe."));
            }
            Ok(id)
        }
    }
}

/// Elimina una vigencia. No toca los registros que ya usaron su valor.
pub fn eliminar(conn: &Connection, tipo: TipoVigencia, id: i64) -> AppResult<()> {
    let t = tipo.tabla();
    let borradas = conn.execute(&format!("DELETE FROM {} WHERE id = ?1", t.tabla), [id])?;
    if borradas == 0 {
        return Err(AppError::no_encontrado("La vigencia ya no existe."));
    }
    Ok(())
}

/// Elimina todas las vigencias de un elemento (al eliminar el elemento).
pub fn eliminar_de(conn: &Connection, tipo: TipoVigencia, dueno_id: i64) -> AppResult<()> {
    let t = tipo.tabla();
    conn.execute(
        &format!("DELETE FROM {} WHERE {} = ?1", t.tabla, t.dueno),
        [dueno_id],
    )?;
    Ok(())
}

/// Valor vigente a `fecha`, o `None` si no hay ninguno definido.
pub fn vigente_opcional(
    conn: &Connection,
    tipo: TipoVigencia,
    dueno_id: i64,
    fecha: NaiveDate,
) -> AppResult<Option<i64>> {
    let vigencias = listar(conn, tipo, dueno_id)?;
    Ok(vigencia::vigente_a(&vigencias, fecha).map(|v| v.valor))
}

/// RN-25: valor vigente a `fecha`. Si no hay ninguno, error de validación en
/// el campo `campo` que pide definirlo en la pantalla que corresponde.
pub fn vigente(
    conn: &Connection,
    tipo: TipoVigencia,
    dueno_id: i64,
    fecha: NaiveDate,
    campo: &str,
) -> AppResult<i64> {
    if let Some(valor) = vigente_opcional(conn, tipo, dueno_id, fecha)? {
        return Ok(valor);
    }
    let t = tipo.tabla();
    let nombre = nombre_dueno(conn, &t, dueno_id)?;
    Err(AppError::validacion(
        campo,
        format!(
            "{} «{}» no tiene {} vigente al {}. Agrega una vigencia en {} antes de registrar.",
            t.nombre_dueno,
            nombre,
            t.nombre_valor,
            fecha_txt(fecha),
            t.pantalla
        ),
    ))
}

fn nombre_dueno(conn: &Connection, t: &Tabla, dueno_id: i64) -> AppResult<String> {
    conn.query_row(
        &format!("SELECT nombre FROM {} WHERE id = ?1", t.tabla_dueno),
        [dueno_id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or_else(|| AppError::no_encontrado(format!("{} no existe.", t.nombre_dueno)))
}

fn fecha_txt(f: NaiveDate) -> String {
    f.format("%d-%m-%Y").to_string()
}

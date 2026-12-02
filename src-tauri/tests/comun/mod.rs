//! Arnés compartido por las pruebas de la costura de servicio.
//!
//! Cada archivo en `tests/` declara `mod comun;` y usa estas utilidades.
#![allow(dead_code)]

pub mod referencia;

use chrono::NaiveDate;
use rusqlite::Connection;

/// Base SQLite en memoria con todas las migraciones aplicadas y claves
/// foráneas activas.
pub fn base() -> Connection {
    mundoazul_lib::db::abrir_en_memoria().expect("base en memoria")
}

/// Fecha desde texto ISO, para escribir escenarios legibles: `f("2026-03-15")`.
pub fn f(iso: &str) -> NaiveDate {
    NaiveDate::parse_from_str(iso, "%Y-%m-%d").expect("fecha ISO")
}

/// "Hoy" fijo de las pruebas. Las funciones de servicio lo reciben como
/// parámetro, así que una fecha posterior a esta es futura.
pub fn hoy() -> NaiveDate {
    f("2026-03-15")
}

// Asignaciones a través del servicio del día (ticket 07).

/// Agrega al día una asignación de `cantidad` personas del servicio al guía,
/// conservando las que el día ya tenía. Usa la comisión vigente a la fecha.
pub fn asignar(conn: &mut Connection, guia_id: i64, servicio_id: i64, cantidad: i64, fecha: &str) {
    use mundoazul_lib::services::dia::{self, AsignacionInput};
    let mut asignaciones: Vec<AsignacionInput> = dia::dia_obtener(conn, f(fecha))
        .unwrap()
        .asignaciones
        .into_iter()
        .map(|a| AsignacionInput {
            guia_id: a.guia_id,
            servicio_id: a.servicio_id,
            cantidad: a.cantidad,
        })
        .collect();
    asignaciones.push(AsignacionInput {
        guia_id,
        servicio_id,
        cantidad,
    });
    dia::asignaciones_guardar(conn, f(fecha), &asignaciones, hoy()).unwrap();
}

/// Agrega una comisión de 8.000 vigente desde el 01-01-2026 al servicio.
pub fn agregar_comision(conn: &Connection, servicio_id: i64) {
    mundoazul_lib::services::servicios::comision_guardar(
        conn,
        servicio_id,
        mundoazul_lib::domain::vigencia::VigenciaInput {
            id: None,
            vigente_desde: f("2026-01-01"),
            valor: 8000,
        },
    )
    .unwrap();
}

/// Una asignación de una persona del servicio (al que le agrega una comisión)
/// a un guía nuevo, en `fecha` (ISO).
pub fn asignar_a_guia_nuevo(conn: &mut Connection, servicio_id: i64, fecha: &str) {
    use mundoazul_lib::services::personal::{self, PersonaInput, Rol};
    let guia = personal::personal_guardar(
        conn,
        PersonaInput {
            id: None,
            nombre: "Guía de prueba".into(),
            rol: Rol::Guia,
            es_dueno: false,
        },
    )
    .unwrap();
    agregar_comision(conn, servicio_id);
    asignar(conn, guia, servicio_id, 1, fecha);
}

/// Una asignación de una persona de un servicio nuevo (con comisión) al guía
/// `guia_id`, en `fecha` (ISO).
pub fn asignar_servicio_nuevo(conn: &mut Connection, guia_id: i64, fecha: &str) {
    let servicio = mundoazul_lib::services::servicios::servicio_guardar(
        conn,
        mundoazul_lib::services::servicios::ServicioInput {
            id: None,
            nombre: format!("Servicio de prueba {guia_id}"),
        },
    )
    .unwrap();
    agregar_comision(conn, servicio);
    asignar(conn, guia_id, servicio, 1, fecha);
}

// Escenarios de catálogo y ventas.

/// Un servicio con un precio vigente desde `desde` (ISO).
pub fn servicio_con_precio(conn: &Connection, nombre: &str, desde: &str, precio: i64) -> i64 {
    let id = mundoazul_lib::services::servicios::servicio_guardar(
        conn,
        mundoazul_lib::services::servicios::ServicioInput {
            id: None,
            nombre: nombre.into(),
        },
    )
    .unwrap();
    agregar_precio(conn, id, desde, precio);
    id
}

/// Agrega una vigencia de precio al servicio; devuelve su id.
pub fn agregar_precio(conn: &Connection, servicio_id: i64, desde: &str, precio: i64) -> i64 {
    mundoazul_lib::services::servicios::precio_guardar(
        conn,
        servicio_id,
        mundoazul_lib::domain::vigencia::VigenciaInput {
            id: None,
            vigente_desde: f(desde),
            valor: precio,
        },
    )
    .unwrap()
}

/// Una venta nueva de `cantidad` personas del servicio en `fecha` (ISO), con
/// el precio vigente. Devuelve su id.
pub fn vender(conn: &mut Connection, servicio_id: i64, cantidad: i64, fecha: &str) -> i64 {
    use mundoazul_lib::services::ventas::{self, ItemInput, VentaInput};
    ventas::venta_guardar(
        conn,
        VentaInput {
            id: None,
            fecha: f(fecha),
            nota: None,
            items: vec![ItemInput {
                servicio_id,
                cantidad,
                ..Default::default()
            }],
            ..Default::default()
        },
        hoy(),
    )
    .unwrap()
}

// Bonos y días trabajados a través del servicio de personal (ticket 08).

/// Un bono de 5.000 a `personal_id` en `fecha` (ISO).
pub fn registrar_bono(conn: &Connection, personal_id: i64, fecha: &str) -> i64 {
    use mundoazul_lib::services::personal::{self, BonoInput};
    personal::bono_guardar(
        conn,
        BonoInput {
            id: None,
            personal_id,
            fecha: f(fecha),
            monto: 5000,
            nota: None,
        },
        hoy(),
    )
    .unwrap()
}

/// Un día trabajado de `personal_id` en `fecha` (ISO) por su sueldo vigente,
/// que el trabajador debe tener.
pub fn registrar_dia_trabajado(conn: &mut Connection, personal_id: i64, fecha: &str) -> i64 {
    use mundoazul_lib::services::personal::{self, DiaTrabajadoInput};
    let monto = personal::sueldo_vigente(conn, personal_id, f(fecha)).unwrap();
    personal::dias_trabajados_registrar(
        conn,
        f(fecha),
        &[DiaTrabajadoInput { personal_id, monto }],
        hoy(),
    )
    .unwrap()[0]
}

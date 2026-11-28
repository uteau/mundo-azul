//! Arnés compartido por las pruebas de la costura de servicio.
//!
//! Cada archivo en `tests/` declara `mod comun;` y usa estas utilidades.
#![allow(dead_code)]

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

// Asignación con SQL directo porque el servicio del día (ticket 07) aún no
// existe. Cuando exista, reemplázala por una llamada a esa función.

/// Una asignación de una persona del servicio a un guía nuevo, en `fecha` (ISO).
pub fn registrar_asignacion_sql(conn: &Connection, servicio_id: i64, fecha: &str) {
    conn.execute(
        "INSERT INTO personal (nombre, rol) VALUES ('Guía de prueba', 'guia')",
        [],
    )
    .unwrap();
    let guia = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO asignacion (fecha, guia_id, servicio_id, cantidad, comision)
         VALUES (?1, ?2, ?3, 1, 8000)",
        rusqlite::params![fecha, guia, servicio_id],
    )
    .unwrap();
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

// Registros de una persona dada (ticket 03), con SQL directo y temporales:
// reemplázalos por las funciones del día (07) y de bonos (08) cuando existan.

/// Una asignación de una persona de un servicio nuevo al guía `guia_id`.
pub fn registrar_asignacion_de_guia_sql(conn: &Connection, guia_id: i64, fecha: &str) {
    conn.execute(
        "INSERT INTO servicio (nombre) VALUES ('Servicio de prueba ' || ?1)",
        [guia_id],
    )
    .unwrap();
    let servicio = conn.last_insert_rowid();
    conn.execute(
        "INSERT INTO asignacion (fecha, guia_id, servicio_id, cantidad, comision)
         VALUES (?1, ?2, ?3, 1, 8000)",
        rusqlite::params![fecha, guia_id, servicio],
    )
    .unwrap();
}

/// Un bono de 5.000 a `personal_id` en `fecha` (ISO).
pub fn registrar_bono_sql(conn: &Connection, personal_id: i64, fecha: &str) {
    conn.execute(
        "INSERT INTO bono (personal_id, fecha, monto) VALUES (?1, ?2, 5000)",
        rusqlite::params![personal_id, fecha],
    )
    .unwrap();
}

/// Un día trabajado de 30.000 de `personal_id` en `fecha` (ISO).
pub fn registrar_dia_trabajado_sql(conn: &Connection, personal_id: i64, fecha: &str) {
    conn.execute(
        "INSERT INTO dia_trabajado (personal_id, fecha, monto) VALUES (?1, ?2, 30000)",
        rusqlite::params![personal_id, fecha],
    )
    .unwrap();
}

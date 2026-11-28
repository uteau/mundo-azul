//! Restricciones que la migración inicial garantiza en la base, como última
//! defensa bajo las validaciones de los servicios. Única prueba que usa SQL
//! directo: los tickets siguientes prueban las reglas a través de servicios.

mod comun;

use rusqlite::Connection;

fn ejecutar(conn: &Connection, sql: &str) -> rusqlite::Result<()> {
    conn.execute_batch(sql)
}

#[test]
fn hay_como_maximo_un_dueno_y_debe_ser_guia() {
    let conn = comun::base();
    ejecutar(&conn, "INSERT INTO personal (nombre, rol, es_dueno) VALUES ('Ana', 'guia', 1)").unwrap();

    assert!(ejecutar(&conn, "INSERT INTO personal (nombre, rol, es_dueno) VALUES ('Beto', 'guia', 1)").is_err());
    assert!(ejecutar(&conn, "INSERT INTO personal (nombre, rol, es_dueno) VALUES ('Caro', 'trabajador', 1)").is_err());
}

#[test]
fn una_venta_tiene_un_solo_item_por_servicio() {
    let conn = comun::base();
    ejecutar(
        &conn,
        "INSERT INTO servicio (id, nombre) VALUES (1, 'Bautizo');
         INSERT INTO venta (id, fecha) VALUES (1, '2026-03-01');
         INSERT INTO venta_item (venta_id, servicio_id, cantidad, precio_unitario) VALUES (1, 1, 2, 45000);",
    )
    .unwrap();

    assert!(ejecutar(
        &conn,
        "INSERT INTO venta_item (venta_id, servicio_id, cantidad, precio_unitario) VALUES (1, 1, 1, 45000)"
    )
    .is_err());
}

#[test]
fn la_asignacion_guarda_su_comision_y_es_unica_por_guia_servicio_y_dia() {
    let conn = comun::base();
    ejecutar(
        &conn,
        "INSERT INTO servicio (id, nombre) VALUES (1, 'Bautizo');
         INSERT INTO personal (id, nombre, rol) VALUES (1, 'Ana', 'guia');
         INSERT INTO asignacion (fecha, guia_id, servicio_id, cantidad, comision)
           VALUES ('2026-03-01', 1, 1, 3, 8000);",
    )
    .unwrap();

    let total: i64 = conn
        .query_row("SELECT total FROM v_comision_detalle", [], |r| r.get(0))
        .unwrap();
    assert_eq!(total, 24000);
    assert!(ejecutar(
        &conn,
        "INSERT INTO asignacion (fecha, guia_id, servicio_id, cantidad) VALUES ('2026-03-02', 1, 1, 1)"
    )
    .is_err(), "la comisión es obligatoria");
    assert!(ejecutar(
        &conn,
        "INSERT INTO asignacion (fecha, guia_id, servicio_id, cantidad, comision) VALUES ('2026-03-01', 1, 1, 1, 8000)"
    )
    .is_err(), "duplicado del mismo par en el día");
}

#[test]
fn la_vista_de_items_deriva_bucearon_y_bruto() {
    let conn = comun::base();
    ejecutar(
        &conn,
        "INSERT INTO servicio (id, nombre) VALUES (1, 'Bautizo');
         INSERT INTO venta (id, fecha) VALUES (1, '2026-03-01');
         INSERT INTO venta_item (venta_id, servicio_id, cantidad, precio_unitario, inasistencias, abono_retenido)
           VALUES (1, 1, 4, 45000, 1, 22500);",
    )
    .unwrap();

    let (bucearon, bruto): (i64, i64) = conn
        .query_row("SELECT bucearon, bruto FROM v_venta_item", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    assert_eq!((bucearon, bruto), (3, 135000));
}

#[test]
fn las_claves_foraneas_rechazan_referencias_inexistentes() {
    let conn = comun::base();

    assert!(ejecutar(
        &conn,
        "INSERT INTO costo (fecha, categoria_id, monto) VALUES ('2026-03-01', 999, 1000)"
    )
    .is_err());
}

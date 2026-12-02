//! Remuneraciones: cuánto ganó cada guía y cada trabajador por día
//! (RN-26–28, RN-31, ADR-0003).

mod comun;

use comun::f;
use mundoazul_lib::domain::vigencia::VigenciaInput;
use mundoazul_lib::reports::remuneraciones;
use mundoazul_lib::services::personal::{self, PersonaInput, Rol};
use mundoazul_lib::services::servicios;
use rusqlite::Connection;

fn persona(conn: &Connection, nombre: &str, rol: Rol, es_dueno: bool) -> i64 {
    personal::personal_guardar(
        conn,
        PersonaInput {
            id: None,
            nombre: nombre.into(),
            rol,
            es_dueno,
        },
    )
    .unwrap()
}

fn guia(conn: &Connection, nombre: &str) -> i64 {
    persona(conn, nombre, Rol::Guia, false)
}

/// Un servicio con precio 40.000 y comisión `comision` vigentes desde el 01-01-2026.
fn servicio(conn: &Connection, nombre: &str, comision: i64) -> i64 {
    let id = comun::servicio_con_precio(conn, nombre, "2026-01-01", 40000);
    comision_desde(conn, id, "2026-01-01", comision);
    id
}

fn comision_desde(conn: &Connection, servicio_id: i64, desde: &str, monto: i64) {
    servicios::comision_guardar(
        conn,
        servicio_id,
        VigenciaInput {
            id: None,
            vigente_desde: f(desde),
            valor: monto,
        },
    )
    .unwrap();
}

#[test]
fn el_guia_gana_comision_por_persona_de_cada_servicio_mas_sus_bonos_del_dia() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    let snorkel = servicio(&conn, "Snorkel", 3000);
    comun::asignar(&mut conn, ana, bautizo, 3, "2026-03-05");
    comun::asignar(&mut conn, ana, snorkel, 2, "2026-03-05");
    comun::registrar_bono(&conn, ana, "2026-03-05"); // 5.000

    let r = remuneraciones::remuneraciones_guias(&conn, Some(f("2026-03-01")), Some(f("2026-03-31")))
        .unwrap();

    let ana = &r.guias[0];
    assert_eq!(ana.nombre, "Ana");
    let dia = &ana.dias[0];
    assert_eq!(dia.fecha, f("2026-03-05"));
    // Detalle: personas y comisión aplicada por servicio.
    let detalle: Vec<_> = dia
        .servicios
        .iter()
        .map(|s| (s.servicio_nombre.as_str(), s.personas, s.comision, s.subtotal))
        .collect();
    assert_eq!(detalle, vec![("Bautizo", 3, 8000, 24000), ("Snorkel", 2, 3000, 6000)]);
    assert_eq!((dia.comisiones, dia.bonos, dia.total), (30000, 5000, 35000));
    assert_eq!(r.total, 35000);
}

fn trabajador_con_sueldo(conn: &Connection, nombre: &str, sueldo: i64) -> i64 {
    let id = persona(conn, nombre, Rol::Trabajador, false);
    personal::sueldo_guardar(
        conn,
        id,
        VigenciaInput {
            id: None,
            vigente_desde: f("2026-01-01"),
            valor: sueldo,
        },
    )
    .unwrap();
    id
}

#[test]
fn el_trabajador_gana_el_monto_de_cada_dia_trabajado_mas_sus_bonos() {
    let mut conn = comun::base();
    let luis = trabajador_con_sueldo(&conn, "Luis", 30000);
    let rosa = trabajador_con_sueldo(&conn, "Rosa", 25000);
    comun::registrar_dia_trabajado(&mut conn, luis, "2026-03-05");
    comun::registrar_dia_trabajado(&mut conn, luis, "2026-03-06");
    comun::registrar_dia_trabajado(&mut conn, rosa, "2026-03-06");
    comun::registrar_bono(&conn, luis, "2026-03-06"); // 5.000
    comun::registrar_bono(&conn, luis, "2026-02-28"); // fuera del rango

    let r = remuneraciones::remuneraciones_trabajadores(
        &conn,
        Some(f("2026-03-01")),
        Some(f("2026-03-31")),
    )
    .unwrap();

    let nombres: Vec<_> = r.trabajadores.iter().map(|t| t.nombre.as_str()).collect();
    assert_eq!(nombres, vec!["Luis", "Rosa"]);
    let luis = &r.trabajadores[0];
    let dias: Vec<_> = luis
        .dias
        .iter()
        .map(|d| (d.fecha, d.sueldo, d.bonos, d.total))
        .collect();
    assert_eq!(
        dias,
        vec![
            (f("2026-03-05"), 30000, 0, 30000),
            (f("2026-03-06"), 30000, 5000, 35000),
        ]
    );
    assert_eq!((luis.sueldos, luis.bonos, luis.total), (60000, 5000, 65000));
    assert_eq!(r.trabajadores[1].total, 25000);
    assert_eq!(r.total, 90000);
}

fn rango_marzo() -> (Option<chrono::NaiveDate>, Option<chrono::NaiveDate>) {
    (Some(f("2026-03-01")), Some(f("2026-03-31")))
}

#[test]
fn el_dueno_aparece_con_remuneracion_cero_aunque_tenga_asignaciones() {
    let mut conn = comun::base();
    let dueno = persona(&conn, "Dueño", Rol::Guia, true);
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    comun::asignar(&mut conn, dueno, bautizo, 4, "2026-03-05");
    comun::asignar(&mut conn, ana, bautizo, 1, "2026-03-05");

    let (desde, hasta) = rango_marzo();
    let r = remuneraciones::remuneraciones_guias(&conn, desde, hasta).unwrap();

    let d = r.guias.iter().find(|g| g.es_dueno).unwrap();
    assert_eq!(d.dias[0].servicios[0].personas, 4);
    assert_eq!((d.comisiones, d.bonos, d.total), (0, 0, 0));
    assert_eq!(r.total, 8000); // solo Ana
}

#[test]
fn las_asignaciones_anteriores_a_un_cambio_de_comision_conservan_la_suya() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    comun::asignar(&mut conn, ana, bautizo, 2, "2026-03-05");
    // La comisión sube a 10.000 desde el 10-03; la asignación del 05 ya está guardada.
    comision_desde(&conn, bautizo, "2026-03-10", 10000);
    comun::asignar(&mut conn, ana, bautizo, 2, "2026-03-12");

    let (desde, hasta) = rango_marzo();
    let r = remuneraciones::remuneraciones_guias(&conn, desde, hasta).unwrap();

    let dias: Vec<_> = r.guias[0].dias.iter().map(|d| (d.fecha, d.total)).collect();
    assert_eq!(
        dias,
        vec![(f("2026-03-05"), 16000), (f("2026-03-12"), 20000)]
    );
    assert_eq!(r.guias[0].total, 36000);
}

#[test]
fn las_inasistencias_y_los_descuentos_no_afectan_las_comisiones() {
    use mundoazul_lib::services::ventas::{self, ItemInput, VentaInput};
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    let motivo = ventas::motivo_guardar(&conn, None, "Cortesía").unwrap().id;
    // 3 personas, 1 no se presentó, con descuento: ninguna de las dos cosas toca la comisión.
    ventas::venta_guardar(
        &mut conn,
        VentaInput {
            id: None,
            fecha: f("2026-03-05"),
            nota: None,
            items: vec![ItemInput {
                servicio_id: bautizo,
                cantidad: 3,
                inasistencias: 1,
                abono_retenido: None,
            }],
            descuento: 10000,
            motivo_descuento_id: Some(motivo),
        },
        comun::hoy(),
    )
    .unwrap();
    comun::asignar(&mut conn, ana, bautizo, 2, "2026-03-05");

    let (desde, hasta) = rango_marzo();
    let r = remuneraciones::remuneraciones_guias(&conn, desde, hasta).unwrap();

    assert_eq!(r.guias[0].total, 16000);
}

#[test]
fn un_guia_con_bono_en_un_dia_sin_asignaciones_aparece_ese_dia_y_los_totales_suman_todo() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let beto = guia(&conn, "Beto");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    comun::asignar(&mut conn, ana, bautizo, 1, "2026-03-05");
    comun::registrar_bono(&conn, ana, "2026-03-06");
    comun::asignar(&mut conn, beto, bautizo, 3, "2026-03-06");
    // Fuera del rango: no suma.
    comun::asignar(&mut conn, beto, bautizo, 5, "2026-02-27");

    let (desde, hasta) = rango_marzo();
    let r = remuneraciones::remuneraciones_guias(&conn, desde, hasta).unwrap();

    let ana = &r.guias[0];
    assert_eq!(ana.dias.len(), 2);
    assert!(ana.dias[1].servicios.is_empty());
    assert_eq!((ana.dias[1].comisiones, ana.dias[1].total), (0, 5000));
    assert_eq!((ana.comisiones, ana.bonos, ana.total), (8000, 5000, 13000));
    assert_eq!(r.guias[1].total, 24000);
    assert_eq!(r.total, 37000);
}

#[test]
fn un_rango_invertido_se_rechaza() {
    let conn = comun::base();
    let r = remuneraciones::remuneraciones_guias(&conn, Some(f("2026-03-31")), Some(f("2026-03-01")));
    assert_eq!(r.unwrap_err().code(), "validacion");
}

#[test]
fn un_bono_antiguo_del_dueno_no_suma_a_su_remuneracion() {
    let conn = comun::base();
    let dueno = persona(&conn, "Dueño", Rol::Guia, true);
    // El servicio impide crear bonos del dueño (RN-27); aquí se simula un dato inconsistente.
    conn.execute(
        "INSERT INTO bono (personal_id, fecha, monto) VALUES (?1, '2026-03-05', 5000)",
        [dueno],
    )
    .unwrap();

    let (desde, hasta) = rango_marzo();
    let r = remuneraciones::remuneraciones_guias(&conn, desde, hasta).unwrap();

    assert_eq!(r.total, 0);
    assert!(r.guias.iter().all(|g| g.total == 0));
}

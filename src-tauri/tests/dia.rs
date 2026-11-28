//! Día: asignaciones guía × servicio y cuadre por servicio (RF-15–17,
//! RN-17–20, RN-23, ADR-0001, ADR-0003).

mod comun;

use comun::{f, hoy};
use mundoazul_lib::domain::vigencia::VigenciaInput;
use mundoazul_lib::services::dia::{self, AsignacionInput};
use mundoazul_lib::services::personal::{self, PersonaInput, Rol};
use mundoazul_lib::services::servicios;
use mundoazul_lib::services::ventas::{self, ItemInput, VentaInput};
use rusqlite::Connection;

fn guia(conn: &Connection, nombre: &str) -> i64 {
    persona(conn, nombre, Rol::Guia, false)
}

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

/// Un servicio con precio y comisión vigentes desde el 01-01-2026.
fn servicio(conn: &Connection, nombre: &str, comision: i64) -> i64 {
    let id = comun::servicio_con_precio(conn, nombre, "2026-01-01", 40000);
    comision_desde(conn, id, "2026-01-01", comision);
    id
}

fn comision_desde(conn: &Connection, servicio_id: i64, desde: &str, monto: i64) -> i64 {
    servicios::comision_guardar(
        conn,
        servicio_id,
        VigenciaInput {
            id: None,
            vigente_desde: f(desde),
            valor: monto,
        },
    )
    .unwrap()
}

fn a(guia_id: i64, servicio_id: i64, cantidad: i64) -> AsignacionInput {
    AsignacionInput {
        guia_id,
        servicio_id,
        cantidad,
    }
}

fn guardar(
    conn: &mut Connection,
    fecha: &str,
    asignaciones: Vec<AsignacionInput>,
) -> mundoazul_lib::error::AppResult<Vec<dia::CuadreServicio>> {
    dia::asignaciones_guardar(conn, f(fecha), &asignaciones, hoy())
}

/// (guía, servicio, cantidad, comisión) de las asignaciones del día.
fn asignaciones(conn: &Connection, fecha: &str) -> Vec<(i64, i64, i64, i64)> {
    dia::dia_obtener(conn, f(fecha))
        .unwrap()
        .asignaciones
        .iter()
        .map(|x| (x.guia_id, x.servicio_id, x.cantidad, x.comision))
        .collect()
}

#[test]
fn las_asignaciones_guardadas_toman_la_comision_vigente_a_su_fecha() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    comision_desde(&conn, bautizo, "2026-03-10", 9000);

    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();
    guardar(&mut conn, "2026-03-12", vec![a(ana, bautizo, 2)]).unwrap();

    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 3, 8000)]
    );
    assert_eq!(
        asignaciones(&conn, "2026-03-12"),
        vec![(ana, bautizo, 2, 9000)]
    );
}

#[test]
fn una_asignacion_debe_tener_al_menos_una_persona() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);

    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 1)]).unwrap();
    let err = guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 0)]).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("cantidad"));
    // El rechazo no toca lo ya guardado.
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 1, 8000)]
    );
}

#[test]
fn solo_un_guia_puede_recibir_asignaciones() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let pedro = persona(&conn, "Pedro", Rol::Trabajador, false);
    let bautizo = servicio(&conn, "Bautizo", 8000);

    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 2)]).unwrap();
    let err = guardar(&mut conn, "2026-03-05", vec![a(pedro, bautizo, 2)]).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("guia_id"));
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 2, 8000)]
    );
}

#[test]
fn un_guia_puede_llevar_varios_servicios_el_mismo_dia_pero_un_par_va_en_una_sola_fila() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    let curso = servicio(&conn, "Curso Open Water", 50000);

    guardar(
        &mut conn,
        "2026-03-05",
        vec![a(ana, bautizo, 12), a(ana, curso, 2)],
    )
    .unwrap();
    let err = guardar(
        &mut conn,
        "2026-03-05",
        vec![a(ana, bautizo, 2), a(ana, bautizo, 1)],
    )
    .unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("asignaciones"));
    // Sin tope de personas por guía (ADR-0001).
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 12, 8000), (ana, curso, 2, 50000)]
    );
}

#[test]
fn una_asignacion_nueva_requiere_comision_vigente_a_su_fecha() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    comision_desde(&conn, bautizo, "2026-03-10", 8000);

    guardar(&mut conn, "2026-03-10", vec![a(ana, bautizo, 2)]).unwrap();
    let err = guardar(&mut conn, "2026-03-09", vec![a(ana, bautizo, 2)]).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("servicio_id"));
    assert!(asignaciones(&conn, "2026-03-09").is_empty());
}

#[test]
fn las_asignaciones_no_aceptan_una_fecha_posterior_a_hoy() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);

    guardar(&mut conn, "2026-03-15", vec![a(ana, bautizo, 2)]).unwrap();
    let err = guardar(&mut conn, "2026-03-16", vec![a(ana, bautizo, 2)]).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("fecha"));
    assert!(asignaciones(&conn, "2026-03-16").is_empty());
}

#[test]
fn al_volver_a_guardar_el_dia_un_par_existente_conserva_su_comision_y_uno_nuevo_toma_la_vigente() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let luis = guia(&conn, "Luis");
    let bautizo = servicio(&conn, "Bautizo", 8000);

    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();
    // Una vigencia nueva que ya cubre el 05-03.
    comision_desde(&conn, bautizo, "2026-03-01", 9500);
    guardar(
        &mut conn,
        "2026-03-05",
        vec![a(ana, bautizo, 4), a(luis, bautizo, 2)],
    )
    .unwrap();

    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 4, 8000), (luis, bautizo, 2, 9500)]
    );
}

#[test]
fn quitar_un_par_y_volver_a_agregarlo_toma_la_comision_vigente() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);

    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();
    comision_desde(&conn, bautizo, "2026-03-01", 9500);
    guardar(&mut conn, "2026-03-05", vec![]).unwrap();
    assert!(asignaciones(&conn, "2026-03-05").is_empty());
    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();

    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 3, 9500)]
    );
}

#[test]
fn cambiar_corregir_o_eliminar_una_comision_no_altera_las_asignaciones_guardadas() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let vigencia = comision_desde(&conn, bautizo, "2026-01-01", 8000);
    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();

    comision_desde(&conn, bautizo, "2026-03-01", 9000);
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 3, 8000)]
    );

    servicios::comision_guardar(
        &conn,
        bautizo,
        VigenciaInput {
            id: Some(vigencia),
            vigente_desde: f("2026-01-01"),
            valor: 7000,
        },
    )
    .unwrap();
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 3, 8000)]
    );

    servicios::comision_eliminar(&conn, vigencia).unwrap();
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 3, 8000)]
    );
}

#[test]
fn el_dueno_puede_tener_asignaciones_con_comision_cero() {
    let mut conn = comun::base();
    let dueno = persona(&conn, "Marta", Rol::Guia, true);
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);

    guardar(
        &mut conn,
        "2026-03-05",
        vec![a(dueno, bautizo, 4), a(ana, bautizo, 2)],
    )
    .unwrap();

    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 2, 8000), (dueno, bautizo, 4, 0)]
    );
}

#[test]
fn un_guia_desactivado_conserva_sus_asignaciones_del_dia_pero_no_recibe_nuevas() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    let curso = servicio(&conn, "Curso Open Water", 50000);
    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();
    personal::personal_set_activo(&conn, ana, false).unwrap();

    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 5)]).unwrap();
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 5, 8000)]
    );

    let otro_dia = guardar(&mut conn, "2026-03-06", vec![a(ana, bautizo, 1)]).unwrap_err();
    assert_eq!(otro_dia.campo(), Some("guia_id"));
    // Se conserva el par (guía, servicio) ya guardado, no el guía: un par
    // nuevo con otro servicio es una asignación nueva (RN-44).
    let otro_servicio = guardar(
        &mut conn,
        "2026-03-05",
        vec![a(ana, bautizo, 5), a(ana, curso, 1)],
    )
    .unwrap_err();
    assert_eq!(otro_servicio.code(), "validacion");
    assert_eq!(otro_servicio.campo(), Some("guia_id"));
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 5, 8000)]
    );
}

#[test]
fn un_servicio_desactivado_se_conserva_en_el_dia_pero_no_se_asigna_de_nuevo() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let luis = guia(&conn, "Luis");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();
    servicios::servicio_set_activo(&conn, bautizo, false).unwrap();

    guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 4)]).unwrap();
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 4, 8000)]
    );

    // Asignado a Ana ese día no lo habilita para otro guía (RN-44, por par).
    let otro_guia = guardar(
        &mut conn,
        "2026-03-05",
        vec![a(ana, bautizo, 4), a(luis, bautizo, 1)],
    )
    .unwrap_err();
    assert_eq!(otro_guia.code(), "validacion");
    assert_eq!(otro_guia.campo(), Some("servicio_id"));

    let err = guardar(&mut conn, "2026-03-06", vec![a(ana, bautizo, 1)]).unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("servicio_id"));
    assert_eq!(
        asignaciones(&conn, "2026-03-05"),
        vec![(ana, bautizo, 4, 8000)]
    );
}

/// Una venta de un ítem con inasistencias, con el abono propuesto.
fn vender(conn: &mut Connection, servicio_id: i64, cantidad: i64, inasistencias: i64, fecha: &str) {
    ventas::venta_guardar(
        conn,
        VentaInput {
            fecha: f(fecha),
            items: vec![ItemInput {
                servicio_id,
                cantidad,
                inasistencias,
                ..Default::default()
            }],
            ..Default::default()
        },
        hoy(),
    )
    .unwrap();
}

/// (servicio, bucearon, asignadas, diferencia) de un cuadre.
fn filas(cuadre: &[dia::CuadreServicio]) -> Vec<(i64, i64, i64, i64)> {
    cuadre
        .iter()
        .map(|c| (c.servicio_id, c.bucearon, c.asignadas, c.diferencia))
        .collect()
}

#[test]
fn el_cuadre_compara_por_servicio_las_asignadas_con_las_que_bucearon() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let luis = guia(&conn, "Luis");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    let curso = servicio(&conn, "Curso Open Water", 50000);
    let snorkel = servicio(&conn, "Snorkel", 3000);
    let nocturna = servicio(&conn, "Nocturna", 10000);
    // Bautizo: 6 + 4 vendidas, 2 inasistencias → bucearon 8.
    vender(&mut conn, bautizo, 6, 2, "2026-03-05");
    vender(&mut conn, bautizo, 4, 0, "2026-03-05");
    // Curso: bucearon 2. Snorkel: bucearon 3, sin asignaciones.
    vender(&mut conn, curso, 2, 0, "2026-03-05");
    vender(&mut conn, snorkel, 3, 0, "2026-03-05");
    // Otro día no cuenta.
    vender(&mut conn, curso, 5, 0, "2026-03-06");

    let aviso = guardar(
        &mut conn,
        "2026-03-05",
        vec![
            a(ana, bautizo, 5),
            a(luis, bautizo, 2),
            a(ana, curso, 3),
            a(luis, nocturna, 1),
        ],
    )
    .unwrap();

    // diferencia = asignadas − bucearon: < 0 faltan asignaciones, > 0 sobran.
    let esperado = vec![
        (bautizo, 8, 7, -1),
        (curso, 2, 3, 1),
        (nocturna, 0, 1, 1),
        (snorkel, 3, 0, -3),
    ];
    assert_eq!(filas(&aviso), esperado);
    assert_eq!(
        filas(&dia::dia_obtener(&conn, f("2026-03-05")).unwrap().cuadre),
        esperado
    );
}

#[test]
fn un_dia_cuadrado_no_tiene_diferencias_y_toda_persona_inasistente_no_se_asigna() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    let curso = servicio(&conn, "Curso Open Water", 50000);
    vender(&mut conn, bautizo, 3, 0, "2026-03-05");
    // Nadie se presentó: bucearon 0.
    vender(&mut conn, curso, 2, 2, "2026-03-05");

    let aviso = guardar(&mut conn, "2026-03-05", vec![a(ana, bautizo, 3)]).unwrap();

    assert_eq!(filas(&aviso), vec![(bautizo, 3, 3, 0), (curso, 0, 0, 0)]);
}

#[test]
fn el_dia_muestra_sus_ventas() {
    let mut conn = comun::base();
    let bautizo = servicio(&conn, "Bautizo", 8000);
    vender(&mut conn, bautizo, 3, 1, "2026-03-05");
    vender(&mut conn, bautizo, 1, 0, "2026-03-06");

    let dia = dia::dia_obtener(&conn, f("2026-03-05")).unwrap();

    assert_eq!(dia.ventas.len(), 1);
    assert_eq!(dia.ventas[0].items[0].bucearon, 2);
}

#[test]
fn el_listado_de_dias_descuadrados_devuelve_los_dias_del_rango_con_diferencias() {
    let mut conn = comun::base();
    let ana = guia(&conn, "Ana");
    let bautizo = servicio(&conn, "Bautizo", 8000);
    let curso = servicio(&conn, "Curso Open Water", 50000);
    // 01-03: descuadrado (venta sin asignaciones).
    vender(&mut conn, bautizo, 2, 0, "2026-03-01");
    // 02-03: cuadrado.
    vender(&mut conn, bautizo, 2, 0, "2026-03-02");
    guardar(&mut conn, "2026-03-02", vec![a(ana, bautizo, 2)]).unwrap();
    // 03-03: Bautizo cuadra, Curso tiene asignaciones sin ventas.
    vender(&mut conn, bautizo, 1, 0, "2026-03-03");
    guardar(
        &mut conn,
        "2026-03-03",
        vec![a(ana, bautizo, 1), a(ana, curso, 1)],
    )
    .unwrap();
    // 04-03: descuadrado, pero fuera del rango.
    vender(&mut conn, curso, 1, 0, "2026-03-04");

    let dias = dia::dias_descuadrados(&conn, f("2026-03-01"), f("2026-03-03")).unwrap();

    let resumen: Vec<_> = dias
        .iter()
        .map(|d| (d.fecha, filas(&d.servicios)))
        .collect();
    assert_eq!(
        resumen,
        vec![
            (f("2026-03-01"), vec![(bautizo, 2, 0, -2)]),
            (f("2026-03-03"), vec![(curso, 0, 1, 1)]),
        ]
    );
}

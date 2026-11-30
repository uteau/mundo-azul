//! Días trabajados y bonos (RF-08, RF-09, RN-25, RN-27–RN-30, RN-45).

mod comun;

use comun::{f, hoy};
use mundoazul_lib::domain::vigencia::VigenciaInput;
use mundoazul_lib::services::dia;
use mundoazul_lib::services::personal::{self, BonoInput, DiaTrabajadoInput, PersonaInput, Rol};

fn crear(conn: &rusqlite::Connection, nombre: &str, rol: Rol) -> i64 {
    personal::personal_guardar(
        conn,
        PersonaInput {
            id: None,
            nombre: nombre.into(),
            rol,
            es_dueno: false,
        },
    )
    .unwrap()
}

/// Trabajador con sueldo de 30.000 desde el 01-01-2026 y 35.000 desde el 10-03-2026.
fn trabajador_con_sueldo(conn: &rusqlite::Connection, nombre: &str) -> i64 {
    let id = crear(conn, nombre, Rol::Trabajador);
    for (desde, valor) in [("2026-01-01", 30_000), ("2026-03-10", 35_000)] {
        personal::sueldo_guardar(
            conn,
            id,
            VigenciaInput {
                id: None,
                vigente_desde: f(desde),
                valor,
            },
        )
        .unwrap();
    }
    id
}

fn trabajo(personal_id: i64, monto: i64) -> DiaTrabajadoInput {
    DiaTrabajadoInput { personal_id, monto }
}

#[test]
fn el_dia_trabajado_guarda_el_monto_editado() {
    let mut conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");

    personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, 32_000)],
        hoy(),
    )
    .unwrap();

    let dia = dia::dia_obtener(&conn, f("2026-03-05")).unwrap();
    assert_eq!(dia.dias_trabajados.len(), 1);
    assert_eq!(dia.dias_trabajados[0].personal_id, beto);
    assert_eq!(dia.dias_trabajados[0].personal_nombre, "Beto");
    assert_eq!(dia.dias_trabajados[0].monto, 32_000);
    assert!(dia::dia_obtener(&conn, f("2026-03-06"))
        .unwrap()
        .dias_trabajados
        .is_empty());
}

#[test]
fn el_monto_propuesto_es_el_sueldo_vigente_a_la_fecha() {
    let conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");
    let sin_sueldo = crear(&conn, "Carla", Rol::Trabajador);
    crear(&conn, "Ana", Rol::Guia);

    let propuesto = |fecha: &str| {
        dia::dia_obtener(&conn, f(fecha))
            .unwrap()
            .trabajadores
            .into_iter()
            .map(|t| (t.personal_id, t.monto_propuesto))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        propuesto("2026-03-09"),
        vec![(beto, Some(30_000)), (sin_sueldo, None)]
    );
    assert_eq!(
        propuesto("2026-03-10"),
        vec![(beto, Some(35_000)), (sin_sueldo, None)]
    );
}

#[test]
fn un_trabajador_tiene_a_lo_mas_un_dia_trabajado_por_fecha() {
    let mut conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");
    personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap();

    let err = personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("personal_id"));

    // Repetido dentro de la misma marcación: tampoco.
    let err = personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-06"),
        &[trabajo(beto, 30_000), trabajo(beto, 10_000)],
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.campo(), Some("personal_id"));

    // Otra fecha sí.
    personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-07"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap();
    let todos = personal::dias_trabajados_listar(
        &conn,
        Some(f("2026-03-01")),
        Some(f("2026-03-31")),
        Some(beto),
    )
    .unwrap();
    assert_eq!(
        todos.iter().map(|d| d.fecha).collect::<Vec<_>>(),
        vec![f("2026-03-05"), f("2026-03-07")]
    );
}

#[test]
fn sin_sueldo_vigente_a_la_fecha_el_dia_trabajado_se_rechaza() {
    let mut conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");

    // El primer sueldo rige desde el 01-01-2026.
    let err = personal::dias_trabajados_registrar(
        &mut conn,
        f("2025-12-31"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("personal_id"));
    assert!(personal::dias_trabajados_listar(
        &conn,
        Some(f("2025-12-31")),
        Some(f("2025-12-31")),
        None
    )
    .unwrap()
    .is_empty());

    personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-01-01"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap();
}

#[test]
fn un_dia_trabajado_con_fecha_posterior_a_hoy_se_rechaza() {
    let mut conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");

    let err = personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-16"),
        &[trabajo(beto, 35_000)],
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.campo(), Some("fecha"));

    personal::dias_trabajados_registrar(&mut conn, hoy(), &[trabajo(beto, 35_000)], hoy()).unwrap();
}

#[test]
fn solo_un_trabajador_tiene_dias_trabajados() {
    let mut conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);

    let err = personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(ana, 30_000)],
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("personal_id"));
}

#[test]
fn el_monto_de_un_dia_trabajado_no_es_negativo() {
    let mut conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");

    let err = personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, -1)],
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.campo(), Some("monto"));

    personal::dias_trabajados_registrar(&mut conn, f("2026-03-05"), &[trabajo(beto, 0)], hoy())
        .unwrap();
}

#[test]
fn un_trabajador_desactivado_no_se_ofrece_ni_se_marca() {
    let mut conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");
    personal::personal_set_activo(&conn, beto, false).unwrap();

    assert!(dia::dia_obtener(&conn, f("2026-03-05"))
        .unwrap()
        .trabajadores
        .is_empty());
    let err = personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.campo(), Some("personal_id"));

    personal::personal_set_activo(&conn, beto, true).unwrap();
    personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap();
}

#[test]
fn un_dia_trabajado_se_edita_y_se_elimina() {
    let mut conn = comun::base();
    let beto = trabajador_con_sueldo(&conn, "Beto");
    let ids = personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap();

    personal::dia_trabajado_actualizar(&conn, ids[0], 15_000).unwrap();
    assert_eq!(
        dia::dia_obtener(&conn, f("2026-03-05"))
            .unwrap()
            .dias_trabajados[0]
            .monto,
        15_000
    );
    let err = personal::dia_trabajado_actualizar(&conn, ids[0], -5).unwrap_err();
    assert_eq!(err.campo(), Some("monto"));

    personal::dia_trabajado_eliminar(&conn, ids[0]).unwrap();
    assert!(dia::dia_obtener(&conn, f("2026-03-05"))
        .unwrap()
        .dias_trabajados
        .is_empty());
    assert_eq!(
        personal::dia_trabajado_eliminar(&conn, ids[0])
            .unwrap_err()
            .code(),
        "no_encontrado"
    );
    // Eliminado, se puede volver a marcar.
    personal::dias_trabajados_registrar(
        &mut conn,
        f("2026-03-05"),
        &[trabajo(beto, 30_000)],
        hoy(),
    )
    .unwrap();
}

fn bono(personal_id: i64, fecha: &str, monto: i64) -> BonoInput {
    BonoInput {
        id: None,
        personal_id,
        fecha: f(fecha),
        monto,
        nota: None,
    }
}

#[test]
fn un_bono_ingresado_despues_queda_en_su_fecha_aunque_el_guia_no_tenga_asignaciones() {
    let conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);

    // Hoy es 15-03; el bono es del 01-03 y Ana no llevó personas ese día.
    personal::bono_guardar(
        &conn,
        BonoInput {
            nota: Some("Arregló el compresor".into()),
            ..bono(ana, "2026-03-01", 5_000)
        },
        hoy(),
    )
    .unwrap();

    let dia = dia::dia_obtener(&conn, f("2026-03-01")).unwrap();
    assert!(dia.asignaciones.is_empty());
    assert_eq!(dia.bonos.len(), 1);
    assert_eq!(dia.bonos[0].personal_id, ana);
    assert_eq!(dia.bonos[0].personal_nombre, "Ana");
    assert_eq!(dia.bonos[0].fecha, f("2026-03-01"));
    assert_eq!(dia.bonos[0].monto, 5_000);
    assert_eq!(dia.bonos[0].nota.as_deref(), Some("Arregló el compresor"));
    assert!(dia::dia_obtener(&conn, hoy()).unwrap().bonos.is_empty());
}

#[test]
fn el_dueno_no_recibe_bonos() {
    let conn = comun::base();
    let dueno = personal::personal_guardar(
        &conn,
        PersonaInput {
            id: None,
            nombre: "Pedro".into(),
            rol: Rol::Guia,
            es_dueno: true,
        },
    )
    .unwrap();
    let ana = crear(&conn, "Ana", Rol::Guia);

    let err = personal::bono_guardar(&conn, bono(dueno, "2026-03-01", 5_000), hoy()).unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("personal_id"));

    // Tampoco al editar un bono existente para pasárselo al dueño.
    let id = personal::bono_guardar(&conn, bono(ana, "2026-03-01", 5_000), hoy()).unwrap();
    let err = personal::bono_guardar(
        &conn,
        BonoInput {
            id: Some(id),
            ..bono(dueno, "2026-03-01", 5_000)
        },
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.campo(), Some("personal_id"));
    assert_eq!(
        personal::bonos_listar(&conn, Some(f("2026-03-01")), Some(f("2026-03-01")), None)
            .unwrap()
            .iter()
            .map(|b| b.personal_id)
            .collect::<Vec<_>>(),
        vec![ana]
    );
}

#[test]
fn un_bono_con_fecha_posterior_a_hoy_se_rechaza() {
    let conn = comun::base();
    let beto = crear(&conn, "Beto", Rol::Trabajador);

    let err = personal::bono_guardar(&conn, bono(beto, "2026-03-16", 5_000), hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("fecha"));

    personal::bono_guardar(&conn, bono(beto, "2026-03-15", 5_000), hoy()).unwrap();
}

#[test]
fn un_bono_tiene_monto_positivo() {
    let conn = comun::base();
    let beto = crear(&conn, "Beto", Rol::Trabajador);

    let err = personal::bono_guardar(&conn, bono(beto, "2026-03-01", 0), hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("monto"));

    personal::bono_guardar(&conn, bono(beto, "2026-03-01", 1), hoy()).unwrap();
}

#[test]
fn una_persona_desactivada_no_recibe_bonos_nuevos_pero_conserva_los_suyos() {
    let conn = comun::base();
    let beto = crear(&conn, "Beto", Rol::Trabajador);
    let id = personal::bono_guardar(&conn, bono(beto, "2026-03-01", 5_000), hoy()).unwrap();
    personal::personal_set_activo(&conn, beto, false).unwrap();

    let err = personal::bono_guardar(&conn, bono(beto, "2026-03-02", 5_000), hoy()).unwrap_err();
    assert_eq!(err.campo(), Some("personal_id"));

    // El bono que ya tenía se puede corregir.
    personal::bono_guardar(
        &conn,
        BonoInput {
            id: Some(id),
            ..bono(beto, "2026-03-01", 6_000)
        },
        hoy(),
    )
    .unwrap();
}

#[test]
fn el_listado_de_bonos_filtra_por_rango_y_persona_y_permite_editar_y_eliminar() {
    let conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);
    let beto = crear(&conn, "Beto", Rol::Trabajador);
    let feb = personal::bono_guardar(&conn, bono(ana, "2026-02-28", 4_000), hoy()).unwrap();
    let ana_marzo = personal::bono_guardar(&conn, bono(ana, "2026-03-02", 5_000), hoy()).unwrap();
    let beto_marzo = personal::bono_guardar(&conn, bono(beto, "2026-03-01", 6_000), hoy()).unwrap();

    let ids = |desde: &str, hasta: &str, persona: Option<i64>| {
        personal::bonos_listar(&conn, Some(f(desde)), Some(f(hasta)), persona)
            .unwrap()
            .into_iter()
            .map(|b| (b.id, b.monto))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids("2026-03-01", "2026-03-31", None),
        vec![(beto_marzo, 6_000), (ana_marzo, 5_000)]
    );
    assert_eq!(
        ids("2026-02-01", "2026-03-31", Some(ana)),
        vec![(feb, 4_000), (ana_marzo, 5_000)]
    );

    // Editar puede mover el bono de fecha y cambiar su monto.
    personal::bono_guardar(
        &conn,
        BonoInput {
            id: Some(feb),
            ..bono(ana, "2026-03-03", 4_500)
        },
        hoy(),
    )
    .unwrap();
    assert_eq!(ids("2026-02-01", "2026-02-28", None), vec![]);
    assert_eq!(ids("2026-03-03", "2026-03-03", None), vec![(feb, 4_500)]);

    // Sin extremos, el rango no limita.
    assert_eq!(
        personal::bonos_listar(&conn, None, None, Some(ana))
            .unwrap()
            .len(),
        2
    );

    personal::bono_eliminar(&conn, ana_marzo).unwrap();
    assert_eq!(
        ids("2026-03-01", "2026-03-31", Some(ana)),
        vec![(feb, 4_500)]
    );
    assert_eq!(
        personal::bono_eliminar(&conn, ana_marzo)
            .unwrap_err()
            .code(),
        "no_encontrado"
    );
}

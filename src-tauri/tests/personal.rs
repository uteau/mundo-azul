//! Personal: guías, dueño y trabajadores con sueldo diario por vigencias
//! (RF-05, RF-06, RN-25, RN-27, RN-42, RN-44).

mod comun;

use comun::{f, hoy};
use mundoazul_lib::domain::vigencia::VigenciaInput;
use mundoazul_lib::services::personal::{self, PersonaInput, Rol};

fn input(nombre: &str, rol: Rol) -> PersonaInput {
    PersonaInput {
        id: None,
        nombre: nombre.into(),
        rol,
        es_dueno: false,
    }
}

fn crear(conn: &rusqlite::Connection, nombre: &str, rol: Rol) -> i64 {
    personal::personal_guardar(conn, input(nombre, rol)).unwrap()
}

#[test]
fn el_listado_por_rol_separa_guias_de_trabajadores() {
    let conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);
    let beto = crear(&conn, "Beto", Rol::Trabajador);

    let guias = personal::personal_listar(&conn, Some(Rol::Guia), true, hoy()).unwrap();
    assert_eq!(guias.iter().map(|p| p.id).collect::<Vec<_>>(), vec![ana]);
    assert_eq!(guias[0].nombre, "Ana");
    assert!(guias[0].activo);
    assert!(!guias[0].es_dueno);

    let trabajadores =
        personal::personal_listar(&conn, Some(Rol::Trabajador), true, hoy()).unwrap();
    assert_eq!(
        trabajadores.iter().map(|p| p.id).collect::<Vec<_>>(),
        vec![beto]
    );

    let todos = personal::personal_listar(&conn, None, true, hoy()).unwrap();
    assert_eq!(todos.len(), 2);
}

#[test]
fn editar_cambia_el_nombre_pero_no_el_rol() {
    let conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);

    personal::personal_guardar(
        &conn,
        PersonaInput {
            id: Some(ana),
            ..input("Ana María", Rol::Guia)
        },
    )
    .unwrap();
    let err = personal::personal_guardar(
        &conn,
        PersonaInput {
            id: Some(ana),
            ..input("Ana María", Rol::Trabajador)
        },
    )
    .unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("rol"));
    let guias = personal::personal_listar(&conn, Some(Rol::Guia), true, hoy()).unwrap();
    assert_eq!(guias[0].nombre, "Ana María");
}

#[test]
fn una_persona_necesita_nombre() {
    let conn = comun::base();
    let err = personal::personal_guardar(&conn, input("  ", Rol::Trabajador)).unwrap_err();
    assert_eq!(err.campo(), Some("nombre"));
}

fn dueno(conn: &rusqlite::Connection) -> Vec<i64> {
    personal::personal_listar(conn, None, true, hoy())
        .unwrap()
        .into_iter()
        .filter(|p| p.es_dueno)
        .map(|p| p.id)
        .collect()
}

fn marcar_dueno(
    conn: &rusqlite::Connection,
    id: i64,
    nombre: &str,
    es_dueno: bool,
) -> mundoazul_lib::error::AppResult<i64> {
    personal::personal_guardar(
        conn,
        PersonaInput {
            id: Some(id),
            es_dueno,
            ..input(nombre, Rol::Guia)
        },
    )
}

#[test]
fn un_guia_se_marca_y_desmarca_como_dueno() {
    let conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);

    marcar_dueno(&conn, ana, "Ana", true).unwrap();
    assert_eq!(dueno(&conn), vec![ana]);

    marcar_dueno(&conn, ana, "Ana", false).unwrap();
    assert_eq!(dueno(&conn), Vec::<i64>::new());
}

#[test]
fn hay_como_maximo_un_dueno() {
    let conn = comun::base();
    let ana = personal::personal_guardar(
        &conn,
        PersonaInput {
            es_dueno: true,
            ..input("Ana", Rol::Guia)
        },
    )
    .unwrap();
    let carlos = crear(&conn, "Carlos", Rol::Guia);

    let err = marcar_dueno(&conn, carlos, "Carlos", true).unwrap_err();
    assert_eq!(err.campo(), Some("es_dueno"));
    let err = personal::personal_guardar(
        &conn,
        PersonaInput {
            es_dueno: true,
            ..input("Dora", Rol::Guia)
        },
    )
    .unwrap_err();
    assert_eq!(err.campo(), Some("es_dueno"));

    assert_eq!(dueno(&conn), vec![ana]);
}

#[test]
fn un_trabajador_no_puede_ser_dueno() {
    let conn = comun::base();
    let err = personal::personal_guardar(
        &conn,
        PersonaInput {
            es_dueno: true,
            ..input("Beto", Rol::Trabajador)
        },
    )
    .unwrap_err();
    assert_eq!(err.campo(), Some("es_dueno"));
}

#[test]
fn la_marca_de_dueno_no_cambia_en_un_guia_con_asignaciones_o_bonos() {
    let mut conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);
    comun::asignar_servicio_nuevo(&mut conn, ana, "2026-03-01");
    let err = marcar_dueno(&conn, ana, "Ana", true).unwrap_err();
    assert_eq!(err.campo(), Some("es_dueno"));

    let carlos = crear(&conn, "Carlos", Rol::Guia);
    marcar_dueno(&conn, carlos, "Carlos", true).unwrap();
    comun::asignar_servicio_nuevo(&mut conn, carlos, "2026-03-01");
    let err = marcar_dueno(&conn, carlos, "Carlos", false).unwrap_err();
    assert_eq!(err.campo(), Some("es_dueno"));

    let dora = crear(&conn, "Dora", Rol::Guia);
    comun::registrar_bono(&conn, dora, "2026-03-02");
    let err = marcar_dueno(&conn, dora, "Dora", true).unwrap_err();
    assert_eq!(err.campo(), Some("es_dueno"));

    assert_eq!(dueno(&conn), vec![carlos]);
    // Con registros, el nombre sí se puede editar sin tocar la marca.
    marcar_dueno(&conn, carlos, "Carlos A.", true).unwrap();
}

fn vigencia(desde: &str, valor: i64) -> VigenciaInput {
    VigenciaInput {
        id: None,
        vigente_desde: f(desde),
        valor,
    }
}

#[test]
fn el_sueldo_vigente_de_un_trabajador_depende_de_la_fecha() {
    let conn = comun::base();
    let beto = crear(&conn, "Beto", Rol::Trabajador);
    personal::sueldo_guardar(&conn, beto, vigencia("2026-01-01", 30_000)).unwrap();
    personal::sueldo_guardar(&conn, beto, vigencia("2026-03-10", 35_000)).unwrap();

    assert_eq!(
        personal::sueldo_vigente(&conn, beto, f("2026-03-09")).unwrap(),
        30_000
    );
    assert_eq!(
        personal::sueldo_vigente(&conn, beto, f("2026-03-10")).unwrap(),
        35_000
    );
    let err = personal::sueldo_vigente(&conn, beto, f("2025-12-31")).unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("personal_id"));

    assert_eq!(personal::sueldos_listar(&conn, beto).unwrap().len(), 2);
    let lista = personal::personal_listar(&conn, Some(Rol::Trabajador), true, hoy()).unwrap();
    assert_eq!(lista[0].sueldo_hoy, Some(35_000));
}

#[test]
fn corregir_y_eliminar_un_sueldo_cambia_el_vigente() {
    let conn = comun::base();
    let beto = crear(&conn, "Beto", Rol::Trabajador);
    personal::sueldo_guardar(&conn, beto, vigencia("2026-01-01", 30_000)).unwrap();
    let marzo = personal::sueldo_guardar(&conn, beto, vigencia("2026-03-01", 35_000)).unwrap();

    personal::sueldo_guardar(
        &conn,
        beto,
        VigenciaInput {
            id: Some(marzo),
            ..vigencia("2026-03-01", 36_000)
        },
    )
    .unwrap();
    assert_eq!(
        personal::sueldo_vigente(&conn, beto, hoy()).unwrap(),
        36_000
    );

    personal::sueldo_eliminar(&conn, marzo).unwrap();
    assert_eq!(
        personal::sueldo_vigente(&conn, beto, hoy()).unwrap(),
        30_000
    );
}

#[test]
fn un_guia_no_tiene_sueldo() {
    let conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);
    let err = personal::sueldo_guardar(&conn, ana, vigencia("2026-01-01", 30_000)).unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert!(personal::sueldos_listar(&conn, ana).unwrap().is_empty());
}

#[test]
fn una_persona_desactivada_no_se_ofrece_pero_conserva_su_historia() {
    let mut conn = comun::base();
    let beto = crear(&conn, "Beto", Rol::Trabajador);
    personal::sueldo_guardar(&conn, beto, vigencia("2026-01-01", 30_000)).unwrap();
    comun::registrar_dia_trabajado(&mut conn, beto, "2026-03-01");

    personal::personal_set_activo(&conn, beto, false).unwrap();

    assert!(
        personal::personal_listar(&conn, Some(Rol::Trabajador), false, hoy())
            .unwrap()
            .is_empty()
    );
    let todos = personal::personal_listar(&conn, Some(Rol::Trabajador), true, hoy()).unwrap();
    assert_eq!(todos.len(), 1);
    assert!(!todos[0].activo);
    assert_eq!(
        personal::sueldo_vigente(&conn, beto, f("2026-03-01")).unwrap(),
        30_000
    );

    personal::personal_set_activo(&conn, beto, true).unwrap();
    assert_eq!(
        personal::personal_listar(&conn, None, false, hoy())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn una_persona_sin_registros_se_elimina_con_sus_sueldos() {
    let mut conn = comun::base();
    let beto = crear(&conn, "Beto", Rol::Trabajador);
    personal::sueldo_guardar(&conn, beto, vigencia("2026-01-01", 30_000)).unwrap();

    personal::personal_eliminar(&mut conn, beto).unwrap();

    assert!(personal::personal_listar(&conn, None, true, hoy())
        .unwrap()
        .is_empty());
    assert!(personal::sueldos_listar(&conn, beto).unwrap().is_empty());
    assert_eq!(
        personal::personal_eliminar(&mut conn, beto)
            .unwrap_err()
            .code(),
        "no_encontrado"
    );
}

#[test]
fn una_persona_con_registros_no_se_elimina() {
    let mut conn = comun::base();
    let ana = crear(&conn, "Ana", Rol::Guia);
    comun::asignar_servicio_nuevo(&mut conn, ana, "2026-03-01");
    let beto = crear(&conn, "Beto", Rol::Trabajador);
    personal::sueldo_guardar(&conn, beto, vigencia("2026-01-01", 30_000)).unwrap();
    comun::registrar_dia_trabajado(&mut conn, beto, "2026-03-01");
    let carla = crear(&conn, "Carla", Rol::Trabajador);
    comun::registrar_bono(&conn, carla, "2026-03-01");

    for id in [ana, beto, carla] {
        assert_eq!(
            personal::personal_eliminar(&mut conn, id)
                .unwrap_err()
                .code(),
            "conflicto"
        );
    }
    assert_eq!(
        personal::personal_listar(&conn, None, true, hoy())
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn un_rol_desconocido_en_la_base_es_un_error_interno_y_no_un_trabajador() {
    let conn = comun::base();
    // Solo una base dañada o editada a mano puede tenerlo.
    conn.execute_batch(
        "PRAGMA ignore_check_constraints = ON;
         INSERT INTO personal (nombre, rol) VALUES ('Zoe', 'instructor');",
    )
    .unwrap();

    let err = personal::personal_listar(&conn, None, true, comun::hoy()).unwrap_err();

    assert_eq!(err.code(), "interno");
}

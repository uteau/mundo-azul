//! Servicios, precios y comisiones con vigencias (RF-01–04, RN-22, RN-23,
//! RN-25, RN-42, RN-44).

mod comun;

use comun::{f, hoy};
use mundoazul_lib::domain::vigencia::VigenciaInput;
use mundoazul_lib::services::servicios::{self, ServicioInput};

#[test]
fn un_servicio_nuevo_aparece_activo_en_el_listado_sin_precio_ni_comision() {
    let conn = comun::base();

    let id = servicios::servicio_guardar(
        &conn,
        ServicioInput {
            id: None,
            nombre: "Bautizo".into(),
        },
    )
    .unwrap();

    let lista = servicios::servicios_listar(&conn, true, hoy()).unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0].id, id);
    assert_eq!(lista[0].nombre, "Bautizo");
    assert!(lista[0].activo);
    assert_eq!(lista[0].precio_hoy, None);
    assert_eq!(lista[0].comision_hoy, None);
}

fn crear(conn: &rusqlite::Connection, nombre: &str) -> i64 {
    servicios::servicio_guardar(
        conn,
        ServicioInput {
            id: None,
            nombre: nombre.into(),
        },
    )
    .unwrap()
}

fn vigencia(desde: &str, valor: i64) -> VigenciaInput {
    VigenciaInput {
        id: None,
        vigente_desde: f(desde),
        valor,
    }
}

#[test]
fn el_precio_rige_desde_su_fecha_exacta_de_inicio() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-03-01", 45_000)).unwrap();

    assert_eq!(
        servicios::precio_vigente(&conn, bautizo, f("2026-03-01")).unwrap(),
        45_000
    );
    assert_eq!(
        servicios::precio_vigente(&conn, bautizo, f("2026-02-28")).unwrap(),
        40_000
    );
}

#[test]
fn entre_dos_vigencias_rige_la_mas_reciente_ya_iniciada() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::comision_guardar(&conn, bautizo, vigencia("2025-10-01", 8_000)).unwrap();
    servicios::comision_guardar(&conn, bautizo, vigencia("2026-10-01", 9_000)).unwrap();

    assert_eq!(
        servicios::comision_vigente(&conn, bautizo, f("2026-02-14")).unwrap(),
        8_000
    );
    assert_eq!(
        servicios::comision_vigente(&conn, bautizo, f("2027-01-05")).unwrap(),
        9_000
    );
}

#[test]
fn antes_de_la_primera_vigencia_no_hay_valor_y_el_error_pide_definirlo() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-03-01", 45_000)).unwrap();

    let err = servicios::precio_vigente(&conn, bautizo, f("2026-02-28")).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("servicio_id"));
    assert!(err.to_string().contains("Bautizo"), "{err}");
    assert!(err.to_string().contains("28-02-2026"), "{err}");
    assert!(err.to_string().contains("Servicios"), "{err}");

    let err = servicios::comision_vigente(&conn, bautizo, f("2026-03-10")).unwrap_err();
    assert_eq!(err.code(), "validacion");
}

#[test]
fn el_listado_muestra_el_precio_y_la_comision_vigentes_hoy_e_ignora_las_futuras() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-12-01", 50_000)).unwrap();
    servicios::comision_guardar(&conn, bautizo, vigencia("2026-03-15", 8_000)).unwrap();

    let lista = servicios::servicios_listar(&conn, true, hoy()).unwrap();

    assert_eq!(lista[0].precio_hoy, Some(40_000));
    assert_eq!(lista[0].comision_hoy, Some(8_000));
}

#[test]
fn agregar_una_vigencia_conserva_las_anteriores_en_el_historico() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::precio_guardar(&conn, bautizo, vigencia("2025-01-01", 35_000)).unwrap();
    servicios::precio_guardar(&conn, bautizo, vigencia("2027-01-01", 48_000)).unwrap();
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();

    let historico: Vec<(String, i64)> = servicios::precios_listar(&conn, bautizo)
        .unwrap()
        .into_iter()
        .map(|v| (v.vigente_desde.to_string(), v.valor))
        .collect();
    assert_eq!(
        historico,
        [
            ("2027-01-01".to_string(), 48_000),
            ("2026-01-01".to_string(), 40_000),
            ("2025-01-01".to_string(), 35_000),
        ]
    );
}

#[test]
fn corregir_una_vigencia_cambia_su_valor_y_su_fecha() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    let id = servicios::comision_guardar(&conn, bautizo, vigencia("2026-01-01", 80_000)).unwrap();

    servicios::comision_guardar(
        &conn,
        bautizo,
        VigenciaInput {
            id: Some(id),
            vigente_desde: f("2026-01-05"),
            valor: 8_000,
        },
    )
    .unwrap();

    let comisiones = servicios::comisiones_listar(&conn, bautizo).unwrap();
    assert_eq!(comisiones.len(), 1);
    assert_eq!(comisiones[0].vigente_desde, f("2026-01-05"));
    assert_eq!(comisiones[0].valor, 8_000);
    assert!(servicios::comision_vigente(&conn, bautizo, f("2026-01-04")).is_err());
}

#[test]
fn eliminar_una_vigencia_deja_regir_la_anterior() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();
    let alza = servicios::precio_guardar(&conn, bautizo, vigencia("2026-03-01", 45_000)).unwrap();

    servicios::precio_eliminar(&conn, alza).unwrap();

    assert_eq!(
        servicios::precio_vigente(&conn, bautizo, f("2026-03-10")).unwrap(),
        40_000
    );
    assert_eq!(
        servicios::precio_eliminar(&conn, alza).unwrap_err().code(),
        "no_encontrado"
    );
}

#[test]
fn no_se_aceptan_dos_vigencias_del_mismo_valor_con_la_misma_fecha_ni_montos_negativos() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();

    let repetida =
        servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 42_000)).unwrap_err();
    assert_eq!(repetida.code(), "validacion");
    assert_eq!(repetida.campo(), Some("vigente_desde"));

    let negativa =
        servicios::comision_guardar(&conn, bautizo, vigencia("2026-01-01", -1)).unwrap_err();
    assert_eq!(negativa.campo(), Some("valor"));

    // Precio y comisión son vigencias independientes: la misma fecha sirve.
    servicios::comision_guardar(&conn, bautizo, vigencia("2026-01-01", 0)).unwrap();
}

#[test]
fn una_vigencia_de_un_servicio_no_rige_para_otro() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    let curso = crear(&conn, "Curso Open Water");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();

    assert!(servicios::precio_vigente(&conn, curso, f("2026-03-01")).is_err());
    let ajena = servicios::precio_guardar(
        &conn,
        curso,
        VigenciaInput {
            id: Some(1),
            vigente_desde: f("2026-02-01"),
            valor: 1,
        },
    )
    .unwrap_err();
    assert_eq!(ajena.code(), "no_encontrado");
}

#[test]
fn renombrar_un_servicio_conserva_sus_vigencias_y_no_admite_nombres_repetidos() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    crear(&conn, "Inmersión guiada");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();

    servicios::servicio_guardar(
        &conn,
        ServicioInput {
            id: Some(bautizo),
            nombre: "  Bautizo de mar ".into(),
        },
    )
    .unwrap();

    let lista = servicios::servicios_listar(&conn, true, hoy()).unwrap();
    assert_eq!(lista[0].nombre, "Bautizo de mar");
    assert_eq!(lista[0].precio_hoy, Some(40_000));

    let repetido = servicios::servicio_guardar(
        &conn,
        ServicioInput {
            id: Some(bautizo),
            nombre: "inmersión GUIADA".into(),
        },
    )
    .unwrap_err();
    assert_eq!(repetido.campo(), Some("nombre"));
    let vacio = servicios::servicio_guardar(
        &conn,
        ServicioInput {
            id: None,
            nombre: "  ".into(),
        },
    )
    .unwrap_err();
    assert_eq!(vacio.campo(), Some("nombre"));
}

#[test]
fn un_servicio_desactivado_no_se_ofrece_en_formularios_nuevos_pero_conserva_su_historia() {
    let conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    let curso = crear(&conn, "Curso Open Water");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();

    servicios::servicio_set_activo(&conn, bautizo, false).unwrap();

    let ofrecidos: Vec<i64> = servicios::servicios_listar(&conn, false, hoy())
        .unwrap()
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(ofrecidos, [curso]);
    let todos = servicios::servicios_listar(&conn, true, hoy()).unwrap();
    let inactivo = todos.iter().find(|s| s.id == bautizo).unwrap();
    assert!(!inactivo.activo);
    assert_eq!(inactivo.precio_hoy, Some(40_000));

    servicios::servicio_set_activo(&conn, bautizo, true).unwrap();
    assert_eq!(
        servicios::servicios_listar(&conn, false, hoy())
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn un_servicio_sin_registros_se_elimina_con_sus_vigencias() {
    let mut conn = comun::base();
    let bautizo = crear(&conn, "Bautizo");
    servicios::precio_guardar(&conn, bautizo, vigencia("2026-01-01", 40_000)).unwrap();
    servicios::comision_guardar(&conn, bautizo, vigencia("2026-01-01", 8_000)).unwrap();

    servicios::servicio_eliminar(&mut conn, bautizo).unwrap();

    assert!(servicios::servicios_listar(&conn, true, hoy())
        .unwrap()
        .is_empty());
    assert!(servicios::precios_listar(&conn, bautizo)
        .unwrap()
        .is_empty());
    assert!(servicios::comisiones_listar(&conn, bautizo)
        .unwrap()
        .is_empty());
    assert_eq!(
        servicios::servicio_eliminar(&mut conn, bautizo)
            .unwrap_err()
            .code(),
        "no_encontrado"
    );
}

#[test]
fn un_servicio_con_ventas_o_asignaciones_no_se_elimina_y_solo_se_puede_desactivar() {
    let mut conn = comun::base();
    let vendido = crear(&conn, "Bautizo");
    let asignado = crear(&conn, "Curso Open Water");
    comun::agregar_precio(&conn, vendido, "2026-01-01", 40000);
    comun::vender(&mut conn, vendido, 1, "2026-03-01");
    comun::asignar_a_guia_nuevo(&mut conn, asignado, "2026-03-01");

    for id in [vendido, asignado] {
        let err = servicios::servicio_eliminar(&mut conn, id).unwrap_err();
        assert_eq!(err.code(), "conflicto");
        assert!(err.to_string().contains("desactív"), "{err}");
        servicios::servicio_set_activo(&conn, id, false).unwrap();
    }
    assert_eq!(
        servicios::servicios_listar(&conn, true, hoy())
            .unwrap()
            .len(),
        2
    );
}

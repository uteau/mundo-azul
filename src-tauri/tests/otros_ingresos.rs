//! Otros ingresos y sus categorías (RF de otros ingresos).

mod comun;

use mundoazul_lib::services::otros_ingresos::{self, FiltrosOtrosIngresos, OtroIngresoInput};

fn categoria(conn: &rusqlite::Connection, nombre: &str) -> i64 {
    otros_ingresos::categoria_guardar(conn, None, nombre)
        .unwrap()
        .id
}

fn ingreso(fecha: &str, categoria_id: i64, monto: i64) -> OtroIngresoInput {
    OtroIngresoInput {
        id: None,
        fecha: comun::f(fecha),
        categoria_id: Some(categoria_id),
        monto,
    }
}

#[test]
fn un_otro_ingreso_se_registra_con_fecha_categoria_y_monto() {
    let conn = comun::base();
    let arriendo = categoria(&conn, "Arriendo de equipos");

    let guardado = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-10", arriendo, 40_000),
        comun::hoy(),
    )
    .unwrap();

    assert_eq!(guardado.fecha, comun::f("2026-03-10"));
    assert_eq!(guardado.categoria_nombre, "Arriendo de equipos");
    assert_eq!(guardado.monto, 40_000);
    let listado =
        otros_ingresos::otros_ingresos_listar(&conn, &FiltrosOtrosIngresos::default()).unwrap();
    assert_eq!(listado.otros_ingresos, vec![guardado]);
    assert_eq!(listado.total, 40_000);
}

#[test]
fn un_otro_ingreso_sin_monto_positivo_se_rechaza() {
    let conn = comun::base();
    let arriendo = categoria(&conn, "Arriendo de equipos");

    for monto in [0, -5_000] {
        let err = otros_ingresos::otro_ingreso_guardar(
            &conn,
            &ingreso("2026-03-10", arriendo, monto),
            comun::hoy(),
        )
        .unwrap_err();
        assert_eq!(err.code(), "validacion");
        assert_eq!(err.campo(), Some("monto"));
    }
}

#[test]
fn un_otro_ingreso_sin_categoria_se_rechaza() {
    let conn = comun::base();

    let err = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &OtroIngresoInput {
            categoria_id: None,
            ..ingreso("2026-03-10", 0, 10_000)
        },
        comun::hoy(),
    )
    .unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("categoria_id"));
}

#[test]
fn un_otro_ingreso_con_fecha_posterior_a_hoy_se_rechaza() {
    let conn = comun::base();
    let arriendo = categoria(&conn, "Arriendo de equipos");

    let err = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-16", arriendo, 10_000),
        comun::hoy(),
    )
    .unwrap_err();

    assert_eq!((err.code(), err.campo()), ("validacion", Some("fecha")));
    let hoy = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-15", arriendo, 10_000),
        comun::hoy(),
    );
    assert!(hoy.is_ok());
}

#[test]
fn el_listado_filtra_por_rango_inclusivo_y_categoria_con_su_total() {
    let conn = comun::base();
    let arriendo = categoria(&conn, "Arriendo de equipos");
    let botellas = categoria(&conn, "Carga de botellas");
    for (fecha, cat, monto) in [
        ("2026-02-28", arriendo, 1_000),
        ("2026-03-01", arriendo, 20_000),
        ("2026-03-01", botellas, 5_000),
        ("2026-03-10", arriendo, 30_000),
        ("2026-03-11", arriendo, 400_000),
    ] {
        otros_ingresos::otro_ingreso_guardar(&conn, &ingreso(fecha, cat, monto), comun::hoy())
            .unwrap();
    }
    let marzo = |categoria_id| FiltrosOtrosIngresos {
        desde: Some(comun::f("2026-03-01")),
        hasta: Some(comun::f("2026-03-10")),
        categoria_id,
    };

    let todos = otros_ingresos::otros_ingresos_listar(&conn, &marzo(None)).unwrap();
    assert_eq!(todos.total, 55_000);
    assert_eq!(todos.otros_ingresos.len(), 3);
    assert_eq!(todos.otros_ingresos[0].fecha, comun::f("2026-03-10"));

    let solo_arriendo =
        otros_ingresos::otros_ingresos_listar(&conn, &marzo(Some(arriendo))).unwrap();
    assert_eq!(solo_arriendo.total, 50_000);
    assert!(solo_arriendo
        .otros_ingresos
        .iter()
        .all(|o| o.categoria_nombre == "Arriendo de equipos"));

    let sin_filtros =
        otros_ingresos::otros_ingresos_listar(&conn, &FiltrosOtrosIngresos::default()).unwrap();
    assert_eq!(sin_filtros.total, 456_000);
}

#[test]
fn un_rango_con_final_anterior_al_inicio_se_rechaza() {
    let conn = comun::base();

    let err = otros_ingresos::otros_ingresos_listar(
        &conn,
        &FiltrosOtrosIngresos {
            desde: Some(comun::f("2026-03-10")),
            hasta: Some(comun::f("2026-03-01")),
            categoria_id: None,
        },
    )
    .unwrap_err();

    assert_eq!((err.code(), err.campo()), ("validacion", Some("hasta")));
}

#[test]
fn un_otro_ingreso_se_corrige_y_el_listado_refleja_el_cambio() {
    let conn = comun::base();
    let arriendo = categoria(&conn, "Arriendo de equipos");
    let botellas = categoria(&conn, "Carga de botellas");
    let original = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-10", arriendo, 40_000),
        comun::hoy(),
    )
    .unwrap();

    let corregido = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &OtroIngresoInput {
            id: Some(original.id),
            ..ingreso("2026-03-12", botellas, 15_000)
        },
        comun::hoy(),
    )
    .unwrap();

    assert_eq!(corregido.id, original.id);
    assert_eq!(corregido.categoria_nombre, "Carga de botellas");
    let listado =
        otros_ingresos::otros_ingresos_listar(&conn, &FiltrosOtrosIngresos::default()).unwrap();
    assert_eq!(listado.otros_ingresos, vec![corregido]);
    assert_eq!(listado.total, 15_000);
}

#[test]
fn un_otro_ingreso_eliminado_sale_del_listado_y_del_total() {
    let conn = comun::base();
    let arriendo = categoria(&conn, "Arriendo de equipos");
    let a = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-10", arriendo, 40_000),
        comun::hoy(),
    )
    .unwrap();
    otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-11", arriendo, 5_000),
        comun::hoy(),
    )
    .unwrap();

    otros_ingresos::otro_ingreso_eliminar(&conn, a.id).unwrap();

    let listado =
        otros_ingresos::otros_ingresos_listar(&conn, &FiltrosOtrosIngresos::default()).unwrap();
    assert_eq!(listado.total, 5_000);
    let err = otros_ingresos::otro_ingreso_eliminar(&conn, a.id).unwrap_err();
    assert_eq!(err.code(), "no_encontrado");
}

// ---------- Categorías ----------

#[test]
fn una_base_nueva_no_trae_categorias_de_otro_ingreso() {
    let conn = comun::base();

    assert!(otros_ingresos::categorias_listar(&conn).unwrap().is_empty());
}

#[test]
fn una_categoria_sin_otros_ingresos_se_elimina() {
    let conn = comun::base();
    let botellas = categoria(&conn, "Carga de botellas");

    otros_ingresos::categoria_eliminar(&conn, botellas).unwrap();

    assert!(otros_ingresos::categorias_listar(&conn).unwrap().is_empty());
}

#[test]
fn una_categoria_con_otros_ingresos_no_se_elimina_pero_se_desactiva() {
    let conn = comun::base();
    let arriendo = categoria(&conn, "Arriendo de equipos");
    let registrado = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-10", arriendo, 40_000),
        comun::hoy(),
    )
    .unwrap();

    let err = otros_ingresos::categoria_eliminar(&conn, arriendo).unwrap_err();
    assert_eq!(err.code(), "conflicto");

    let desactivada = otros_ingresos::categoria_set_activa(&conn, arriendo, false).unwrap();
    assert!(!desactivada.activa && desactivada.en_uso);

    // Una inactiva no se ofrece para registros nuevos...
    let err = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &ingreso("2026-03-11", arriendo, 1_000),
        comun::hoy(),
    )
    .unwrap_err();
    assert_eq!(
        (err.code(), err.campo()),
        ("validacion", Some("categoria_id"))
    );
    // ...pero el registro que ya la tenía se puede seguir corrigiendo.
    let corregido = otros_ingresos::otro_ingreso_guardar(
        &conn,
        &OtroIngresoInput {
            id: Some(registrado.id),
            ..ingreso("2026-03-10", arriendo, 45_000)
        },
        comun::hoy(),
    )
    .unwrap();
    assert_eq!(corregido.monto, 45_000);
}

#[test]
fn no_puede_haber_dos_categorias_con_el_mismo_nombre() {
    let conn = comun::base();
    categoria(&conn, "Arriendo de equipos");

    let err = otros_ingresos::categoria_guardar(&conn, None, "arriendo de EQUIPOS").unwrap_err();

    assert_eq!((err.code(), err.campo()), ("validacion", Some("nombre")));
}

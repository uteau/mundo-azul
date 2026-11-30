//! Costos y categorías de costo.
//!
//! Prueba de ejemplo de la costura: arma la base con `comun::base()`, llama a
//! la función de servicio y verifica el resultado de negocio.

mod comun;

use mundoazul_lib::services::costos::{self, CostoInput, FiltrosCostos};

#[test]
fn una_base_nueva_trae_las_categorias_fijas_luz_agua_y_bencina() {
    let conn = comun::base();

    let categorias = costos::categorias_listar(&conn).unwrap();

    let fijas: Vec<&str> = categorias
        .iter()
        .filter(|c| c.fija && c.activa)
        .map(|c| c.nombre.as_str())
        .collect();
    assert_eq!(fijas, ["Agua", "Bencina", "Luz"]);
}

// ---------- Categorías ----------

#[test]
fn una_categoria_creada_desde_el_formulario_queda_activa_y_no_fija() {
    let conn = comun::base();

    let creada = costos::categoria_guardar(&conn, None, "  Mantención  ").unwrap();

    assert_eq!(creada.nombre, "Mantención");
    assert!(creada.activa && !creada.fija);
    let lista = costos::categorias_listar(&conn).unwrap();
    assert!(lista
        .iter()
        .any(|c| c.id == creada.id && c.nombre == "Mantención"));
}

// ---------- Costos ----------

fn categoria(conn: &rusqlite::Connection, nombre: &str) -> i64 {
    costos::categorias_listar(conn)
        .unwrap()
        .into_iter()
        .find(|c| c.nombre == nombre)
        .expect("categoría")
        .id
}

fn costo(fecha: &str, categoria_id: i64, monto: i64) -> CostoInput {
    CostoInput {
        id: None,
        fecha: comun::f(fecha),
        categoria_id: Some(categoria_id),
        monto,
        descripcion: None,
    }
}

#[test]
fn un_costo_se_registra_con_fecha_de_pago_categoria_monto_y_descripcion() {
    let conn = comun::base();
    let luz = categoria(&conn, "Luz");

    let guardado = costos::costo_guardar(
        &conn,
        &CostoInput {
            descripcion: Some("Boleta de febrero".into()),
            ..costo("2026-03-10", luz, 85_000)
        },
        comun::hoy(),
    )
    .unwrap();

    assert_eq!(guardado.fecha, comun::f("2026-03-10"));
    assert_eq!(guardado.categoria_nombre, "Luz");
    assert_eq!(guardado.monto, 85_000);
    assert_eq!(guardado.descripcion.as_deref(), Some("Boleta de febrero"));
    let listado = costos::costos_listar(&conn, &FiltrosCostos::default()).unwrap();
    assert_eq!(listado.costos, vec![guardado]);
    assert_eq!(listado.total, 85_000);
}

#[test]
fn un_costo_con_monto_cero_o_negativo_se_rechaza() {
    let conn = comun::base();
    let agua = categoria(&conn, "Agua");

    for monto in [0, -500] {
        let err = costos::costo_guardar(&conn, &costo("2026-03-10", agua, monto), comun::hoy())
            .unwrap_err();
        assert_eq!((err.code(), err.campo()), ("validacion", Some("monto")));
    }
    assert!(costos::costos_listar(&conn, &FiltrosCostos::default())
        .unwrap()
        .costos
        .is_empty());
}

#[test]
fn un_costo_sin_categoria_se_rechaza() {
    let conn = comun::base();

    let err = costos::costo_guardar(
        &conn,
        &CostoInput {
            categoria_id: None,
            ..costo("2026-03-10", 0, 1_000)
        },
        comun::hoy(),
    )
    .unwrap_err();

    assert_eq!(
        (err.code(), err.campo()),
        ("validacion", Some("categoria_id"))
    );
}

#[test]
fn un_costo_con_fecha_posterior_a_hoy_se_rechaza_y_uno_de_hoy_se_acepta() {
    let conn = comun::base();
    let bencina = categoria(&conn, "Bencina");

    let err = costos::costo_guardar(&conn, &costo("2026-03-16", bencina, 30_000), comun::hoy())
        .unwrap_err();
    assert_eq!((err.code(), err.campo()), ("validacion", Some("fecha")));

    costos::costo_guardar(&conn, &costo("2026-03-15", bencina, 30_000), comun::hoy()).unwrap();
}

#[test]
fn el_listado_filtra_por_rango_inclusivo_y_categoria_y_suma_el_total() {
    let conn = comun::base();
    let luz = categoria(&conn, "Luz");
    let bencina = categoria(&conn, "Bencina");
    for (fecha, cat, monto) in [
        ("2026-02-28", luz, 70_000), // fuera del rango
        ("2026-03-01", luz, 85_000), // primer día del rango
        ("2026-03-05", bencina, 30_000),
        ("2026-03-10", bencina, 25_000), // último día del rango
        ("2026-03-11", bencina, 40_000), // fuera del rango
    ] {
        costos::costo_guardar(&conn, &costo(fecha, cat, monto), comun::hoy()).unwrap();
    }
    let marzo = FiltrosCostos {
        desde: Some(comun::f("2026-03-01")),
        hasta: Some(comun::f("2026-03-10")),
        categoria_id: None,
    };

    let en_rango = costos::costos_listar(&conn, &marzo).unwrap();
    assert_eq!(en_rango.total, 140_000);
    let fechas: Vec<String> = en_rango
        .costos
        .iter()
        .map(|c| c.fecha.to_string())
        .collect();
    assert_eq!(fechas, ["2026-03-10", "2026-03-05", "2026-03-01"]);

    let bencina_en_rango = costos::costos_listar(
        &conn,
        &FiltrosCostos {
            categoria_id: Some(bencina),
            ..marzo
        },
    )
    .unwrap();
    assert_eq!(bencina_en_rango.total, 55_000);
    assert_eq!(bencina_en_rango.costos.len(), 2);

    let todo = costos::costos_listar(&conn, &FiltrosCostos::default()).unwrap();
    assert_eq!(todo.total, 250_000);
}

#[test]
fn un_rango_con_inicio_posterior_al_final_se_rechaza() {
    let conn = comun::base();

    let err = costos::costos_listar(
        &conn,
        &FiltrosCostos {
            desde: Some(comun::f("2026-03-10")),
            hasta: Some(comun::f("2026-03-01")),
            categoria_id: None,
        },
    )
    .unwrap_err();

    assert_eq!((err.code(), err.campo()), ("validacion", Some("hasta")));
}

#[test]
fn un_costo_se_edita_y_se_elimina() {
    let conn = comun::base();
    let luz = categoria(&conn, "Luz");
    let agua = categoria(&conn, "Agua");
    let original =
        costos::costo_guardar(&conn, &costo("2026-03-01", luz, 10_000), comun::hoy()).unwrap();

    let editado = costos::costo_guardar(
        &conn,
        &CostoInput {
            id: Some(original.id),
            ..costo("2026-03-02", agua, 12_000)
        },
        comun::hoy(),
    )
    .unwrap();

    assert_eq!(editado.id, original.id);
    assert_eq!(
        (editado.categoria_nombre.as_str(), editado.monto),
        ("Agua", 12_000)
    );
    let listado = costos::costos_listar(&conn, &FiltrosCostos::default()).unwrap();
    assert_eq!(listado.costos, vec![editado]);

    costos::costo_eliminar(&conn, original.id).unwrap();
    assert_eq!(
        costos::costos_listar(&conn, &FiltrosCostos::default())
            .unwrap()
            .total,
        0
    );
    assert_eq!(
        costos::costo_eliminar(&conn, original.id)
            .unwrap_err()
            .code(),
        "no_encontrado"
    );
}

#[test]
fn editar_un_costo_que_no_existe_se_rechaza() {
    let conn = comun::base();
    let luz = categoria(&conn, "Luz");

    let err = costos::costo_guardar(
        &conn,
        &CostoInput {
            id: Some(999),
            ..costo("2026-03-01", luz, 1_000)
        },
        comun::hoy(),
    )
    .unwrap_err();

    assert_eq!(err.code(), "no_encontrado");
}

// ---------- Ciclo de vida de las categorías ----------

#[test]
fn una_categoria_creada_se_puede_renombrar() {
    let conn = comun::base();
    let creada = costos::categoria_guardar(&conn, None, "Mantencion").unwrap();

    let renombrada = costos::categoria_guardar(&conn, Some(creada.id), "Mantención").unwrap();

    assert_eq!(
        (renombrada.id, renombrada.nombre.as_str()),
        (creada.id, "Mantención")
    );
}

#[test]
fn no_se_crean_categorias_sin_nombre_ni_con_un_nombre_repetido() {
    let conn = comun::base();
    costos::categoria_guardar(&conn, None, "Arriendo").unwrap();

    for nombre in ["   ", "arriendo", "LUZ"] {
        let err = costos::categoria_guardar(&conn, None, nombre).unwrap_err();
        assert_eq!(
            (err.code(), err.campo()),
            ("validacion", Some("nombre")),
            "{nombre:?}"
        );
    }
}

#[test]
fn una_categoria_sin_costos_se_elimina() {
    let conn = comun::base();
    let creada = costos::categoria_guardar(&conn, None, "Imprevisto").unwrap();
    assert!(!creada.en_uso);

    costos::categoria_eliminar(&conn, creada.id).unwrap();

    assert!(costos::categorias_listar(&conn)
        .unwrap()
        .iter()
        .all(|c| c.id != creada.id));
}

#[test]
fn una_categoria_con_costos_no_se_elimina_pero_se_desactiva_y_conserva_sus_costos() {
    let conn = comun::base();
    let creada = costos::categoria_guardar(&conn, None, "Imprevisto").unwrap();
    costos::costo_guardar(&conn, &costo("2026-03-01", creada.id, 5_000), comun::hoy()).unwrap();

    let err = costos::categoria_eliminar(&conn, creada.id).unwrap_err();
    assert_eq!(err.code(), "conflicto");

    let desactivada = costos::categoria_set_activa(&conn, creada.id, false).unwrap();
    assert!(desactivada.en_uso && !desactivada.activa);
    assert_eq!(
        costos::costos_listar(&conn, &FiltrosCostos::default())
            .unwrap()
            .total,
        5_000
    );

    let reactivada = costos::categoria_set_activa(&conn, creada.id, true).unwrap();
    assert!(reactivada.activa);
}

#[test]
fn las_categorias_fijas_no_se_renombran_ni_eliminan_pero_se_desactivan() {
    let conn = comun::base();
    let luz = categoria(&conn, "Luz");

    let err = costos::categoria_guardar(&conn, Some(luz), "Electricidad").unwrap_err();
    assert_eq!(err.code(), "conflicto");
    let err = costos::categoria_eliminar(&conn, luz).unwrap_err();
    assert_eq!(err.code(), "conflicto");

    let desactivada = costos::categoria_set_activa(&conn, luz, false).unwrap();
    assert!(desactivada.fija && !desactivada.activa);
    assert_eq!(desactivada.nombre, "Luz");
}

#[test]
fn una_categoria_desactivada_no_se_acepta_en_un_costo_nuevo_pero_se_conserva_al_editar() {
    let conn = comun::base();
    let agua = categoria(&conn, "Agua");
    let existente =
        costos::costo_guardar(&conn, &costo("2026-03-01", agua, 9_000), comun::hoy()).unwrap();
    costos::categoria_set_activa(&conn, agua, false).unwrap();

    let err =
        costos::costo_guardar(&conn, &costo("2026-03-02", agua, 9_000), comun::hoy()).unwrap_err();
    assert_eq!(
        (err.code(), err.campo()),
        ("validacion", Some("categoria_id"))
    );

    let editado = costos::costo_guardar(
        &conn,
        &CostoInput {
            id: Some(existente.id),
            ..costo("2026-03-01", agua, 9_500)
        },
        comun::hoy(),
    )
    .unwrap();
    assert_eq!((editado.categoria_id, editado.monto), (agua, 9_500));
}

#[test]
fn un_costo_con_una_categoria_inexistente_se_rechaza() {
    let conn = comun::base();

    let err =
        costos::costo_guardar(&conn, &costo("2026-03-01", 999, 1_000), comun::hoy()).unwrap_err();

    assert_eq!(
        (err.code(), err.campo()),
        ("validacion", Some("categoria_id"))
    );
}

//! Ventas: registrar, editar, listar y eliminar (RF-10, RF-11, RF-14, RN-01–03,
//! RN-44, D-13).

mod comun;

use comun::{f, hoy};
use mundoazul_lib::domain::vigencia::VigenciaInput;
use mundoazul_lib::services::servicios;
use mundoazul_lib::services::ventas::{self, FiltrosVentas, ItemInput, VentaInput};

fn item(servicio_id: i64, cantidad: i64) -> ItemInput {
    ItemInput {
        servicio_id,
        cantidad,
        ..Default::default()
    }
}

fn nueva(fecha: &str, items: Vec<ItemInput>) -> VentaInput {
    VentaInput {
        id: None,
        fecha: f(fecha),
        nota: None,
        items,
        ..Default::default()
    }
}

#[test]
fn una_venta_guardada_toma_el_precio_vigente_a_su_fecha_y_deriva_sus_montos() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-01-01", 250000);
    comun::agregar_precio(&conn, bautizo, "2026-03-10", 45000);

    let id = ventas::venta_guardar(
        &mut conn,
        VentaInput {
            nota: Some("Familia del hotel".into()),
            ..nueva("2026-03-05", vec![item(bautizo, 3), item(curso, 1)])
        },
        hoy(),
    )
    .unwrap();

    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!(venta.fecha, f("2026-03-05"));
    assert_eq!(venta.nota.as_deref(), Some("Familia del hotel"));
    let precios: Vec<(i64, i64, i64)> = venta
        .items
        .iter()
        .map(|i| (i.servicio_id, i.cantidad, i.precio_unitario))
        .collect();
    assert_eq!(precios, vec![(bautizo, 3, 40000), (curso, 1, 250000)]);
    assert_eq!(venta.items[0].servicio_nombre, "Bautizo");
    // 3 × 40.000 + 1 × 250.000, sin descuento ni abonos.
    assert_eq!(venta.montos.bruto, 370000);
    assert_eq!(venta.montos.descuento, 0);
    assert_eq!(venta.montos.neto, 370000);
    assert_eq!(venta.montos.abonos, 0);
    assert_eq!(venta.montos.ingreso, 370000);
}

fn todas() -> FiltrosVentas {
    FiltrosVentas::default()
}

#[test]
fn el_listado_filtra_por_rango_de_fechas_y_muestra_los_montos_derivados() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let antes = comun::vender(&mut conn, bautizo, 1, "2026-02-28");
    let dentro_1 = comun::vender(&mut conn, bautizo, 2, "2026-03-01");
    let dentro_2 = comun::vender(&mut conn, bautizo, 3, "2026-03-10");
    let despues = comun::vender(&mut conn, bautizo, 1, "2026-03-11");

    let lista = ventas::ventas_listar(
        &conn,
        &FiltrosVentas {
            desde: Some(f("2026-03-01")),
            hasta: Some(f("2026-03-10")),
            ..todas()
        },
    )
    .unwrap();

    // Más recientes primero.
    let resumen: Vec<(i64, i64)> = lista.iter().map(|v| (v.id, v.montos.neto)).collect();
    assert_eq!(resumen, vec![(dentro_2, 120000), (dentro_1, 80000)]);
    assert_eq!(lista[0].items[0].servicio_nombre, "Bautizo");

    let sin_filtro = ventas::ventas_listar(&conn, &todas()).unwrap();
    let ids: Vec<i64> = sin_filtro.iter().map(|v| v.id).collect();
    assert_eq!(ids, vec![despues, dentro_2, dentro_1, antes]);
}

#[test]
fn el_listado_filtra_por_servicio_y_muestra_la_venta_completa() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-01-01", 250000);
    let solo_bautizo = comun::vender(&mut conn, bautizo, 2, "2026-03-01");
    let mixta = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-02", vec![item(bautizo, 1), item(curso, 2)]),
        hoy(),
    )
    .unwrap();

    let con_curso = ventas::ventas_listar(
        &conn,
        &FiltrosVentas {
            servicio_id: Some(curso),
            ..todas()
        },
    )
    .unwrap();
    assert_eq!(con_curso.len(), 1);
    assert_eq!(con_curso[0].id, mixta);
    // La venta trae también sus otros ítems: 40.000 + 2 × 250.000.
    assert_eq!(con_curso[0].items.len(), 2);
    assert_eq!(con_curso[0].montos.bruto, 540000);

    let con_bautizo = ventas::ventas_listar(
        &conn,
        &FiltrosVentas {
            servicio_id: Some(bautizo),
            ..todas()
        },
    )
    .unwrap();
    let ids: Vec<i64> = con_bautizo.iter().map(|v| v.id).collect();
    assert_eq!(ids, vec![mixta, solo_bautizo]);
}

#[test]
fn una_venta_con_un_servicio_sin_precio_vigente_se_rechaza_sin_dejar_nada_guardado() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    // El curso solo tiene precio desde abril.
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-04-01", 250000);

    let err = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 2), item(curso, 1)]),
        hoy(),
    )
    .unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("servicio_id"));
    assert!(err.to_string().contains("Curso Open Water"), "{err}");
    assert!(ventas::ventas_listar(&conn, &todas()).unwrap().is_empty());
}

#[test]
fn una_venta_con_fecha_posterior_a_hoy_se_rechaza_y_la_de_hoy_se_acepta() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);

    let err = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-16", vec![item(bautizo, 1)]),
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("fecha"));

    ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-15", vec![item(bautizo, 1)]),
        hoy(),
    )
    .unwrap();
    assert_eq!(ventas::ventas_listar(&conn, &todas()).unwrap().len(), 1);
}

#[test]
fn una_venta_con_dos_items_del_mismo_servicio_se_rechaza() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);

    let err = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 2), item(bautizo, 1)]),
        hoy(),
    )
    .unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("items"));
    assert!(err.to_string().contains("Bautizo"), "{err}");
    assert!(ventas::ventas_listar(&conn, &todas()).unwrap().is_empty());
}

#[test]
fn una_venta_necesita_al_menos_un_item_y_cada_item_al_menos_una_persona() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);

    let sin_items =
        ventas::venta_guardar(&mut conn, nueva("2026-03-05", vec![]), hoy()).unwrap_err();
    assert_eq!(sin_items.code(), "validacion");
    assert_eq!(sin_items.campo(), Some("items"));

    let sin_personas = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 0)]),
        hoy(),
    )
    .unwrap_err();
    assert_eq!(sin_personas.code(), "validacion");
    assert_eq!(sin_personas.campo(), Some("cantidad"));

    assert!(ventas::ventas_listar(&conn, &todas()).unwrap().is_empty());
}

#[test]
fn una_venta_nueva_no_acepta_un_servicio_desactivado() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    servicios::servicio_set_activo(&conn, bautizo, false).unwrap();

    let err = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 1)]),
        hoy(),
    )
    .unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("servicio_id"));
    assert!(err.to_string().contains("Bautizo"), "{err}");
}

fn editar(id: i64, fecha: &str, items: Vec<ItemInput>) -> VentaInput {
    VentaInput {
        id: Some(id),
        ..nueva(fecha, items)
    }
}

fn precios(conn: &rusqlite::Connection, id: i64) -> Vec<(i64, i64)> {
    ventas::venta_obtener(conn, id)
        .unwrap()
        .items
        .iter()
        .map(|i| (i.servicio_id, i.precio_unitario))
        .collect()
}

#[test]
fn cambiar_el_precio_del_catalogo_no_altera_una_venta_ya_guardada() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let precio = servicios::precios_listar(&conn, bautizo).unwrap()[0].id;
    let id = comun::vender(&mut conn, bautizo, 2, "2026-03-05");

    // Se corrige la vigencia que se usó y se agrega otra que también la cubre.
    servicios::precio_guardar(
        &conn,
        bautizo,
        VigenciaInput {
            id: Some(precio),
            vigente_desde: f("2026-01-01"),
            valor: 42000,
        },
    )
    .unwrap();
    comun::agregar_precio(&conn, bautizo, "2026-03-01", 50000);

    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!(venta.items[0].precio_unitario, 40000);
    assert_eq!(venta.montos.bruto, 80000);
}

#[test]
fn al_editar_sin_cambiar_la_fecha_un_item_que_conserva_su_servicio_conserva_su_precio() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-01-01", 250000);
    let snorkel = comun::servicio_con_precio(&conn, "Snorkel", "2026-01-01", 15000);
    let id = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 2), item(curso, 1)]),
        hoy(),
    )
    .unwrap();
    // Después de guardar, el catálogo sube todos los precios desde la misma fecha.
    comun::agregar_precio(&conn, bautizo, "2026-03-05", 45000);
    comun::agregar_precio(&conn, curso, "2026-03-05", 280000);
    comun::agregar_precio(&conn, snorkel, "2026-03-05", 18000);

    // El bautizo conserva su servicio (con otra cantidad); el ítem del curso
    // pasa a ser snorkel, un servicio nuevo en la venta.
    ventas::venta_guardar(
        &mut conn,
        editar(id, "2026-03-05", vec![item(bautizo, 3), item(snorkel, 1)]),
        hoy(),
    )
    .unwrap();

    assert_eq!(precios(&conn, id), vec![(bautizo, 40000), (snorkel, 18000)]);
    let venta = ventas::venta_obtener(&conn, id).unwrap();
    assert_eq!(venta.montos.bruto, 138000);
}

#[test]
fn al_cambiar_la_fecha_todos_los_items_toman_el_precio_vigente_a_la_nueva_fecha() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-01-01", 250000);
    comun::agregar_precio(&conn, bautizo, "2026-03-10", 45000);
    comun::agregar_precio(&conn, curso, "2026-03-10", 280000);
    let id = ventas::venta_guardar(
        &mut conn,
        nueva("2026-03-05", vec![item(bautizo, 2), item(curso, 1)]),
        hoy(),
    )
    .unwrap();
    let cambio = editar(id, "2026-03-12", vec![item(bautizo, 2), item(curso, 1)]);

    // El resumen previo avisa que los precios cambian por la fecha.
    let previa = ventas::venta_calcular(&conn, &cambio, hoy()).unwrap();
    assert!(previa.precios_por_cambio_de_fecha);
    assert_eq!(previa.montos.bruto, 370000);

    ventas::venta_guardar(&mut conn, cambio, hoy()).unwrap();
    assert_eq!(precios(&conn, id), vec![(bautizo, 45000), (curso, 280000)]);
    assert_eq!(
        ventas::venta_obtener(&conn, id).unwrap().fecha,
        f("2026-03-12")
    );
}

#[test]
fn el_resumen_previo_calcula_sin_guardar_y_sin_aviso_en_una_venta_nueva() {
    let conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    comun::agregar_precio(&conn, bautizo, "2026-03-10", 45000);

    // Cambiar la fecha antes de guardar recalcula el precio.
    let marzo_5 =
        ventas::venta_calcular(&conn, &nueva("2026-03-05", vec![item(bautizo, 2)]), hoy()).unwrap();
    let marzo_12 =
        ventas::venta_calcular(&conn, &nueva("2026-03-12", vec![item(bautizo, 2)]), hoy()).unwrap();

    assert_eq!(marzo_5.items[0].precio_unitario, 40000);
    assert_eq!(marzo_5.montos.ingreso, 80000);
    assert_eq!(marzo_12.items[0].precio_unitario, 45000);
    assert!(!marzo_12.precios_por_cambio_de_fecha);
    assert!(ventas::ventas_listar(&conn, &todas()).unwrap().is_empty());
    // El resumen aplica las mismas reglas que guardar.
    let futura = ventas::venta_calcular(&conn, &nueva("2026-03-20", vec![item(bautizo, 1)]), hoy())
        .unwrap_err();
    assert_eq!(futura.campo(), Some("fecha"));
}

#[test]
fn editar_una_venta_vuelve_a_validar_todo_y_un_rechazo_la_deja_como_estaba() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-04-01", 250000);
    let id = comun::vender(&mut conn, bautizo, 2, "2026-03-05");
    let antes = ventas::venta_obtener(&conn, id).unwrap();

    let rechazos = [
        editar(id, "2026-03-16", vec![item(bautizo, 2)]),
        editar(id, "2026-03-05", vec![item(bautizo, 2), item(bautizo, 1)]),
        editar(id, "2026-03-05", vec![item(bautizo, 0)]),
        editar(id, "2026-03-05", vec![]),
        // El curso aún no tiene precio el 05-03: el bautizo, que sí, no se toca.
        editar(id, "2026-03-05", vec![item(bautizo, 4), item(curso, 1)]),
    ];
    for input in rechazos {
        let err = ventas::venta_guardar(&mut conn, input, hoy()).unwrap_err();
        assert_eq!(err.code(), "validacion", "{err}");
    }

    assert_eq!(ventas::venta_obtener(&conn, id).unwrap(), antes);
}

#[test]
fn una_venta_con_un_servicio_que_despues_se_desactivo_se_edita_conservandolo() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let curso = comun::servicio_con_precio(&conn, "Curso Open Water", "2026-01-01", 250000);
    let id = comun::vender(&mut conn, bautizo, 2, "2026-03-05");
    servicios::servicio_set_activo(&conn, bautizo, false).unwrap();

    ventas::venta_guardar(
        &mut conn,
        VentaInput {
            nota: Some("Se suma un curso".into()),
            ..editar(id, "2026-03-05", vec![item(bautizo, 3), item(curso, 1)])
        },
        hoy(),
    )
    .unwrap();

    assert_eq!(precios(&conn, id), vec![(bautizo, 40000), (curso, 250000)]);
    // También si cambia la fecha: el servicio sigue siendo de la venta.
    ventas::venta_guardar(
        &mut conn,
        editar(id, "2026-03-06", vec![item(bautizo, 3)]),
        hoy(),
    )
    .unwrap();
    assert_eq!(precios(&conn, id), vec![(bautizo, 40000)]);
}

#[test]
fn una_venta_eliminada_desaparece_con_sus_items() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let queda = comun::vender(&mut conn, bautizo, 1, "2026-03-04");
    let borrada = comun::vender(&mut conn, bautizo, 2, "2026-03-05");

    ventas::venta_eliminar(&conn, borrada).unwrap();

    let ids: Vec<i64> = ventas::ventas_listar(&conn, &todas())
        .unwrap()
        .iter()
        .map(|v| v.id)
        .collect();
    assert_eq!(ids, vec![queda]);
    assert_eq!(
        ventas::venta_obtener(&conn, borrada).unwrap_err().code(),
        "no_encontrado"
    );
    assert_eq!(
        ventas::venta_eliminar(&conn, borrada).unwrap_err().code(),
        "no_encontrado"
    );
    // Sin ítems colgando, el servicio se puede eliminar al no quedar ventas.
    ventas::venta_eliminar(&conn, queda).unwrap();
    servicios::servicio_eliminar(&mut conn, bautizo).unwrap();
}

#[test]
fn editar_una_venta_que_ya_no_existe_se_rechaza() {
    let mut conn = comun::base();
    let bautizo = comun::servicio_con_precio(&conn, "Bautizo", "2026-01-01", 40000);
    let err = ventas::venta_guardar(
        &mut conn,
        editar(99, "2026-03-05", vec![item(bautizo, 1)]),
        hoy(),
    )
    .unwrap_err();
    assert_eq!(err.code(), "no_encontrado");
}

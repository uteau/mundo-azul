//! Datos iniciales: se cargan con las funciones de servicio, en una
//! transacción, solo al crear la base (D-14, requerimientos D-20).

mod comun;

use comun::f;
use mundoazul_lib::db::{self, datos_iniciales};
use mundoazul_lib::services::{costos, otros_ingresos, personal, servicios, ventas};

const EJEMPLO: &str = include_str!("../datos/datos-iniciales.ejemplo.json");

fn nombres_de_servicios(conn: &rusqlite::Connection) -> Vec<String> {
    servicios::servicios_listar(conn, true, comun::hoy())
        .unwrap()
        .into_iter()
        .map(|s| s.nombre)
        .collect()
}

#[test]
fn el_ejemplo_carga_servicios_con_sus_precios_y_comisiones_por_vigencia() {
    let mut conn = comun::base();

    datos_iniciales::cargar(&mut conn, EJEMPLO).unwrap();

    let lista = servicios::servicios_listar(&conn, false, comun::hoy()).unwrap();
    let inmersion = lista
        .iter()
        .find(|s| s.nombre == "Inmersión guiada de ejemplo")
        .expect("servicio del ejemplo");
    assert_eq!(lista.len(), 3);
    assert_eq!(
        servicios::precio_vigente(&conn, inmersion.id, f("2026-02-15")).unwrap(),
        30000
    );
    assert_eq!(
        servicios::precio_vigente(&conn, inmersion.id, f("2026-03-10")).unwrap(),
        32000
    );
    assert_eq!(
        servicios::comision_vigente(&conn, inmersion.id, f("2026-03-10")).unwrap(),
        6000
    );
}

#[test]
fn el_ejemplo_carga_el_personal_con_su_duena_y_sueldos() {
    let mut conn = comun::base();

    datos_iniciales::cargar(&mut conn, EJEMPLO).unwrap();

    let gente = personal::personal_listar(&conn, None, false, comun::hoy()).unwrap();
    assert_eq!(gente.len(), 4);
    let duenos: Vec<_> = gente.iter().filter(|p| p.es_dueno).collect();
    assert_eq!(duenos.len(), 1);
    assert_eq!(duenos[0].nombre, "Dueña Ficticia");
    let trabajadora = gente
        .iter()
        .find(|p| p.rol == personal::Rol::Trabajador)
        .unwrap();
    assert_eq!(trabajadora.sueldo_hoy, Some(25000));
}

#[test]
fn el_ejemplo_carga_categorias_y_motivos_junto_a_las_categorias_fijas() {
    let mut conn = comun::base();

    datos_iniciales::cargar(&mut conn, EJEMPLO).unwrap();

    let costo: Vec<String> = costos::categorias_listar(&conn)
        .unwrap()
        .into_iter()
        .map(|c| c.nombre)
        .collect();
    for nombre in [
        "Luz",
        "Agua",
        "Bencina",
        "Arriendo de ejemplo",
        "Mantención de ejemplo",
    ] {
        assert!(costo.contains(&nombre.to_string()), "falta {nombre}");
    }
    let otros: Vec<String> = otros_ingresos::categorias_listar(&conn)
        .unwrap()
        .into_iter()
        .map(|c| c.nombre)
        .collect();
    assert_eq!(otros, vec!["Arriendo de equipo de ejemplo"]);
    let motivos = ventas::motivos_listar(&conn).unwrap();
    assert_eq!(motivos.len(), 2);
}

#[test]
fn con_los_datos_del_ejemplo_se_puede_registrar_un_dia() {
    let mut conn = comun::base();
    datos_iniciales::cargar(&mut conn, EJEMPLO).unwrap();
    let bautizo = servicios::servicios_listar(&conn, false, comun::hoy())
        .unwrap()
        .into_iter()
        .find(|s| s.nombre == "Bautizo de ejemplo")
        .unwrap()
        .id;
    let gente = personal::personal_listar(&conn, None, false, comun::hoy()).unwrap();
    let duena = gente.iter().find(|p| p.es_dueno).unwrap().id;
    let trabajadora = gente
        .iter()
        .find(|p| p.rol == personal::Rol::Trabajador)
        .unwrap()
        .id;

    comun::vender(&mut conn, bautizo, 2, "2026-03-10");
    comun::asignar(&mut conn, duena, bautizo, 2, "2026-03-10");
    comun::registrar_dia_trabajado(&mut conn, trabajadora, "2026-03-10");

    let dia = mundoazul_lib::services::dia::dia_obtener(&conn, f("2026-03-10")).unwrap();
    assert!(dia.cuadre.iter().all(|c| c.diferencia == 0));
    assert_eq!(dia.dias_trabajados[0].monto, 25000);
}

// Un archivo inválido no deja nada cargado.

fn error_al_cargar(json: &str) -> (mundoazul_lib::AppError, rusqlite::Connection) {
    let mut conn = comun::base();
    let err = datos_iniciales::cargar(&mut conn, json).unwrap_err();
    (err, conn)
}

#[test]
fn un_servicio_sin_precio_se_rechaza_nombrando_el_servicio_y_sin_cargar_nada() {
    let json = r#"{
        "servicios": [
            { "nombre": "Con precio", "precios": [{ "vigente_desde": "2026-01-01", "valor": 1000 }] },
            { "nombre": "Snorkel", "precios": [] }
        ],
        "motivos_descuento": ["Promoción"]
    }"#;

    let (err, conn) = error_al_cargar(json);

    assert_eq!(err.code(), "validacion");
    assert!(err.to_string().contains("Snorkel"), "{err}");
    assert!(err.to_string().contains("precio"), "{err}");
    assert!(nombres_de_servicios(&conn).is_empty());
    assert!(ventas::motivos_listar(&conn).unwrap().is_empty());
}

#[test]
fn dos_duenos_se_rechazan_sin_cargar_a_nadie() {
    let json = r#"{
        "personal": [
            { "nombre": "Ana", "rol": "guia", "es_dueno": true },
            { "nombre": "Beto", "rol": "guia", "es_dueno": true }
        ]
    }"#;

    let (err, conn) = error_al_cargar(json);

    assert_eq!(err.code(), "validacion");
    assert!(err.to_string().contains("Beto"), "{err}");
    assert!(err.to_string().contains("dueño"), "{err}");
    assert!(personal::personal_listar(&conn, None, true, comun::hoy())
        .unwrap()
        .is_empty());
}

#[test]
fn un_sueldo_para_un_guia_se_rechaza_con_las_reglas_del_servicio() {
    let json = r#"{
        "personal": [
            { "nombre": "Carla", "rol": "guia",
              "sueldos": [{ "vigente_desde": "2026-01-01", "valor": 20000 }] }
        ]
    }"#;

    let (err, conn) = error_al_cargar(json);

    assert_eq!(err.code(), "validacion");
    assert!(err.to_string().contains("Carla"), "{err}");
    assert!(personal::personal_listar(&conn, None, true, comun::hoy())
        .unwrap()
        .is_empty());
}

#[test]
fn un_archivo_mal_escrito_da_un_error_legible() {
    let (err, _) = error_al_cargar(r#"{ "servicios": [ { "nombre": "X", "precio": 5 } ] }"#);

    assert_eq!(err.code(), "validacion");
    assert!(err.to_string().contains("datos iniciales"), "{err}");
    assert!(err.to_string().contains("precio"), "{err}");
}

// Solo al crear la base.

#[test]
fn al_crear_la_base_se_cargan_los_datos_iniciales() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("mundoazul.sqlite");

    let conn = db::abrir_con_datos_iniciales(&ruta, EJEMPLO).unwrap();

    assert_eq!(nombres_de_servicios(&conn).len(), 3);
}

#[test]
fn una_base_existente_nunca_vuelve_a_cargar_los_datos_iniciales() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("mundoazul.sqlite");
    {
        let conn = db::abrir_con_datos_iniciales(&ruta, EJEMPLO).unwrap();
        // El administrador elimina un servicio del ejemplo y renombra otro.
        let lista = servicios::servicios_listar(&conn, true, comun::hoy()).unwrap();
        let mut conn = conn;
        servicios::servicio_eliminar(&mut conn, lista[0].id).unwrap();
        servicios::servicio_guardar(
            &conn,
            servicios::ServicioInput {
                id: Some(lista[1].id),
                nombre: "Renombrado".into(),
            },
        )
        .unwrap();
    }

    let conn = db::abrir_con_datos_iniciales(&ruta, EJEMPLO).unwrap();

    let mut nombres = nombres_de_servicios(&conn);
    nombres.sort();
    assert_eq!(nombres.len(), 2);
    assert!(nombres.contains(&"Renombrado".to_string()));
}

#[test]
fn si_la_carga_se_corto_tras_las_migraciones_la_siguiente_apertura_la_completa() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("mundoazul.sqlite");
    // Lo que queda si el proceso muere entre las migraciones y la carga.
    drop(db::abrir(&ruta).unwrap());

    let conn = db::abrir_con_datos_iniciales(&ruta, EJEMPLO).unwrap();

    assert_eq!(nombres_de_servicios(&conn).len(), 3);
}

#[test]
fn una_base_con_registros_sin_la_marca_de_carga_no_recibe_los_datos_iniciales() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("mundoazul.sqlite");
    {
        let conn = db::abrir(&ruta).unwrap();
        servicios::servicio_guardar(
            &conn,
            servicios::ServicioInput {
                id: None,
                nombre: "Propio".into(),
            },
        )
        .unwrap();
    }

    let conn = db::abrir_con_datos_iniciales(&ruta, EJEMPLO).unwrap();

    assert_eq!(nombres_de_servicios(&conn), ["Propio"]);
}

#[test]
fn una_base_que_ya_cargo_sus_datos_iniciales_no_los_vuelve_a_cargar_aunque_quede_vacia() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("mundoazul.sqlite");
    // Unos datos iniciales vacíos dejan la base sin registros, pero cargada.
    drop(db::abrir_con_datos_iniciales(&ruta, "{}").unwrap());

    let conn = db::abrir_con_datos_iniciales(&ruta, EJEMPLO).unwrap();

    assert!(nombres_de_servicios(&conn).is_empty());
}

#[test]
fn con_datos_iniciales_invalidos_no_queda_una_base_a_medias() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("mundoazul.sqlite");
    let invalido = r#"{ "servicios": [ { "nombre": "Snorkel", "precios": [] } ] }"#;

    let err = db::abrir_con_datos_iniciales(&ruta, invalido).unwrap_err();

    assert!(err.to_string().contains("Snorkel"), "{err}");
    let quedan: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
    assert!(quedan.is_empty(), "quedaron archivos: {quedan:?}");
    // Al corregir el archivo, el siguiente inicio crea la base y la carga.
    let conn = db::abrir_con_datos_iniciales(&ruta, EJEMPLO).unwrap();
    assert_eq!(nombres_de_servicios(&conn).len(), 3);
}

#[test]
fn los_datos_iniciales_embebidos_en_esta_compilacion_son_validos() {
    // En desarrollo es el ejemplo; con el archivo real presente, esta prueba
    // lo valida antes de generar el instalador.
    let mut conn = comun::base();

    datos_iniciales::cargar(&mut conn, datos_iniciales::EMBEBIDOS).unwrap();

    assert!(!nombres_de_servicios(&conn).is_empty());
}

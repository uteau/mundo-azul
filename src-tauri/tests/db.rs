//! Base de datos: migraciones versionadas y apertura del archivo (RNF-08, RNF-10).

mod comun;

use mundoazul_lib::db;

#[test]
fn las_migraciones_son_validas_y_se_aplican_sobre_una_base_en_memoria() {
    db::MIGRACIONES.validate().expect("migraciones válidas");
    let conn = comun::base();
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fk, 1);
}

#[test]
fn al_abrir_por_primera_vez_crea_la_base_en_modo_wal_con_claves_foraneas() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("datos").join("mundoazul.sqlite");

    let conn = db::abrir(&ruta).expect("abrir base nueva");

    assert!(ruta.exists());
    let modo: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(modo, "wal");
    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fk, 1);
}

#[test]
fn reabrir_una_base_existente_conserva_sus_datos() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("mundoazul.sqlite");
    {
        let conn = db::abrir(&ruta).unwrap();
        conn.execute(
            "INSERT INTO configuracion (clave, valor) VALUES ('prueba', 'x')",
            [],
        )
        .unwrap();
    }

    let conn = db::abrir(&ruta).unwrap();

    let valor: String = conn
        .query_row(
            "SELECT valor FROM configuracion WHERE clave = 'prueba'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(valor, "x");
}

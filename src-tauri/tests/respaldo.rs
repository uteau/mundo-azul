//! Respaldo manual: configuración, copia fechada, rotación y estado.
//!
//! Cada prueba usa un directorio temporal como carpeta de respaldo.

mod comun;

use chrono::NaiveDateTime;
use mundoazul_lib::backup;
use mundoazul_lib::services::costos;

fn t(texto: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M:%S").expect("fecha y hora")
}

fn archivos(carpeta: &std::path::Path) -> Vec<String> {
    let mut nombres: Vec<String> = std::fs::read_dir(carpeta)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    nombres.sort();
    nombres
}

#[test]
fn respaldar_crea_una_copia_con_fecha_y_hora_en_el_nombre() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    backup::config_guardar(&conn, dir.path().to_str().unwrap(), 30).unwrap();

    let resultado = backup::ejecutar(&conn, t("2026-03-15 14:30:05")).unwrap();

    assert_eq!(archivos(dir.path()), ["mundoazul-20260315-143005.sqlite"]);
    assert_eq!(
        resultado.archivo,
        dir.path()
            .join("mundoazul-20260315-143005.sqlite")
            .to_string_lossy()
    );
    assert_eq!(resultado.fecha, t("2026-03-15 14:30:05"));

    // La copia es una base completa: trae las categorías fijas.
    let copia = mundoazul_lib::db::abrir(std::path::Path::new(&resultado.archivo)).unwrap();
    assert_eq!(costos::categorias_listar(&copia).unwrap().len(), 3);
}

#[test]
fn una_carpeta_inexistente_se_rechaza_sin_danar_la_base_ni_dejar_temporales() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    let inexistente = dir.path().join("OneDrive desconectado");
    backup::config_guardar(&conn, inexistente.to_str().unwrap(), 30).unwrap();

    let err = backup::ejecutar(&conn, t("2026-03-15 14:30:05")).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("carpeta"));
    assert!(
        archivos(dir.path()).is_empty(),
        "no debe quedar ningún archivo"
    );
    assert_eq!(costos::categorias_listar(&conn).unwrap().len(), 3);
}

#[test]
fn sin_carpeta_configurada_respaldar_se_rechaza() {
    let conn = comun::base();

    let err = backup::ejecutar(&conn, t("2026-03-15 14:30:05")).unwrap_err();

    assert_eq!(err.code(), "validacion");
    assert_eq!(err.campo(), Some("carpeta"));
}

#[test]
fn una_base_nueva_informa_que_no_hay_carpeta_ni_respaldos() {
    let conn = comun::base();

    let estado = backup::estado(&conn).unwrap();

    assert_eq!(estado.carpeta, None);
    assert_eq!(estado.ultimo_ok, None);
    assert_eq!(estado.ultimo_error, None);
}

#[test]
fn el_estado_registra_el_ultimo_exito_y_el_ultimo_fallo() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    let carpeta = dir.path().join("respaldos");
    std::fs::create_dir(&carpeta).unwrap();
    backup::config_guardar(&conn, carpeta.to_str().unwrap(), 30).unwrap();

    backup::ejecutar(&conn, t("2026-03-15 09:00:00")).unwrap();
    let estado = backup::estado(&conn).unwrap();
    assert_eq!(estado.carpeta.as_deref(), carpeta.to_str());
    assert_eq!(estado.ultimo_ok, Some(t("2026-03-15 09:00:00")));
    assert_eq!(estado.ultimo_error, None);

    // La carpeta desaparece (p. ej. la nube se desconectó): el fallo queda
    // registrado y el último éxito se conserva.
    std::fs::remove_dir_all(&carpeta).unwrap();
    let err = backup::ejecutar(&conn, t("2026-03-15 18:00:00")).unwrap_err();
    let estado = backup::estado(&conn).unwrap();
    assert_eq!(estado.ultimo_ok, Some(t("2026-03-15 09:00:00")));
    let fallo = estado.ultimo_error.expect("fallo registrado");
    assert_eq!(fallo.fecha, t("2026-03-15 18:00:00"));
    assert_eq!(fallo.mensaje, err.to_string());

    // Un respaldo exitoso posterior limpia el aviso.
    std::fs::create_dir(&carpeta).unwrap();
    backup::ejecutar(&conn, t("2026-03-16 09:00:00")).unwrap();
    let estado = backup::estado(&conn).unwrap();
    assert_eq!(estado.ultimo_ok, Some(t("2026-03-16 09:00:00")));
    assert_eq!(estado.ultimo_error, None);
}

#[test]
fn la_configuracion_parte_sin_carpeta_y_con_30_versiones() {
    let conn = comun::base();

    let config = backup::config_obtener(&conn).unwrap();

    assert_eq!(config.carpeta, None);
    assert_eq!(config.max_versiones, 30);
}

#[test]
fn la_configuracion_guardada_se_puede_leer() {
    let conn = comun::base();

    backup::config_guardar(&conn, r"C:\Users\admin\OneDrive\Mundo Azul", 10).unwrap();

    let config = backup::config_obtener(&conn).unwrap();
    assert_eq!(
        config.carpeta.as_deref(),
        Some(r"C:\Users\admin\OneDrive\Mundo Azul")
    );
    assert_eq!(config.max_versiones, 10);
}

#[test]
fn la_configuracion_exige_carpeta_y_al_menos_una_version() {
    let conn = comun::base();

    let err = backup::config_guardar(&conn, "  ", 30).unwrap_err();
    assert_eq!(err.campo(), Some("carpeta"));

    let err = backup::config_guardar(&conn, r"C:\respaldos", 0).unwrap_err();
    assert_eq!(err.campo(), Some("max_versiones"));

    assert_eq!(backup::config_obtener(&conn).unwrap().carpeta, None);
}

#[test]
fn la_rotacion_conserva_exactamente_las_n_versiones_mas_recientes() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    backup::config_guardar(&conn, dir.path().to_str().unwrap(), 3).unwrap();
    // Un archivo ajeno en la carpeta no se toca.
    std::fs::write(dir.path().join("notas.txt"), "no borrar").unwrap();

    for hora in ["08", "09", "10", "11", "12"] {
        backup::ejecutar(&conn, t(&format!("2026-03-15 {hora}:00:00"))).unwrap();
    }

    assert_eq!(
        archivos(dir.path()),
        [
            "mundoazul-20260315-100000.sqlite",
            "mundoazul-20260315-110000.sqlite",
            "mundoazul-20260315-120000.sqlite",
            "notas.txt",
        ]
    );
}

#[test]
fn un_temporal_de_un_respaldo_cortado_se_limpia_en_el_siguiente_respaldo() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    backup::config_guardar(&conn, dir.path().to_str().unwrap(), 30).unwrap();
    // Lo que deja un respaldo al cerrar cortado por el tiempo límite.
    std::fs::write(
        dir.path().join("mundoazul-20260314-180000.sqlite.tmp"),
        "a medias",
    )
    .unwrap();
    // Un archivo ajeno con extensión .tmp no se toca.
    std::fs::write(dir.path().join("otro.tmp"), "no borrar").unwrap();

    backup::ejecutar(&conn, t("2026-03-15 09:00:00")).unwrap();

    assert_eq!(
        archivos(dir.path()),
        ["mundoazul-20260315-090000.sqlite", "otro.tmp"]
    );
}

#[test]
fn si_la_rotacion_falla_el_respaldo_creado_cuenta_como_exito_y_trae_un_aviso() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    backup::config_guardar(&conn, dir.path().to_str().unwrap(), 1).unwrap();
    // Una versión vieja que no se puede borrar (una carpeta con nombre de respaldo).
    std::fs::create_dir(dir.path().join("mundoazul-20260101-000000.sqlite")).unwrap();

    let resultado = backup::ejecutar(&conn, t("2026-03-15 09:00:00")).unwrap();

    assert_eq!(
        resultado.archivo,
        dir.path()
            .join("mundoazul-20260315-090000.sqlite")
            .to_string_lossy()
    );
    assert!(std::path::Path::new(&resultado.archivo).is_file());
    let aviso = resultado.aviso.expect("aviso de la rotación");
    assert!(aviso.contains("versiones antiguas"), "{aviso}");
    let estado = backup::estado(&conn).unwrap();
    assert_eq!(estado.ultimo_ok, Some(t("2026-03-15 09:00:00")));
    assert_eq!(estado.ultimo_error, None);
}

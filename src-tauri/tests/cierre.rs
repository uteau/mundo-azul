//! Respaldo al cerrar: sin reentrada, tiempo límite y registro del resultado.
//!
//! La ventana (evento de cierre y overlay) se verifica a mano; aquí se prueba
//! la lógica que la ventana solo invoca.

mod comun;

use std::time::{Duration, Instant};

use chrono::NaiveDateTime;
use mundoazul_lib::backup;
use mundoazul_lib::backup::cierre::{
    con_tiempo_limite, marcar_inicio, respaldar_al_cerrar, AccionCierre, GuardiaCierre,
};

fn t(texto: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(texto, "%Y-%m-%d %H:%M:%S").expect("fecha y hora")
}

#[test]
fn el_primer_pedido_de_cierre_inicia_el_respaldo_y_los_siguientes_esperan() {
    let guardia = GuardiaCierre::default();

    assert_eq!(guardia.al_pedir_cierre(), AccionCierre::Respaldar);
    assert_eq!(guardia.al_pedir_cierre(), AccionCierre::Esperar);
    assert_eq!(guardia.al_pedir_cierre(), AccionCierre::Esperar);
}

#[test]
fn terminado_el_respaldo_el_cierre_se_deja_pasar() {
    let guardia = GuardiaCierre::default();
    guardia.al_pedir_cierre();

    guardia.respaldo_terminado();

    assert_eq!(guardia.al_pedir_cierre(), AccionCierre::Cerrar);
}

#[test]
fn una_tarea_que_termina_a_tiempo_entrega_su_resultado() {
    let resultado = con_tiempo_limite(Duration::from_secs(5), || 42);

    assert_eq!(resultado, Some(42));
}

#[test]
fn al_vencer_el_tiempo_limite_se_deja_de_esperar_la_tarea() {
    let inicio = Instant::now();

    let resultado = con_tiempo_limite(Duration::from_millis(50), || {
        std::thread::sleep(Duration::from_secs(5));
        42
    });

    assert_eq!(resultado, None);
    assert!(
        inicio.elapsed() < Duration::from_secs(2),
        "no esperó a la tarea"
    );
}

#[test]
fn una_tarea_que_entra_en_panico_no_impide_cerrar() {
    let resultado: Option<()> = con_tiempo_limite(Duration::from_secs(5), || panic!("falla"));

    assert_eq!(resultado, None);
}

#[test]
fn con_una_carpeta_valida_cerrar_crea_un_respaldo_y_no_deja_aviso() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    backup::config_guardar(&conn, dir.path().to_str().unwrap(), 30).unwrap();

    respaldar_al_cerrar(&conn, t("2026-03-15 19:00:00")).unwrap();

    assert!(dir
        .path()
        .join("mundoazul-20260315-190000.sqlite")
        .is_file());
    let estado = backup::estado(&conn).unwrap();
    assert_eq!(estado.ultimo_ok, Some(t("2026-03-15 19:00:00")));
    assert_eq!(estado.ultimo_error, None);
}

#[test]
fn con_una_carpeta_inexistente_cerrar_registra_el_error_para_la_proxima_apertura() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    let inexistente = dir.path().join("OneDrive desconectado");
    backup::config_guardar(&conn, inexistente.to_str().unwrap(), 30).unwrap();

    let err = respaldar_al_cerrar(&conn, t("2026-03-15 19:00:00")).unwrap_err();

    let fallo = backup::estado(&conn)
        .unwrap()
        .ultimo_error
        .expect("fallo registrado");
    assert_eq!(fallo.fecha, t("2026-03-15 19:00:00"));
    assert_eq!(fallo.mensaje, err.to_string());
    assert!(fallo.mensaje.contains("OneDrive desconectado"));
}

#[test]
fn un_respaldo_al_cerrar_cortado_por_el_tiempo_limite_queda_registrado_como_fallo() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    backup::config_guardar(&conn, dir.path().to_str().unwrap(), 30).unwrap();
    backup::ejecutar(&conn, t("2026-03-15 09:00:00")).unwrap();

    // Lo primero que hace el respaldo al cerrar; si el tiempo límite lo corta
    // después, es lo que encuentra la próxima apertura.
    marcar_inicio(&conn, t("2026-03-15 19:00:00")).unwrap();

    let estado = backup::estado(&conn).unwrap();
    assert_eq!(estado.ultimo_ok, Some(t("2026-03-15 09:00:00")));
    let fallo = estado.ultimo_error.expect("corte registrado");
    assert_eq!(fallo.fecha, t("2026-03-15 19:00:00"));
    assert!(fallo.mensaje.contains("tiempo límite"), "{}", fallo.mensaje);
}

#[test]
fn si_no_se_puede_marcar_el_inicio_el_respaldo_al_cerrar_igual_se_intenta() {
    let conn = comun::base();
    let dir = tempfile::tempdir().unwrap();
    backup::config_guardar(&conn, dir.path().to_str().unwrap(), 30).unwrap();
    // Registrar un fallo es lo que hace la marca: que no se pueda.
    conn.execute_batch(
        "CREATE TEMP TRIGGER sin_fallos BEFORE INSERT ON configuracion
         WHEN NEW.clave = 'backup.ultimo_error'
         BEGIN SELECT RAISE(ABORT, 'disco lleno'); END;",
    )
    .unwrap();
    assert!(marcar_inicio(&conn, t("2026-03-15 19:00:00")).is_err());

    respaldar_al_cerrar(&conn, t("2026-03-15 19:00:00")).unwrap();

    assert!(dir
        .path()
        .join("mundoazul-20260315-190000.sqlite")
        .is_file());
    assert_eq!(
        backup::estado(&conn).unwrap().ultimo_ok,
        Some(t("2026-03-15 19:00:00"))
    );
}

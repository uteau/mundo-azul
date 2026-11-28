//! Respaldo al cerrar la aplicación (docs/02-diseno.md §5, RNF-09).
//!
//! La ventana solo invoca esta lógica: [`GuardiaCierre`] decide qué hacer con
//! cada pedido de cierre y [`con_tiempo_limite`] corta la espera. La aplicación
//! cierra siempre, haya funcionado o no el respaldo.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use chrono::NaiveDateTime;
use rusqlite::Connection;

use super::{ejecutar, registrar_fallo, ResultadoRespaldo};
use crate::error::AppResult;

/// Cuánto espera el cierre al respaldo antes de salir igual.
pub const TIEMPO_LIMITE: Duration = Duration::from_secs(30);

/// Qué hacer con un pedido de cierre de la ventana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccionCierre {
    /// Primer pedido: impedir el cierre, mostrar el overlay y respaldar.
    Respaldar,
    /// Ya hay un respaldo al cerrar en curso: impedir el cierre sin iniciar otro.
    Esperar,
    /// El respaldo terminó (o venció el tiempo): dejar cerrar.
    Cerrar,
}

const ABIERTA: u8 = 0;
const RESPALDANDO: u8 = 1;
const CERRANDO: u8 = 2;

/// Evita la reentrada: solo el primer pedido de cierre inicia un respaldo.
#[derive(Debug, Default)]
pub struct GuardiaCierre {
    estado: AtomicU8,
}

impl GuardiaCierre {
    pub fn al_pedir_cierre(&self) -> AccionCierre {
        match self
            .estado
            .compare_exchange(ABIERTA, RESPALDANDO, Ordering::SeqCst, Ordering::SeqCst)
        {
            Ok(_) => AccionCierre::Respaldar,
            Err(RESPALDANDO) => AccionCierre::Esperar,
            Err(_) => AccionCierre::Cerrar,
        }
    }

    /// Lo llama el hilo del respaldo justo antes de salir de la aplicación.
    pub fn respaldo_terminado(&self) {
        self.estado.store(CERRANDO, Ordering::SeqCst);
    }
}

/// El respaldo que corre al cerrar: [`marcar_inicio`] y luego
/// [`ejecutar`], que reemplaza la marca por el resultado real. Si la marca no
/// se puede escribir, se respalda igual: la marca solo sirve si el tiempo
/// límite corta el respaldo.
pub fn respaldar_al_cerrar(
    conn: &Connection,
    ahora: NaiveDateTime,
) -> AppResult<ResultadoRespaldo> {
    let _ = marcar_inicio(conn, ahora);
    ejecutar(conn, ahora)
}

/// Deja registrado de antemano que el respaldo al cerrar no terminó. Si el
/// tiempo límite lo corta, el hilo ya no puede registrar nada (y la conexión
/// sigue tomada por él), así que esta marca es lo que ve la próxima apertura.
pub fn marcar_inicio(conn: &Connection, ahora: NaiveDateTime) -> AppResult<()> {
    registrar_fallo(
        conn,
        ahora,
        format!(
            "El respaldo al cerrar no terminó dentro del tiempo límite ({} s). Usa \"Respaldar ahora\".",
            TIEMPO_LIMITE.as_secs()
        ),
    )
}

/// Corre `tarea` en un hilo aparte y espera su resultado hasta `limite`.
/// Devuelve `None` si venció el tiempo o si la tarea entró en pánico; en el
/// primer caso el hilo sigue corriendo y muere al salir la aplicación.
///
/// Cortar así un respaldo no daña la base principal: el respaldo solo la lee,
/// salvo las claves `backup.*`, que SQLite escribe de forma atómica. Lo que
/// puede quedar es un `.tmp` en la carpeta, que el siguiente respaldo borra.
pub fn con_tiempo_limite<T, F>(limite: Duration, tarea: F) -> Option<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (enviar, recibir) = mpsc::channel();
    std::thread::spawn(move || {
        // Si ya nadie espera, el resultado se descarta.
        let _ = enviar.send(tarea());
    });
    recibir.recv_timeout(limite).ok()
}

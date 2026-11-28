//! Comandos Tauri de respaldo: envoltorios delgados sobre los servicios.

use chrono::{NaiveDateTime, Timelike};
use tauri::{Emitter, Manager, State, Window, WindowEvent};

use crate::backup::cierre::{self, AccionCierre, GuardiaCierre};
use crate::backup::{self, ConfigRespaldo, EstadoRespaldo, ResultadoRespaldo};
use crate::error::AppResult;
use crate::state::AppState;

/// Fecha y hora local al segundo, para el nombre y el estado del respaldo.
pub fn ahora() -> NaiveDateTime {
    let ahora = chrono::Local::now().naive_local();
    ahora.with_nanosecond(0).unwrap_or(ahora)
}

#[tauri::command]
pub fn respaldo_config_obtener(state: State<'_, AppState>) -> AppResult<ConfigRespaldo> {
    backup::config_obtener(&*state.conn()?)
}

#[tauri::command]
pub fn respaldo_config_guardar(
    state: State<'_, AppState>,
    carpeta: String,
    max_versiones: u32,
) -> AppResult<ConfigRespaldo> {
    backup::config_guardar(&*state.conn()?, &carpeta, max_versiones)
}

#[tauri::command]
pub fn respaldo_ejecutar(state: State<'_, AppState>) -> AppResult<ResultadoRespaldo> {
    backup::ejecutar(&*state.conn()?, ahora())
}

#[tauri::command]
pub fn respaldo_estado(state: State<'_, AppState>) -> AppResult<EstadoRespaldo> {
    backup::estado(&*state.conn()?)
}

/// Evento que muestra el overlay "Respaldando…" (`ClosingOverlay.tsx`).
pub const EVENTO_RESPALDO_AL_CERRAR: &str = "respaldo-al-cerrar";

/// Respaldo al cerrar (docs/02-diseno.md §5): el primer pedido de cierre se
/// detiene, muestra el overlay y respalda en un hilo con tiempo límite; al
/// terminar, bien o mal, la aplicación sale. Los pedidos que llegan mientras
/// tanto se ignoran.
pub fn al_evento_de_ventana(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };
    let app = window.app_handle().clone();
    match app.state::<GuardiaCierre>().al_pedir_cierre() {
        AccionCierre::Cerrar => {}
        AccionCierre::Esperar => api.prevent_close(),
        AccionCierre::Respaldar => {
            api.prevent_close();
            let _ = window.emit(EVENTO_RESPALDO_AL_CERRAR, ());
            std::thread::spawn(move || {
                let hilo = app.clone();
                // El resultado ya quedó registrado por el respaldo; aquí solo
                // importa salir.
                let _ = cierre::con_tiempo_limite(cierre::TIEMPO_LIMITE, move || {
                    let estado = hilo.state::<AppState>();
                    let conn = estado.conn()?;
                    cierre::respaldar_al_cerrar(&conn, ahora())
                });
                app.state::<GuardiaCierre>().respaldo_terminado();
                app.exit(0);
            });
        }
    }
}

//! Comandos Tauri de respaldo: envoltorios delgados sobre los servicios.

use chrono::{NaiveDateTime, Timelike};
use tauri::State;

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

//! Comandos Tauri de costos: envoltorios delgados sobre los servicios.

use tauri::State;

use crate::error::AppResult;
use crate::services::costos::{self, CategoriaCosto};
use crate::state::AppState;

#[tauri::command]
pub fn categorias_costo_listar(state: State<'_, AppState>) -> AppResult<Vec<CategoriaCosto>> {
    costos::categorias_listar(&*state.conn()?)
}

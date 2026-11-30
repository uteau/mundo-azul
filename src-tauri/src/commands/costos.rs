//! Comandos Tauri de costos: envoltorios delgados sobre los servicios.

use tauri::State;

use crate::commands::reloj;
use crate::error::AppResult;
use crate::services::costos::{
    self, CategoriaCosto, Costo, CostoInput, FiltrosCostos, ListadoCostos,
};
use crate::state::AppState;

#[tauri::command]
pub fn categorias_costo_listar(state: State<'_, AppState>) -> AppResult<Vec<CategoriaCosto>> {
    costos::categorias_listar(&*state.conn()?)
}

#[tauri::command]
pub fn categoria_costo_guardar(
    state: State<'_, AppState>,
    id: Option<i64>,
    nombre: String,
) -> AppResult<CategoriaCosto> {
    costos::categoria_guardar(&*state.conn()?, id, &nombre)
}

#[tauri::command]
pub fn categoria_costo_set_activa(
    state: State<'_, AppState>,
    id: i64,
    activa: bool,
) -> AppResult<CategoriaCosto> {
    costos::categoria_set_activa(&*state.conn()?, id, activa)
}

#[tauri::command]
pub fn categoria_costo_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    costos::categoria_eliminar(&*state.conn()?, id)
}

#[tauri::command]
pub fn costos_listar(
    state: State<'_, AppState>,
    filtros: FiltrosCostos,
) -> AppResult<ListadoCostos> {
    costos::costos_listar(&*state.conn()?, &filtros)
}

#[tauri::command]
pub fn costo_guardar(state: State<'_, AppState>, costo: CostoInput) -> AppResult<Costo> {
    costos::costo_guardar(&*state.conn()?, &costo, reloj::hoy())
}

#[tauri::command]
pub fn costo_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    costos::costo_eliminar(&*state.conn()?, id)
}

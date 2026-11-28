//! Comandos Tauri de ventas: envoltorios delgados sobre los servicios.

use tauri::State;

use crate::commands;
use crate::error::AppResult;
use crate::services::ventas::{self, FiltrosVentas, Venta, VentaCalculada, VentaInput};
use crate::state::AppState;

#[tauri::command]
pub fn ventas_listar(state: State<'_, AppState>, filtros: FiltrosVentas) -> AppResult<Vec<Venta>> {
    ventas::ventas_listar(&*state.conn()?, &filtros)
}

#[tauri::command]
pub fn venta_obtener(state: State<'_, AppState>, id: i64) -> AppResult<Venta> {
    ventas::venta_obtener(&*state.conn()?, id)
}

#[tauri::command]
pub fn venta_calcular(state: State<'_, AppState>, input: VentaInput) -> AppResult<VentaCalculada> {
    ventas::venta_calcular(&*state.conn()?, &input, commands::hoy())
}

#[tauri::command]
pub fn venta_guardar(state: State<'_, AppState>, input: VentaInput) -> AppResult<i64> {
    ventas::venta_guardar(&mut *state.conn()?, input, commands::hoy())
}

#[tauri::command]
pub fn venta_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    ventas::venta_eliminar(&*state.conn()?, id)
}

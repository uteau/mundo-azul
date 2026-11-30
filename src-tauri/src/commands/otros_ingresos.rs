//! Comandos Tauri de otros_ingresos: envoltorios delgados sobre los servicios.

use tauri::State;

use crate::commands::reloj;
use crate::error::AppResult;
use crate::services::otros_ingresos::{
    self, CategoriaOtroIngreso, FiltrosOtrosIngresos, ListadoOtrosIngresos, OtroIngreso,
    OtroIngresoInput,
};
use crate::state::AppState;

#[tauri::command]
pub fn categorias_otro_ingreso_listar(
    state: State<'_, AppState>,
) -> AppResult<Vec<CategoriaOtroIngreso>> {
    otros_ingresos::categorias_listar(&*state.conn()?)
}

#[tauri::command]
pub fn categoria_otro_ingreso_guardar(
    state: State<'_, AppState>,
    id: Option<i64>,
    nombre: String,
) -> AppResult<CategoriaOtroIngreso> {
    otros_ingresos::categoria_guardar(&*state.conn()?, id, &nombre)
}

#[tauri::command]
pub fn categoria_otro_ingreso_set_activa(
    state: State<'_, AppState>,
    id: i64,
    activa: bool,
) -> AppResult<CategoriaOtroIngreso> {
    otros_ingresos::categoria_set_activa(&*state.conn()?, id, activa)
}

#[tauri::command]
pub fn categoria_otro_ingreso_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    otros_ingresos::categoria_eliminar(&*state.conn()?, id)
}

#[tauri::command]
pub fn otros_ingresos_listar(
    state: State<'_, AppState>,
    filtros: FiltrosOtrosIngresos,
) -> AppResult<ListadoOtrosIngresos> {
    otros_ingresos::otros_ingresos_listar(&*state.conn()?, &filtros)
}

#[tauri::command]
pub fn otro_ingreso_guardar(
    state: State<'_, AppState>,
    otro_ingreso: OtroIngresoInput,
) -> AppResult<OtroIngreso> {
    otros_ingresos::otro_ingreso_guardar(&*state.conn()?, &otro_ingreso, reloj::hoy())
}

#[tauri::command]
pub fn otro_ingreso_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    otros_ingresos::otro_ingreso_eliminar(&*state.conn()?, id)
}

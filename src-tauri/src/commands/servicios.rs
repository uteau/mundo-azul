//! Comandos Tauri de servicios: envoltorios delgados sobre los servicios.

use chrono::NaiveDate;
use tauri::State;

use crate::commands::reloj;
use crate::domain::vigencia::{Vigencia, VigenciaInput};
use crate::error::AppResult;
use crate::services::servicios::{self, Servicio, ServicioInput};
use crate::state::AppState;

#[tauri::command]
pub fn servicios_listar(
    state: State<'_, AppState>,
    incluir_inactivos: bool,
) -> AppResult<Vec<Servicio>> {
    servicios::servicios_listar(&*state.conn()?, incluir_inactivos, reloj::hoy())
}

#[tauri::command]
pub fn servicio_guardar(state: State<'_, AppState>, input: ServicioInput) -> AppResult<i64> {
    servicios::servicio_guardar(&*state.conn()?, input)
}

#[tauri::command]
pub fn servicio_set_activo(state: State<'_, AppState>, id: i64, activo: bool) -> AppResult<()> {
    servicios::servicio_set_activo(&*state.conn()?, id, activo)
}

#[tauri::command]
pub fn servicio_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    servicios::servicio_eliminar(&mut *state.conn()?, id)
}

#[tauri::command]
pub fn precios_listar(state: State<'_, AppState>, servicio_id: i64) -> AppResult<Vec<Vigencia>> {
    servicios::precios_listar(&*state.conn()?, servicio_id)
}

#[tauri::command]
pub fn precio_guardar(
    state: State<'_, AppState>,
    servicio_id: i64,
    input: VigenciaInput,
) -> AppResult<i64> {
    servicios::precio_guardar(&*state.conn()?, servicio_id, input)
}

#[tauri::command]
pub fn precio_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    servicios::precio_eliminar(&*state.conn()?, id)
}

#[tauri::command]
pub fn precio_vigente(
    state: State<'_, AppState>,
    servicio_id: i64,
    fecha: NaiveDate,
) -> AppResult<i64> {
    servicios::precio_vigente(&*state.conn()?, servicio_id, fecha)
}

#[tauri::command]
pub fn comisiones_listar(state: State<'_, AppState>, servicio_id: i64) -> AppResult<Vec<Vigencia>> {
    servicios::comisiones_listar(&*state.conn()?, servicio_id)
}

#[tauri::command]
pub fn comision_guardar(
    state: State<'_, AppState>,
    servicio_id: i64,
    input: VigenciaInput,
) -> AppResult<i64> {
    servicios::comision_guardar(&*state.conn()?, servicio_id, input)
}

#[tauri::command]
pub fn comision_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    servicios::comision_eliminar(&*state.conn()?, id)
}

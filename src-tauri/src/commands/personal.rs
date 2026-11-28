//! Comandos Tauri de personal: envoltorios delgados sobre los servicios.

use tauri::State;

use crate::commands;
use crate::domain::vigencia::{Vigencia, VigenciaInput};
use crate::error::AppResult;
use crate::services::personal::{self, Persona, PersonaInput, Rol};
use crate::state::AppState;

#[tauri::command]
pub fn personal_listar(
    state: State<'_, AppState>,
    rol: Option<Rol>,
    incluir_inactivos: bool,
) -> AppResult<Vec<Persona>> {
    personal::personal_listar(&*state.conn()?, rol, incluir_inactivos, commands::hoy())
}

#[tauri::command]
pub fn personal_guardar(state: State<'_, AppState>, input: PersonaInput) -> AppResult<i64> {
    personal::personal_guardar(&*state.conn()?, input)
}

#[tauri::command]
pub fn personal_set_activo(state: State<'_, AppState>, id: i64, activo: bool) -> AppResult<()> {
    personal::personal_set_activo(&*state.conn()?, id, activo)
}

#[tauri::command]
pub fn personal_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    personal::personal_eliminar(&mut *state.conn()?, id)
}

#[tauri::command]
pub fn sueldos_listar(state: State<'_, AppState>, personal_id: i64) -> AppResult<Vec<Vigencia>> {
    personal::sueldos_listar(&*state.conn()?, personal_id)
}

#[tauri::command]
pub fn sueldo_guardar(
    state: State<'_, AppState>,
    personal_id: i64,
    input: VigenciaInput,
) -> AppResult<i64> {
    personal::sueldo_guardar(&*state.conn()?, personal_id, input)
}

#[tauri::command]
pub fn sueldo_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    personal::sueldo_eliminar(&*state.conn()?, id)
}

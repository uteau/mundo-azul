//! Comandos Tauri de personal: envoltorios delgados sobre los servicios.

use chrono::NaiveDate;
use tauri::State;

use crate::commands;
use crate::domain::vigencia::{Vigencia, VigenciaInput};
use crate::error::AppResult;
use crate::services::personal::{
    self, Bono, BonoInput, DiaTrabajado, DiaTrabajadoInput, Persona, PersonaInput, Rol,
};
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

#[tauri::command]
pub fn dias_trabajados_listar(
    state: State<'_, AppState>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    personal_id: Option<i64>,
) -> AppResult<Vec<DiaTrabajado>> {
    personal::dias_trabajados_listar(&*state.conn()?, desde, hasta, personal_id)
}

#[tauri::command]
pub fn dias_trabajados_registrar(
    state: State<'_, AppState>,
    fecha: NaiveDate,
    entradas: Vec<DiaTrabajadoInput>,
) -> AppResult<Vec<i64>> {
    personal::dias_trabajados_registrar(&mut *state.conn()?, fecha, &entradas, commands::hoy())
}

#[tauri::command]
pub fn dia_trabajado_actualizar(state: State<'_, AppState>, id: i64, monto: i64) -> AppResult<()> {
    personal::dia_trabajado_actualizar(&*state.conn()?, id, monto)
}

#[tauri::command]
pub fn dia_trabajado_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    personal::dia_trabajado_eliminar(&*state.conn()?, id)
}

#[tauri::command]
pub fn bonos_listar(
    state: State<'_, AppState>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    personal_id: Option<i64>,
) -> AppResult<Vec<Bono>> {
    personal::bonos_listar(&*state.conn()?, desde, hasta, personal_id)
}

#[tauri::command]
pub fn bono_guardar(state: State<'_, AppState>, input: BonoInput) -> AppResult<i64> {
    personal::bono_guardar(&*state.conn()?, input, commands::hoy())
}

#[tauri::command]
pub fn bono_eliminar(state: State<'_, AppState>, id: i64) -> AppResult<()> {
    personal::bono_eliminar(&*state.conn()?, id)
}

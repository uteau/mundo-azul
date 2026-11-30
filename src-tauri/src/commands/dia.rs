//! Comandos Tauri de dia: envoltorios delgados sobre los servicios.

use chrono::NaiveDate;
use tauri::State;

use crate::commands::reloj;
use crate::error::AppResult;
use crate::services::dia::{self, AsignacionInput, CuadreServicio, Dia, DiaDescuadrado};
use crate::state::AppState;

#[tauri::command]
pub fn dia_obtener(state: State<'_, AppState>, fecha: NaiveDate) -> AppResult<Dia> {
    dia::dia_obtener(&*state.conn()?, fecha)
}

#[tauri::command]
pub fn asignaciones_guardar(
    state: State<'_, AppState>,
    fecha: NaiveDate,
    asignaciones: Vec<AsignacionInput>,
) -> AppResult<Vec<CuadreServicio>> {
    dia::asignaciones_guardar(&mut *state.conn()?, fecha, &asignaciones, reloj::hoy())
}

#[tauri::command]
pub fn dias_descuadrados(
    state: State<'_, AppState>,
    desde: NaiveDate,
    hasta: NaiveDate,
) -> AppResult<Vec<DiaDescuadrado>> {
    dia::dias_descuadrados(&*state.conn()?, desde, hasta)
}

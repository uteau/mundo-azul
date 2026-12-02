//! Comandos Tauri de reportes: envoltorios delgados sobre los servicios.

use chrono::NaiveDate;
use tauri::State;

use crate::domain::periodo::Periodo;
use crate::error::AppResult;
use crate::reports::dashboard::{self, DashUtilidad};
use crate::reports::remuneraciones::{self, RemuneracionesGuias, RemuneracionesTrabajadores};
use crate::state::AppState;

#[tauri::command]
pub fn remuneraciones_guias(
    state: State<'_, AppState>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> AppResult<RemuneracionesGuias> {
    remuneraciones::remuneraciones_guias(&*state.conn()?, desde, hasta)
}

#[tauri::command]
pub fn remuneraciones_trabajadores(
    state: State<'_, AppState>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
) -> AppResult<RemuneracionesTrabajadores> {
    remuneraciones::remuneraciones_trabajadores(&*state.conn()?, desde, hasta)
}

#[tauri::command]
pub fn dash_utilidad(
    state: State<'_, AppState>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
) -> AppResult<DashUtilidad> {
    dashboard::dash_utilidad(&*state.conn()?, desde, hasta, periodo)
}

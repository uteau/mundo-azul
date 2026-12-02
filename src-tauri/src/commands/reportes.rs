//! Comandos Tauri de reportes: envoltorios delgados sobre los servicios.

use chrono::NaiveDate;
use tauri::State;

use crate::domain::periodo::Periodo;
use crate::error::AppResult;
use crate::reports::dashboard::{self, DashMargenServicio, DashUtilidad, DashVentasPorServicio};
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

/// `servicio_ids` ausente o vacío = todos los servicios.
#[tauri::command]
pub fn dash_ventas_por_servicio(
    state: State<'_, AppState>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
    servicio_ids: Option<Vec<i64>>,
) -> AppResult<DashVentasPorServicio> {
    dashboard::dash_ventas_por_servicio(
        &*state.conn()?,
        desde,
        hasta,
        periodo,
        servicio_ids.as_deref().unwrap_or_default(),
    )
}

/// `servicio_ids` ausente o vacío = todos los servicios.
#[tauri::command]
pub fn dash_margen_servicio(
    state: State<'_, AppState>,
    desde: Option<NaiveDate>,
    hasta: Option<NaiveDate>,
    periodo: Periodo,
    servicio_ids: Option<Vec<i64>>,
) -> AppResult<DashMargenServicio> {
    dashboard::dash_margen_servicio(
        &*state.conn()?,
        desde,
        hasta,
        periodo,
        servicio_ids.as_deref().unwrap_or_default(),
    )
}

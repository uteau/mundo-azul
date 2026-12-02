//! Backend de Mundo Azul.
//!
//! Capas: `commands` (envoltorios delgados de Tauri) → `services` (reglas de
//! negocio, validaciones, transacciones y su SQL) → SQLite. `domain` tiene
//! cálculos puros y `reports` las consultas agregadas. Las pruebas llaman a
//! `services` y `reports` sobre `db::abrir_en_memoria()`.

pub mod backup;
pub mod commands;
pub mod db;
pub mod domain;
pub mod error;
pub mod reports;
pub mod services;
pub mod state;

use tauri::Manager;

pub use error::{AppError, AppResult};

const ARCHIVO_BASE: &str = "mundoazul.sqlite";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(backup::cierre::GuardiaCierre::default())
        .on_window_event(commands::respaldo::al_evento_de_ventana)
        .setup(|app| {
            // La base vive en la carpeta de datos de la aplicación, nunca en la
            // carpeta de respaldo (RNF-08). Si no existía, se crea con los
            // datos iniciales embebidos (D-14).
            let ruta = app.path().app_data_dir()?.join(ARCHIVO_BASE);
            let conn = db::abrir_con_datos_iniciales(&ruta, db::datos_iniciales::EMBEBIDOS)?;
            app.manage(state::AppState::new(conn));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Un bloque por módulo de `commands`; agrega cada comando en su bloque.
            // servicios
            commands::servicios::servicios_listar,
            commands::servicios::servicio_guardar,
            commands::servicios::servicio_set_activo,
            commands::servicios::servicio_eliminar,
            commands::servicios::precios_listar,
            commands::servicios::precio_guardar,
            commands::servicios::precio_eliminar,
            commands::servicios::precio_vigente,
            commands::servicios::comisiones_listar,
            commands::servicios::comision_guardar,
            commands::servicios::comision_eliminar,
            // personal
            commands::personal::personal_listar,
            commands::personal::personal_guardar,
            commands::personal::personal_set_activo,
            commands::personal::personal_eliminar,
            commands::personal::sueldos_listar,
            commands::personal::sueldo_guardar,
            commands::personal::sueldo_eliminar,
            commands::personal::dias_trabajados_listar,
            commands::personal::dias_trabajados_registrar,
            commands::personal::dia_trabajado_actualizar,
            commands::personal::dia_trabajado_eliminar,
            commands::personal::bonos_listar,
            commands::personal::bono_guardar,
            commands::personal::bono_eliminar,
            // ventas
            commands::ventas::ventas_listar,
            commands::ventas::venta_obtener,
            commands::ventas::venta_calcular,
            commands::ventas::venta_guardar,
            commands::ventas::venta_eliminar,
            commands::ventas::motivos_listar,
            commands::ventas::motivo_guardar,
            commands::ventas::motivo_set_activo,
            commands::ventas::motivo_eliminar,
            // dia
            commands::dia::dia_obtener,
            commands::dia::asignaciones_guardar,
            commands::dia::dias_descuadrados,
            // costos
            commands::costos::categorias_costo_listar,
            commands::costos::categoria_costo_guardar,
            commands::costos::categoria_costo_set_activa,
            commands::costos::categoria_costo_eliminar,
            commands::costos::costos_listar,
            commands::costos::costo_guardar,
            commands::costos::costo_eliminar,
            // otros_ingresos
            commands::otros_ingresos::categorias_otro_ingreso_listar,
            commands::otros_ingresos::categoria_otro_ingreso_guardar,
            commands::otros_ingresos::categoria_otro_ingreso_set_activa,
            commands::otros_ingresos::categoria_otro_ingreso_eliminar,
            commands::otros_ingresos::otros_ingresos_listar,
            commands::otros_ingresos::otro_ingreso_guardar,
            commands::otros_ingresos::otro_ingreso_eliminar,
            // reportes
            commands::reportes::remuneraciones_guias,
            commands::reportes::remuneraciones_trabajadores,
            commands::reportes::dash_utilidad,
            commands::reportes::dash_ventas_por_servicio,
            commands::reportes::dash_margen_servicio,
            // respaldo
            commands::respaldo::respaldo_config_obtener,
            commands::respaldo::respaldo_config_guardar,
            commands::respaldo::respaldo_ejecutar,
            commands::respaldo::respaldo_estado,
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar Mundo Azul");
}

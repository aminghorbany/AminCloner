mod db;
mod commands;
mod isolation;
mod process;
mod utils;

use db::Database;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Database>,
    pub process_manager: Mutex<process::ProcessManager>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_data_dir = dirs::data_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("AminCloner");

    std::fs::create_dir_all(&app_data_dir).ok();

    let db = Database::new(&app_data_dir.join("amincloner.db"))
        .expect("Failed to initialize database");

    let process_manager = process::ProcessManager::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState {
            db: Mutex::new(db),
            process_manager: Mutex::new(process_manager),
        })
        .invoke_handler(tauri::generate_handler![
            commands::applications::list_applications,
            commands::applications::add_application,
            commands::applications::remove_application,
            commands::applications::get_application_exe_info,
            commands::instances::list_instances,
            commands::instances::list_instances_by_app,
            commands::instances::create_instance,
            commands::instances::update_instance,
            commands::instances::delete_instance,
            commands::instances::duplicate_instance,
            commands::instances::archive_instance,
            commands::instances::launch_instance,
            commands::instances::get_instance_status,
            commands::instances::terminate_instance,
            commands::backups::create_backup,
            commands::backups::list_backups,
            commands::backups::restore_backup,
            commands::backups::delete_backup,
            commands::settings::get_settings,
            commands::settings::update_setting,
            commands::settings::get_dashboard_stats,
            commands::shortcuts::create_desktop_shortcut,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

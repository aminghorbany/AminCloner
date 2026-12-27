use tauri::State;
use crate::AppState;

#[derive(serde::Serialize)]
pub struct DashboardStats {
    pub total_applications: i64,
    pub total_instances: i64,
    pub running_instances: i64,
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<Vec<(String, String)>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_setting(
    state: State<AppState>,
    key: String,
    value: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.set_setting(&key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_dashboard_stats(state: State<AppState>) -> Result<DashboardStats, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let (apps, instances, _) = db.get_stats().map_err(|e| e.to_string())?;
    drop(db);

    let pm = state.process_manager.lock().map_err(|e| e.to_string())?;
    let running = pm.running_count();

    Ok(DashboardStats {
        total_applications: apps,
        total_instances: instances,
        running_instances: running as i64,
    })
}

use tauri::State;
use crate::AppState;
use crate::db::Application;
use crate::utils;

#[tauri::command]
pub fn list_applications(state: State<AppState>) -> Result<Vec<Application>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_applications().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_application(
    state: State<AppState>,
    name: String,
    executable_path: String,
) -> Result<Application, String> {
    // Validate exe exists
    let path = std::path::Path::new(&executable_path);
    if !path.exists() {
        return Err(format!("Executable not found: {}", executable_path));
    }
    if path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default() != "exe" {
        return Err("File is not a .exe".to_string());
    }

    // Try to extract icon
    let icon_path = utils::icons::extract_icon_to_file(path).ok();

    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.add_application(&name, &executable_path, icon_path.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_application(state: State<AppState>, id: String) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.remove_application(&id).map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
pub struct ExeInfo {
    pub file_name: String,
    pub version: Option<String>,
    pub company: Option<String>,
    pub description: Option<String>,
    pub icon_base64: Option<String>,
}

#[tauri::command]
pub fn get_application_exe_info(exe_path: String) -> Result<ExeInfo, String> {
    let path = std::path::Path::new(&exe_path);
    if !path.exists() {
        return Err(format!("File not found: {}", exe_path));
    }

    let file_name = path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let version = utils::get_exe_version(&exe_path).ok();
    let company = utils::get_exe_company(&exe_path).ok();
    let description = utils::get_exe_description(&exe_path).ok();
    let icon_base64 = utils::icons::get_icon_as_base64(path).ok();

    Ok(ExeInfo { file_name, version, company, description, icon_base64 })
}

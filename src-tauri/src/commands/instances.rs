use tauri::State;
use crate::AppState;
use crate::db::Instance;
use crate::isolation;
use uuid::Uuid;
use chrono::Utc;
use std::path::PathBuf;

#[tauri::command]
pub fn list_instances(state: State<AppState>) -> Result<Vec<Instance>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_instances().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_instances_by_app(state: State<AppState>, application_id: String) -> Result<Vec<Instance>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_instances_by_app(&application_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_instance(
    state: State<AppState>,
    application_id: String,
    display_name: String,
    accent_color: Option<String>,
    isolation_strategy: Option<String>,
    account_label: Option<String>,
) -> Result<Instance, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;

    let app = db.get_application(&application_id)
        .map_err(|e| e.to_string())?
        .ok_or("Application not found")?;

    let id = Uuid::new_v4().to_string();
    let profiles_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AminCloner")
        .join("profiles");

    std::fs::create_dir_all(&profiles_dir).map_err(|e| e.to_string())?;

    let profile_path = profiles_dir.join(&id);
    std::fs::create_dir_all(&profile_path).map_err(|e| e.to_string())?;

    let instance = Instance {
        id: id.clone(),
        application_id: application_id.clone(),
        display_name,
        profile_path: profile_path.to_string_lossy().to_string(),
        icon_path: app.original_icon_path.clone(),
        accent_color: accent_color.unwrap_or_else(|| "#6366f1".to_string()),
        isolation_strategy: isolation_strategy.unwrap_or_else(|| "profile".to_string()),
        launch_arguments: None,
        environment_variables: None,
        description: None,
        tags: None,
        category: None,
        account_label,
        is_archived: false,
        created_at: Utc::now().to_rfc3339(),
        last_launched_at: None,
        last_pid: None,
    };

    db.create_instance(&instance).map_err(|e| e.to_string())?;
    Ok(instance)
}

#[tauri::command]
pub fn update_instance(
    state: State<AppState>,
    instance: Instance,
) -> Result<Instance, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.update_instance(&instance).map_err(|e| e.to_string())?;
    Ok(instance)
}

#[tauri::command]
pub fn delete_instance(
    state: State<AppState>,
    id: String,
    delete_data: bool,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;

    if delete_data {
        if let Some(inst) = db.get_instance(&id).map_err(|e| e.to_string())? {
            let profile = PathBuf::from(&inst.profile_path);
            if profile.exists() {
                std::fs::remove_dir_all(&profile).map_err(|e| e.to_string())?;
            }
        }
    }

    db.delete_instance(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn duplicate_instance(
    state: State<AppState>,
    id: String,
) -> Result<Instance, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;

    let original = db.get_instance(&id)
        .map_err(|e| e.to_string())?
        .ok_or("Instance not found")?;

    let new_id = Uuid::new_v4().to_string();
    let profiles_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AminCloner")
        .join("profiles");

    let new_profile = profiles_dir.join(&new_id);
    std::fs::create_dir_all(&new_profile).map_err(|e| e.to_string())?;

    let new_instance = Instance {
        id: new_id,
        application_id: original.application_id,
        display_name: format!("{} (Copy)", original.display_name),
        profile_path: new_profile.to_string_lossy().to_string(),
        icon_path: original.icon_path,
        accent_color: original.accent_color,
        isolation_strategy: original.isolation_strategy,
        launch_arguments: original.launch_arguments,
        environment_variables: original.environment_variables,
        description: original.description,
        tags: original.tags,
        category: original.category,
        account_label: original.account_label,
        is_archived: false,
        created_at: Utc::now().to_rfc3339(),
        last_launched_at: None,
        last_pid: None,
    };

    db.create_instance(&new_instance).map_err(|e| e.to_string())?;
    Ok(new_instance)
}

#[tauri::command]
pub fn archive_instance(
    state: State<AppState>,
    id: String,
    archived: bool,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut inst = db.get_instance(&id)
        .map_err(|e| e.to_string())?
        .ok_or("Instance not found")?;
    inst.is_archived = archived;
    db.update_instance(&inst).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn launch_instance(
    state: State<AppState>,
    id: String,
) -> Result<u32, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let inst = db.get_instance(&id)
        .map_err(|e| e.to_string())?
        .ok_or("Instance not found")?;
    let app = db.get_application(&inst.application_id)
        .map_err(|e| e.to_string())?
        .ok_or("Application not found")?;
    drop(db);

    // Ensure profile directory exists
    let profile_path = PathBuf::from(&inst.profile_path);
    std::fs::create_dir_all(&profile_path).map_err(|e| e.to_string())?;

    // Build isolation config
    let iso_config = isolation::IsolationConfig {
        strategy: inst.isolation_strategy.clone(),
        profile_path: profile_path.clone(),
        app_exe: PathBuf::from(&app.executable_path),
        launch_args: inst.launch_arguments.clone().unwrap_or_default(),
        env_vars: inst.environment_variables.clone(),
    };

    let launch_opts = isolation::prepare_launch(&iso_config)?;

    // Launch process
    let mut pm = state.process_manager.lock().map_err(|e| e.to_string())?;
    let pid = pm.launch_mut(&id, launch_opts)?;

    // Update DB
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let mut inst = db.get_instance(&id)
        .map_err(|e| e.to_string())?
        .ok_or("Instance not found")?;
    inst.last_launched_at = Some(Utc::now().to_rfc3339());
    inst.last_pid = Some(pid);
    db.update_instance(&inst).map_err(|e| e.to_string())?;

    Ok(pid)
}

#[derive(serde::Serialize)]
pub struct InstanceStatus {
    pub instance_id: String,
    pub is_running: bool,
    pub pid: Option<u32>,
}

#[tauri::command]
pub fn get_instance_status(
    state: State<AppState>,
    id: String,
) -> Result<InstanceStatus, String> {
    let pm = state.process_manager.lock().map_err(|e| e.to_string())?;
    let running = pm.is_running(&id);
    let pid = pm.get_pid(&id);
    Ok(InstanceStatus { instance_id: id, is_running: running, pid })
}

#[tauri::command]
pub fn terminate_instance(
    state: State<AppState>,
    id: String,
) -> Result<(), String> {
    let mut pm = state.process_manager.lock().map_err(|e| e.to_string())?;
    pm.terminate(&id)
}

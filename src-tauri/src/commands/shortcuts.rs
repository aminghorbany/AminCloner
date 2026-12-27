use tauri::State;
use crate::AppState;

#[tauri::command]
pub fn create_desktop_shortcut(
    state: State<AppState>,
    instance_id: String,
) -> Result<String, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let inst = db.get_instance(&instance_id)
        .map_err(|e| e.to_string())?
        .ok_or("Instance not found")?;
    drop(db);

    let desktop = dirs::desktop_dir()
        .ok_or("Cannot find Desktop directory")?;

    let shortcut_name = format!("{}.lnk", inst.display_name);
    let shortcut_path = desktop.join(&shortcut_name);

    let exe_path = std::env::current_exe()
        .map_err(|e| e.to_string())?;

    // Use PowerShell to create shortcut (more reliable than COM from Rust)
    let ps_script = format!(
        "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut('{}'); $s.TargetPath = '{}'; $s.Arguments = '--launch-instance={}'; $s.Description = '{}'; $s.Save()",
        shortcut_path.to_string_lossy().replace("'", "''"),
        exe_path.to_string_lossy().replace("'", "''"),
        instance_id,
        inst.display_name.replace("'", "''"),
    );

    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps_script])
        .output()
        .map_err(|e| format!("Failed to create shortcut: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Shortcut creation failed: {}", stderr));
    }

    Ok(shortcut_path.to_string_lossy().to_string())
}

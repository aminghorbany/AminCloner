use super::{IsolationConfig, LaunchOptions};
use std::path::PathBuf;

/// Strategy B: Windows filesystem and environment isolation
/// Redirects APPDATA, LOCALAPPDATA, USERPROFILE to per-instance directories
pub fn prepare(config: &IsolationConfig) -> Result<LaunchOptions, String> {
    let profile_path = &config.profile_path;
    std::fs::create_dir_all(profile_path).map_err(|e| e.to_string())?;

    // Create subdirectories for redirected paths
    let appdata_dir = profile_path.join("AppData").join("Roaming");
    let localappdata_dir = profile_path.join("AppData").join("Local");
    let temp_dir = profile_path.join("Temp");

    std::fs::create_dir_all(&appdata_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&localappdata_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;

    let mut args: Vec<String> = Vec::new();
    let mut env_vars: Vec<(String, String)> = Vec::new();

    if !config.launch_args.is_empty() {
        args.extend(config.launch_args.split_whitespace().map(|s| s.to_string()));
    }

    // Redirect environment variables (process-specific, not global)
    env_vars.push(("APPDATA".to_string(), appdata_dir.to_string_lossy().to_string()));
    env_vars.push(("LOCALAPPDATA".to_string(), localappdata_dir.to_string_lossy().to_string()));
    env_vars.push(("USERPROFILE".to_string(), profile_path.to_string_lossy().to_string()));
    env_vars.push(("TEMP".to_string(), temp_dir.to_string_lossy().to_string()));
    env_vars.push(("TMP".to_string(), temp_dir.to_string_lossy().to_string()));
    env_vars.push(("AMINCLONER_PROFILE".to_string(), profile_path.to_string_lossy().to_string()));

    // Also add --user-data-dir for Electron apps
    if is_electron_app(&config.app_exe) {
        let user_data_arg = format!("--user-data-dir={}", profile_path.join("electron-data").display());
        if !args.iter().any(|a| a.starts_with("--user-data-dir")) {
            args.insert(0, user_data_arg);
        }
        std::fs::create_dir_all(profile_path.join("electron-data")).ok();
    }

    // Parse custom env vars
    if let Some(env_json) = &config.env_vars {
        if let Ok(map) = serde_json::from_str::<std::collections::HashMap<String, String>>(env_json) {
            for (k, v) in map {
                env_vars.push((k, v));
            }
        }
    }

    Ok(LaunchOptions {
        exe_path: config.app_exe.clone(),
        args,
        env_vars,
        working_dir: profile_path.clone(),
    })
}

fn is_electron_app(exe_path: &PathBuf) -> bool {
    if let Some(dir) = exe_path.parent() {
        let markers = ["resources", "locales", "chrome_100_percent.pak"];
        for marker in &markers {
            if dir.join(marker).exists() {
                return true;
            }
        }
    }
    false
}

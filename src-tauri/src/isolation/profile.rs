use super::{IsolationConfig, LaunchOptions};
use std::path::PathBuf;

/// Strategy A: Profile-based isolation
/// For apps that support custom data directories via CLI args
pub fn prepare(config: &IsolationConfig) -> Result<LaunchOptions, String> {
    let profile_path = &config.profile_path;
    std::fs::create_dir_all(profile_path).map_err(|e| e.to_string())?;

    let mut args: Vec<String> = Vec::new();
    let mut env_vars: Vec<(String, String)> = Vec::new();

    // Parse user-defined launch args
    if !config.launch_args.is_empty() {
        args.extend(config.launch_args.split_whitespace().map(|s| s.to_string()));
    }

    // Detect Electron/Chromium apps and add --user-data-dir
    if is_electron_app(&config.app_exe) {
        let user_data_arg = format!("--user-data-dir={}", profile_path.display());
        if !args.iter().any(|a| a.starts_with("--user-data-dir")) {
            args.insert(0, user_data_arg);
        }
    }

    // Parse custom env vars
    if let Some(env_json) = &config.env_vars {
        if let Ok(map) = serde_json::from_str::<std::collections::HashMap<String, String>>(env_json) {
            for (k, v) in map {
                env_vars.push((k, v));
            }
        }
    }

    // Set profile-specific env vars
    env_vars.push(("AMINCLONER_PROFILE".to_string(), profile_path.to_string_lossy().to_string()));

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

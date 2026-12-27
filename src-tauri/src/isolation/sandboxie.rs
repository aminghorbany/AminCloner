use super::{IsolationConfig, LaunchOptions};
use std::path::PathBuf;
use std::process::Command;

/// Strategy C: Sandboxie Plus integration
/// Launches the application inside a persistent, per-instance Sandboxie sandbox.
/// Each sandbox gets its own virtualized %APPDATA%/%LOCALAPPDATA%/registry, so the
/// target app's login session and auth data are fully isolated between instances.
pub fn prepare(config: &IsolationConfig) -> Result<LaunchOptions, String> {
    let sandboxie_exe = find_sandboxie()?;

    let sandbox_name = box_name_for(config);

    // Ensure the persistent box exists (idempotent; fails silently if already there).
    ensure_box_exists(&sandboxie_exe, &sandbox_name);

    // Start.exe /box:<name> /run <program> [args...]
    let mut args = vec![
        format!("/box:{}", sandbox_name),
        "/run".to_string(),
        config.app_exe.to_string_lossy().to_string(),
    ];

    if !config.launch_args.is_empty() {
        args.extend(config.launch_args.split_whitespace().map(|s| s.to_string()));
    }

    Ok(LaunchOptions {
        exe_path: sandboxie_exe,
        args,
        env_vars: vec![
            ("AMINCLONER_PROFILE".to_string(), config.profile_path.to_string_lossy().to_string()),
            ("AMINCLONER_SANDBOX".to_string(), sandbox_name),
        ],
        working_dir: config.profile_path.clone(),
    })
}

/// Build a stable, Sandboxie-valid box name from the instance profile directory.
/// Sandboxie box names must be alphanumeric + a few safe chars, no spaces.
fn box_name_for(config: &IsolationConfig) -> String {
    let raw = config.profile_path.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "default".to_string());
    let sanitized: String = raw.chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' })
        .collect();
    format!("IF_{}", sanitized)
}

/// Create the sandbox box with persistence settings if it does not already exist.
/// This writes to Sandboxie.ini via Start.exe; failures are non-fatal (the box may
/// already exist, or the service may need a reboot — the launch will still be attempted).
fn ensure_box_exists(start_exe: &PathBuf, box_name: &str) {
    // /box:<name> /create  -> registers the box
    let _ = Command::new(start_exe)
        .args(["/box", box_name, "/create"])
        .output();
    // Disable auto-delete so the login session persists between launches.
    let _ = Command::new(start_exe)
        .args(["/box", box_name, "/set", "AutoDelete", "n"])
        .output();
    let _ = Command::new(start_exe)
        .args(["/box", box_name, "/set", "AutoRecover", "n"])
        .output();
}

pub fn find_sandboxie() -> Result<PathBuf, String> {
    // Check common Sandboxie Plus locations
    let paths = [
        PathBuf::from("C:\\Program Files\\Sandboxie-Plus\\Start.exe"),
        PathBuf::from("C:\\Program Files\\Sandboxie\\Start.exe"),
        PathBuf::from("C:\\Program Files (x86)\\Sandboxie-Plus\\Start.exe"),
    ];

    for p in &paths {
        if p.exists() {
            return Ok(p.clone());
        }
    }

    Err("Sandboxie Plus not found. Please install Sandboxie Plus or configure its path in Settings.".to_string())
}

pub fn is_sandboxie_available() -> bool {
    find_sandboxie().is_ok()
}

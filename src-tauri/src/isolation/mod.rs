pub mod profile;
pub mod env_redirect;
pub mod sandboxie;
pub mod direct;

use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IsolationConfig {
    pub strategy: String,
    pub profile_path: PathBuf,
    pub app_exe: PathBuf,
    pub launch_args: String,
    pub env_vars: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LaunchOptions {
    pub exe_path: PathBuf,
    pub args: Vec<String>,
    pub env_vars: Vec<(String, String)>,
    pub working_dir: PathBuf,
}

pub fn prepare_launch(config: &IsolationConfig) -> Result<LaunchOptions, String> {
    match config.strategy.as_str() {
        "profile" => profile::prepare(config),
        "env_redirect" => env_redirect::prepare(config),
        "sandboxie" => sandboxie::prepare(config),
        "direct" => direct::prepare(config),
        _ => profile::prepare(config), // default to profile
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityResult {
    pub status: CompatibilityStatus,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CompatibilityStatus {
    Supported,
    PartiallySupported,
    Unsupported,
    RequiresSandboxie,
    RequiresElevatedPermissions,
}

pub fn detect_compatibility(exe_path: &str) -> CompatibilityResult {
    let path = PathBuf::from(exe_path);
    if !path.exists() {
        return CompatibilityResult {
            status: CompatibilityStatus::Unsupported,
            message: "Executable not found".to_string(),
        };
    }

    let file_name = path.file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    // Check for known Electron/Chromium apps
    let is_electron = check_electron_app(&path);
    let is_browser = file_name.contains("chrome") || file_name.contains("firefox")
        || file_name.contains("edge") || file_name.contains("brave")
        || file_name.contains("opera");

    if is_electron {
        CompatibilityResult {
            status: CompatibilityStatus::Supported,
            message: "Electron app - supports --user-data-dir for profile isolation".to_string(),
        }
    } else if is_browser {
        CompatibilityResult {
            status: CompatibilityStatus::Supported,
            message: "Browser - supports profile isolation via command-line args".to_string(),
        }
    } else {
        CompatibilityResult {
            status: CompatibilityStatus::PartiallySupported,
            message: "Generic app - profile isolation via environment redirection".to_string(),
        }
    }
}

fn check_electron_app(exe_path: &PathBuf) -> bool {
    // Look for typical Electron markers in the same directory
    if let Some(dir) = exe_path.parent() {
        let markers = ["resources", "locales", "chrome_100_percent.pak", "electron"];
        for marker in &markers {
            if dir.join(marker).exists() {
                return true;
            }
        }
    }
    false
}

use super::{IsolationConfig, LaunchOptions};
use std::path::PathBuf;

/// Strategy D: Direct launch
///
/// For apps whose isolation is ALREADY baked into a dedicated copy of the
/// install (e.g. a patched clone whose userData base name was renamed inside
/// app.asar). Those copies must be launched as-is with NO `--user-data-dir`
/// injection (QwenWork's argv guard rejects it and exits), because the copy
/// resolves its own unique userData path internally.
///
/// The working directory is set to the executable's own folder so the app
/// finds its bundled resources.
pub fn prepare(config: &IsolationConfig) -> Result<LaunchOptions, String> {
    let mut args: Vec<String> = Vec::new();
    if !config.launch_args.is_empty() {
        args.extend(config.launch_args.split_whitespace().map(|s| s.to_string()));
    }

    let mut env_vars: Vec<(String, String)> = Vec::new();
    if let Some(env_json) = &config.env_vars {
        if let Ok(map) =
            serde_json::from_str::<std::collections::HashMap<String, String>>(env_json)
        {
            for (k, v) in map {
                env_vars.push((k, v));
            }
        }
    }

    let working_dir = config
        .app_exe
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    Ok(LaunchOptions {
        exe_path: config.app_exe.clone(),
        args,
        env_vars,
        working_dir,
    })
}

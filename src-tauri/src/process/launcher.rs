use std::process::{Command, Child, Stdio};
use crate::isolation::LaunchOptions;

pub fn spawn_process(opts: &LaunchOptions) -> Result<Child, String> {
    let mut cmd = Command::new(&opts.exe_path);

    for arg in &opts.args {
        cmd.arg(arg);
    }

    cmd.current_dir(&opts.working_dir);

    for (key, val) in &opts.env_vars {
        cmd.env(key, val);
    }

    // Critical: when AminCloner itself is launched from inside an Electron host
    // (e.g. QwenWork's agent shell), ELECTRON_RUN_AS_NODE=1 is inherited and makes
    // any child Electron app run as plain Node and exit immediately. Strip it and
    // related host-injected vars so cloned GUI apps launch as real Electron.
    for bad in [
        "ELECTRON_RUN_AS_NODE",
        "ELECTRON_FORCE_RENDERER_ACCESSIBILITY",
    ] {
        cmd.env_remove(bad);
    }

    cmd.stdout(Stdio::null());
    cmd.stderr(Stdio::null());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        const DETACHED_PROCESS: u32 = 0x00000008;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }

    let child = cmd.spawn()
        .map_err(|e| format!("Failed to launch process: {} (exe: {})", e, opts.exe_path.display()))?;

    Ok(child)
}

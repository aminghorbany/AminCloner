// CloneLauncher — a small standalone tool that clones ANY Windows executable into
// multiple simultaneously-running instances, each with its own isolated, persistent
// data directory.
//
// Isolation strategy (works for the large class of apps that are well-behaved):
//   * passes  --user-data-dir=<unique>   (Chromium / Electron / many apps)
//   * sets per-process env: APPDATA, LOCALAPPDATA, AMINCLONER_PROFILE
//   * gives each clone its own working directory
//
// Usage:
//   CloneLauncher.exe <path-to-exe> [--count N] [--data-root DIR]
//                     [--name-prefix STR] [--extra-args "flags"] [--list]
//
// Examples:
//   CloneLauncher.exe "C:\App\app.exe" --count 3
//   CloneLauncher.exe "...\CloneDemo.exe" --count 2 --name-prefix acct
//   CloneLauncher.exe "...\CloneDemo.exe" --list

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn local_app_data() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
}

fn app_stem(exe: &Path) -> String {
    exe.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "app".to_string())
}

fn parse_args() -> HashMap<String, String> {
    let mut m = HashMap::new();
    let argv: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < argv.len() {
        let a = &argv[i];
        if a == "--count" {
            if let Some(v) = argv.get(i + 1) { m.insert("count".into(), v.clone()); i += 1; }
        } else if a == "--data-root" {
            if let Some(v) = argv.get(i + 1) { m.insert("data-root".into(), v.clone()); i += 1; }
        } else if a == "--name-prefix" {
            if let Some(v) = argv.get(i + 1) { m.insert("name-prefix".into(), v.clone()); i += 1; }
        } else if a == "--extra-args" {
            if let Some(v) = argv.get(i + 1) { m.insert("extra-args".into(), v.clone()); i += 1; }
        } else if a == "--list" {
            m.insert("list".into(), "1".into());
        } else if !a.starts_with("--") {
            m.insert("exe".into(), a.clone());
        }
        i += 1;
    }
    m
}

fn main() {
    let a = parse_args();

    let exe = match a.get("exe") {
        Some(e) => PathBuf::from(e),
        None => { usage(); std::process::exit(2); }
    };
    if !exe.exists() {
        eprintln!("ERROR: executable not found: {}", exe.display());
        std::process::exit(3);
    }

    let stem = app_stem(&exe);
    let data_root = a
        .get("data-root")
        .map(PathBuf::from)
        .unwrap_or_else(|| local_app_data().join("CloneLauncher").join(&stem));

    if a.contains_key("list") {
        list_clones(&data_root, &stem);
        return;
    }

    let count: usize = a.get("count").and_then(|v| v.parse().ok()).unwrap_or(2).max(1);
    let prefix = a.get("name-prefix").cloned().unwrap_or_default();
    let extra: Vec<String> = a
        .get("extra-args")
        .map(|s| s.split_whitespace().map(|x| x.to_string()).collect())
        .unwrap_or_default();

    std::fs::create_dir_all(&data_root).ok();

    println!("Cloning {} into {} isolated instance(s)", stem, count);
    println!("Data root: {}", data_root.display());

    for n in 1..=count {
        let label = if prefix.is_empty() { format!("instance{}", n) } else { format!("{}{}", prefix, n) };
        let dir = data_root.join(&label);
        std::fs::create_dir_all(&dir).ok();

        let mut cmd = Command::new(&exe);
        cmd.arg(format!("--user-data-dir={}", dir.display()));
        for e in &extra { cmd.arg(e); }
        cmd.env("APPDATA", &dir);
        cmd.env("LOCALAPPDATA", &dir);
        cmd.env("AMINCLONER_PROFILE", &dir);
        cmd.current_dir(&dir);

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const DETACHED_PROCESS: u32 = 0x00000008;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
            cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
        }

        match cmd.spawn() {
            Ok(child) => println!("  [{}] launched pid={}  data={}", label, child.id(), dir.display()),
            Err(e) => eprintln!("  [{}] FAILED to launch: {}", label, e),
        }
    }
}

fn list_clones(data_root: &Path, stem: &str) {
    println!("Existing clones of {}:", stem);
    if !data_root.exists() {
        println!("  (none yet)");
        return;
    }
    let rd = match std::fs::read_dir(data_root) { Ok(r) => r, Err(_) => return };
    let mut any = false;
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let count_file = p.join("launchcount.txt");
            let c = std::fs::read_to_string(&count_file)
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map(|v| v.to_string())
                .unwrap_or_else(|| "n/a".into());
            println!("  {} -> launches: {}", p.file_name().unwrap().to_string_lossy(), c);
            any = true;
        }
    }
    if !any { println!("  (none yet)"); }
}

fn usage() {
    eprintln!("CloneLauncher — clone any Windows app into isolated instances\n");
    eprintln!("Usage: CloneLauncher.exe <path-to-exe> [options]");
    eprintln!("  --count N            number of instances (default 2)");
    eprintln!("  --data-root DIR      base folder for per-instance data");
    eprintln!("  --name-prefix STR    label prefix for clones");
    eprintln!("  --extra-args \"...\"  extra args passed to each instance");
    eprintln!("  --list               show existing clones + launch counts");
}

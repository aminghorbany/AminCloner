# ARCHITECTURE.md â€” AminCloner

## Overview
AminCloner is a Windows desktop application that enables multi-instance execution of any Windows application with isolated persistent data profiles.

## Tech Stack
- **Backend**: Rust (Tauri 2)
- **Frontend**: React 19 + TypeScript + Tailwind CSS
- **Database**: SQLite (bundled via rusqlite)
- **Process Management**: Windows API (windows crate)
- **Desktop Integration**: Shell COM (shortcuts), DPAPI (secrets)

## Architecture Layers

```
â”Œâ”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”
â”‚  React UI (Tauri WebView)                   â”‚
â”‚  Pages: Dashboard, Applications, Instances, â”‚
â”‚         Accounts, Backups, Settings         â”‚
â”œâ”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”¤
â”‚  Tauri IPC Bridge (invoke commands)         â”‚
â”œâ”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”¤
â”‚  Rust Backend                               â”‚
â”‚  â”œâ”€â”€ commands/    â†’ Tauri command handlers  â”‚
â”‚  â”œâ”€â”€ db.rs        â†’ SQLite data layer       â”‚
â”‚  â”œâ”€â”€ isolation/   â†’ Isolation strategies    â”‚
â”‚  â”œâ”€â”€ process/     â†’ Process management      â”‚
â”‚  â””â”€â”€ utils/       â†’ Icons, shortcuts, misc  â”‚
â”œâ”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”¤
â”‚  Windows API                                â”‚
â”‚  â”œâ”€â”€ Process creation/termination           â”‚
â”‚  â”œâ”€â”€ Environment variable injection         â”‚
â”‚  â”œâ”€â”€ Shell (shortcuts)                      â”‚
â”‚  â””â”€â”€ DPAPI (secret storage)                 â”‚
â””â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”€â”˜
```

## Isolation Strategies

### Strategy A: Profile-based (Electron/Chromium apps)
- Detects Electron apps via directory markers (resources/, locales/)
- Injects `--user-data-dir=<profile_path>` argument
- Each instance gets its own Chromium user data directory

### Strategy B: Environment Redirection
- Process-specific env vars: APPDATA, LOCALAPPDATA, USERPROFILE, TEMP
- Creates per-instance subdirectories for each
- Does NOT modify global system environment
- Works with apps that read data from standard Windows paths

### Strategy C: Sandboxie Plus Integration
- Detects Sandboxie installation
- Creates named sandbox per instance: `AminCloner_<profile_id>`
- Launches via `Start.exe /box:<name> <exe> <args>`
- Sandbox data persists between launches

### Strategy D: Windows User Isolation (Planned)
- Separate Windows user accounts
- Requires elevated permissions
- Full isolation including registry and Credential Manager

## Data Model

### Tables
- **applications**: Registered target apps (exe path, icon, name)
- **instances**: Per-instance config (profile path, strategy, args, env)
- **backups**: Snapshot records (path, size, timestamp)
- **settings**: Key-value app config

### Profile Storage
```
%APPDATA%/AminCloner/
â”œâ”€â”€ AminCloner.db       (SQLite)
â”œâ”€â”€ profiles/
â”‚   â”œâ”€â”€ <uuid-1>/          (per-instance data)
â”‚   â”œâ”€â”€ <uuid-2>/
â”‚   â””â”€â”€ ...
â”œâ”€â”€ backups/
â”‚   â”œâ”€â”€ <uuid>/
â”‚   â””â”€â”€ ...
â”œâ”€â”€ icons/
â”‚   â””â”€â”€ ...
â””â”€â”€ logs/
    â””â”€â”€ ...
```

## Process Management
- `ProcessManager` tracks spawned children by instance ID
- Windows API `OpenProcess`/`GetExitCodeProcess` for alive detection
- `DETACHED_PROCESS` flag for independent lifetime
- Graceful termination via `TerminateProcess`

## Security
- No credential extraction from target apps
- DPAPI for AminCloner's own secrets
- No external network communication
- Structured logging with secret redaction
- Profiles persist independently of app lifecycle

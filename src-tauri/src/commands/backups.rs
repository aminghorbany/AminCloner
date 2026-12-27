use tauri::State;
use crate::AppState;
use crate::db::Backup;
use std::path::PathBuf;
use uuid::Uuid;

#[tauri::command]
pub fn create_backup(
    state: State<AppState>,
    instance_id: String,
    label: Option<String>,
) -> Result<Backup, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let inst = db.get_instance(&instance_id)
        .map_err(|e| e.to_string())?
        .ok_or("Instance not found")?;

    let backups_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AminCloner")
        .join("backups");
    std::fs::create_dir_all(&backups_dir).map_err(|e| e.to_string())?;

    let backup_id = Uuid::new_v4().to_string();
    let backup_name = format!("{}_{}", backup_id, instance_id);
    let backup_path = backups_dir.join(&backup_name);

    // Copy profile directory to backup
    let src = PathBuf::from(&inst.profile_path);
    if !src.exists() {
        return Err("Profile directory does not exist".to_string());
    }
    copy_dir_recursive(&src, &backup_path)?;

    let size = dir_size(&backup_path)?;

    let backup = db.add_backup(
        &instance_id,
        &backup_path.to_string_lossy(),
        size as i64,
        label.as_deref(),
    ).map_err(|e| e.to_string())?;

    Ok(backup)
}

#[tauri::command]
pub fn list_backups(
    state: State<AppState>,
    instance_id: Option<String>,
) -> Result<Vec<Backup>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.list_backups(instance_id.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn restore_backup(
    state: State<AppState>,
    backup_id: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;

    let backups = db.list_backups(None).map_err(|e| e.to_string())?;
    let backup = backups.iter().find(|b| b.id == backup_id)
        .ok_or("Backup not found")?
        .clone();

    let inst = db.get_instance(&backup.instance_id)
        .map_err(|e| e.to_string())?
        .ok_or("Instance not found")?;

    let profile_path = PathBuf::from(&inst.profile_path);
    let backup_path = PathBuf::from(&backup.backup_path);

    if !backup_path.exists() {
        return Err("Backup files not found on disk".to_string());
    }

    // Remove current profile and restore from backup
    if profile_path.exists() {
        std::fs::remove_dir_all(&profile_path).map_err(|e| e.to_string())?;
    }
    copy_dir_recursive(&backup_path, &profile_path)?;

    Ok(())
}

#[tauri::command]
pub fn delete_backup(
    state: State<AppState>,
    id: String,
) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;

    let backups = db.list_backups(None).map_err(|e| e.to_string())?;
    if let Some(backup) = backups.iter().find(|b| b.id == id) {
        let path = PathBuf::from(&backup.backup_path);
        if path.exists() {
            std::fs::remove_dir_all(&path).ok();
        }
    }

    db.delete_backup(&id).map_err(|e| e.to_string())
}

fn copy_dir_recursive(src: &PathBuf, dst: &PathBuf) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let file_type = entry.file_type().map_err(|e| e.to_string())?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            std::fs::copy(&src_path, &dst_path).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn dir_size(path: &PathBuf) -> Result<u64, String> {
    let mut total = 0u64;
    if path.is_file() {
        return Ok(path.metadata().map(|m| m.len()).unwrap_or(0));
    }
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                total += dir_size(&p).unwrap_or(0);
            } else if let Ok(meta) = p.metadata() {
                total += meta.len();
            }
        }
    }
    Ok(total)
}

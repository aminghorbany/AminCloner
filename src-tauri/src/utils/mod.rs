pub mod icons;

pub fn get_exe_version(exe_path: &str) -> Result<String, String> {
    let path = std::path::Path::new(exe_path);
    if let Ok(meta) = path.metadata() {
        if let Ok(modified) = meta.modified() {
            let dt: chrono::DateTime<chrono::Utc> = modified.into();
            return Ok(dt.format("%Y.%m.%d").to_string());
        }
    }
    Err("Could not determine version".to_string())
}

pub fn get_exe_company(_exe_path: &str) -> Result<String, String> {
    Err("Not implemented".to_string())
}

pub fn get_exe_description(_exe_path: &str) -> Result<String, String> {
    Err("Not implemented".to_string())
}

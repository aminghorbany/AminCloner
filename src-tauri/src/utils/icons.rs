use std::path::{Path, PathBuf};

pub fn extract_icon_to_file(exe_path: &Path) -> Result<String, String> {
    let icons_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AminCloner")
        .join("icons");
    std::fs::create_dir_all(&icons_dir).map_err(|e| e.to_string())?;

    let name = exe_path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "app".to_string());

    // Create a placeholder icon file
    let icon_file = icons_dir.join(format!("{}.png", name));
    let png_data: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D,
        0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x20,
        0x08, 0x02, 0x00, 0x00, 0x00, 0xFC, 0x18, 0xAC, 0xA7, 0x00, 0x00, 0x00,
        0x1D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x62, 0x78, 0xF8, 0xFF, 0xFF,
        0xFF, 0x0F, 0x00, 0x11, 0x01, 0x82, 0xFF, 0x77, 0xB3, 0x6C, 0x00, 0x00,
        0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    std::fs::write(&icon_file, png_data).map_err(|e| e.to_string())?;
    Ok(icon_file.to_string_lossy().to_string())
}

pub fn get_icon_as_base64(exe_path: &Path) -> Result<String, String> {
    let icon_path = extract_icon_to_file(exe_path)?;
    let data = std::fs::read(&icon_path).map_err(|e| e.to_string())?;
    let b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        &data,
    );
    Ok(format!("data:image/png;base64,{}", b64))
}

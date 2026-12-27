#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// CloneDemo — a tiny Windows GUI app that proves multi-instance data isolation.
// It reads its data directory from --user-data-dir=<path> (Chromium/Electron style)
// or the AMINCLONER_PROFILE environment variable, keeps an INDEPENDENT launch
// counter inside that directory, and shows it in a window. Launch it twice with two
// different data dirs and each window shows its own persistent count.

use std::path::PathBuf;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, DrawTextW, EndPaint, GetStockObject, PAINTSTRUCT,
    WHITE_BRUSH, DT_LEFT, DT_TOP, DT_WORDBREAK, HBRUSH,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW, LoadCursorW,
    PostQuitMessage, RegisterClassExW, ShowWindow, TranslateMessage,
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, MSG, SW_SHOW,
    WM_DESTROY, WM_PAINT, WNDCLASSEXW, WS_OVERLAPPEDWINDOW, WINDOW_EX_STYLE,
    IDC_ARROW,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

// Resolve the isolated data directory for this instance.
fn resolve_data_dir() -> PathBuf {
    // 1) --user-data-dir=<path>
    for arg in std::env::args() {
        if let Some(rest) = arg.strip_prefix("--user-data-dir=") {
            if !rest.is_empty() {
                return PathBuf::from(rest);
            }
        }
    }
    // 2) AMINCLONER_PROFILE env (set by AminCloner)
    if let Ok(p) = std::env::var("AMINCLONER_PROFILE") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    // 3) fallback: a default folder under LOCALAPPDATA
    let mut d = dirs_lite_local_app_data();
    d.push("CloneDemo");
    d.push("default");
    d
}

fn dirs_lite_local_app_data() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
}

fn read_count(path: &PathBuf) -> u64 {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0)
}

// Global body text drawn in WM_PAINT (single-threaded app, so this is safe).
static mut BODY: Vec<u16> = Vec::new();

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rect = RECT::default();
            GetClientRect(hwnd, &mut rect);
            rect.left += 14;
            rect.top += 12;
            let body = &mut *std::ptr::addr_of_mut!(BODY);
            DrawTextW(hdc, body.as_mut_slice(), &mut rect, DT_LEFT | DT_TOP | DT_WORDBREAK);
            EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    let data_dir = resolve_data_dir();
    std::fs::create_dir_all(&data_dir).ok();
    let count_file = data_dir.join("launchcount.txt");
    let count = read_count(&count_file) + 1;
    std::fs::write(&count_file, count.to_string()).ok();

    let pid = std::process::id();
    let label = data_dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "instance".to_string());

    let body = format!(
        "CloneDemo\n\
         Instance: {}\n\
         PID: {}\n\
         Data directory:\n{}\n\n\
         This instance has been launched {} time(s).\n\
         (Each clone keeps its own independent, persistent count.)",
        label,
        pid,
        data_dir.display(),
        count
    );

    let title = wide(&format!("CloneDemo — {}", label));
    let class_name = wide("CloneDemoWindow");

    unsafe {
        std::ptr::write(std::ptr::addr_of_mut!(BODY), wide(&body));

        let hinst = GetModuleHandleW(PCWSTR::null()).unwrap();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap(),
            hbrBackground: HBRUSH(GetStockObject(WHITE_BRUSH).0),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            520,
            300,
            None,
            None,
            hinst,
            None,
        )
        .unwrap();

        ShowWindow(hwnd, SW_SHOW);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

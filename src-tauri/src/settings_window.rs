// settings_window.rs
// 设置窗口：完整的 6 面板配置 UI，按 Ctrl+Shift+, 弹出。
// 单例：若已存在则聚焦。

use crate::config::Config;
use tauri::{AppHandle, Manager};
use tauri::WebviewWindowBuilder;

pub fn show_settings(app: &AppHandle, _cfg: &Config) {
    if let Some(existing) = app.get_webview_window("settings") {
        let _ = existing.show();
        let _ = existing.set_focus();
        return;
    }

    let monitor = match app.primary_monitor().ok().flatten() {
        Some(m) => m,
        None => return,
    };
    let scale = monitor.scale_factor();
    let screen_w = monitor.size().width as f64 / scale;
    let screen_h = monitor.size().height as f64 / scale;
    let width = 760.0;
    let height = 540.0;
    let x = (screen_w - width) / 2.0;
    let y = (screen_h - height) / 2.0;

    let win = match WebviewWindowBuilder::new(app, "settings", tauri::WebviewUrl::App("settings.html".into()))
        .title("CacheZone 设置")
        .inner_size(width, height)
        .position(x, y)
        .decorations(true)
        .transparent(false)
        .always_on_top(false)
        .skip_taskbar(false)
        .resizable(false)
        .focused(true)
        .shadow(true)
        .visible(true)
        .build()
    {
        Ok(w) => w,
        Err(e) => {
            eprintln!("[settings] create failed: {:?}", e);
            return;
        }
    };
    let _ = win.set_focus();
}

pub fn close_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.close();
    }
}

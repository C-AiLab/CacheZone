// menu_window.rs
// 取出菜单：跟随鼠标右下角的无边框透明窗口，加载 menu.html。
// 每次按 Ctrl+Shift+V 重新创建（关闭旧的）。

use crate::config::Config;
use tauri::{AppHandle, Manager};
use tauri::WebviewWindowBuilder;

pub fn show_menu(app: &AppHandle, cfg: &Config) {
    // 若已存在则关闭重建
    if let Some(existing) = app.get_webview_window("menu") {
        let _ = existing.close();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    let monitor = match app.primary_monitor().ok().flatten() {
        Some(m) => m,
        None => return,
    };
    let scale = monitor.scale_factor();
    let cursor = match app.cursor_position() {
        Ok(p) => p,
        Err(_) => return,
    };
    let mut lx = cursor.x / scale + 12.0;
    let mut ly = cursor.y / scale + 16.0;

    let width = cfg.menu_width as f64;
    let height = (cfg.menu_max_items * cfg.menu_item_height + 36) as f64; // 36 = footer 高度
    let screen_w = monitor.size().width as f64 / scale;
    let screen_h = monitor.size().height as f64 / scale;

    // 越界回弹：保证菜单完整出现在屏幕内
    if lx + width > screen_w {
        lx = screen_w - width - 4.0;
    }
    if ly + height > screen_h {
        ly = screen_h - height - 4.0;
    }
    if lx < 0.0 { lx = 0.0; }
    if ly < 0.0 { ly = 0.0; }

    let win = match WebviewWindowBuilder::new(app, "menu", tauri::WebviewUrl::App("menu.html".into()))
        .title("")
        .inner_size(width, height)
        .position(lx, ly)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(true)
        .shadow(false)
        .visible(true)
        .build()
    {
        Ok(w) => w,
        Err(e) => {
            eprintln!("[menu] create failed: {:?}", e);
            return;
        }
    };
    let _ = win.set_focus();
}

pub fn close_menu(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("menu") {
        let _ = w.close();
    }
}

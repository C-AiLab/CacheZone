// toast.rs
// 瞬时提示窗口：在指定坐标显示一行文字，约 1 秒后自动关闭。
// 用于"已缓存"、"已取出 - Ctrl+V 放置"等反馈。

use std::sync::atomic::{AtomicU32, Ordering};
use tauri::AppHandle;
use tauri::WebviewWindowBuilder;

static TOAST_SEQ: AtomicU32 = AtomicU32::new(0);

pub fn show_at_cursor(app: &AppHandle, message: &str) {
    let scale = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| m.scale_factor())
        .unwrap_or(1.0);
    let cursor = match app.cursor_position() {
        Ok(p) => p,
        Err(_) => return,
    };
    let lx = (cursor.x / scale + 12.0) as i32;
    let ly = (cursor.y / scale + 18.0) as i32;
    show_at(app, lx, ly, message);
}

pub fn show_at(app: &AppHandle, x: i32, y: i32, message: &str) {
    let label = format!("toast-{}", TOAST_SEQ.fetch_add(1, Ordering::SeqCst));
    // JSON 编码消息，安全注入 JS
    let js_msg = serde_json::to_string(message).unwrap_or_else(|_| "\"\"".to_string());

    let win = match WebviewWindowBuilder::new(app, &label, tauri::WebviewUrl::App("toast.html".into()))
        .title("")
        .inner_size(220.0, 36.0)
        .position(x as f64, y as f64)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .shadow(false)
        .visible(false)
        .build()
    {
        Ok(w) => w,
        Err(e) => {
            eprintln!("[toast] create failed: {:?}", e);
            return;
        }
    };

    let win_clone = win.clone();
    std::thread::spawn(move || {
        // 等一帧让 webview 准备好
        std::thread::sleep(std::time::Duration::from_millis(40));
        let js = format!("window.__showToast && window.__showToast({});", js_msg);
        let _ = win_clone.eval(&js);
        let _ = win_clone.show();
        std::thread::sleep(std::time::Duration::from_millis(900));
        let _ = win_clone.close();
    });
}

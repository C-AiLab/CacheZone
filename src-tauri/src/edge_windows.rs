// edge_windows.rs
// 在屏幕的 上/左/右 三条边各创建一个隐形窗口（默认 6px 完全透明），
// 拖入文件悬停时扩展到 20px + 蓝色发光（无文字提示），
// 松手时蓝转绿 120ms 然后回到被动状态。
// 底边默认禁用，避免和任务栏冲突。

use crate::config::Config;
use crate::store::Store;
use std::sync::Arc;
use tauri::{AppHandle, LogicalSize, Manager, PhysicalPosition, WebviewWindow};
use tauri::WebviewWindowBuilder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    Top,
    Left,
    Right,
    Bottom,
}

impl Edge {
    fn label(self) -> &'static str {
        match self {
            Edge::Top => "edge-top",
            Edge::Left => "edge-left",
            Edge::Right => "edge-right",
            Edge::Bottom => "edge-bottom",
        }
    }
}

pub fn create_all(app: &AppHandle, cfg: &Config) -> Vec<WebviewWindow> {
    let mut windows = vec![];
    let primary = match app.primary_monitor().ok().flatten() {
        Some(m) => m,
        None => return windows,
    };
    let scale = primary.scale_factor();
    let pw = primary.size().width;
    let ph = primary.size().height;
    let lw = pw as f64 / scale;
    let lh = ph as f64 / scale;
    let t = cfg.edge_thickness as f64;
    let edges_enabled = cfg.edges_enabled.clone();

    let wanted: Vec<(Edge, bool)> = vec![
        (Edge::Top, edges_enabled.top),
        (Edge::Left, edges_enabled.left),
        (Edge::Right, edges_enabled.right),
        (Edge::Bottom, edges_enabled.bottom),
    ];

    for (edge, enabled) in wanted {
        if !enabled {
            continue;
        }
        let (x, y, w, h) = match edge {
            Edge::Top => (0.0, 0.0, lw, t),
            Edge::Left => (0.0, 0.0, t, lh),
            Edge::Right => (lw - t, 0.0, t, lh),
            Edge::Bottom => (0.0, lh - t, lw, t),
        };
        let label = edge.label();
        // 如果已存在先销毁
        if let Some(old) = app.get_webview_window(label) {
            let _ = old.close();
        }
        let win = match WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::App("edge.html".into()))
            .title("")
            .inner_size(w, h)
            .position(x, y)
            .decorations(false)
            .transparent(true)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false)
            .shadow(false)
            .visible(true)
            .build()
        {
            Ok(w) => w,
            Err(e) => {
                eprintln!("[edge] create {:?} failed: {:?}", edge, e);
                continue;
            }
        };
        windows.push(win);
    }
    windows
}

/// 苏醒：扩展到 awake_thickness + 蓝色发光。无文字。
pub fn awake(app: &AppHandle, edge: Edge, cfg: &Config) {
    let Some(win) = app.get_webview_window(edge.label()) else {
        return;
    };
    let primary = match app.primary_monitor().ok().flatten() {
        Some(m) => m,
        None => return,
    };
    let scale = primary.scale_factor();
    let pw = primary.size().width as f64 / scale;
    let ph = primary.size().height as f64 / scale;
    let awake_t = cfg.edge_awake_thickness as f64;

    let (x, y, w, h) = match edge {
        Edge::Top => (0.0, 0.0, pw, awake_t),
        Edge::Left => (0.0, 0.0, awake_t, ph),
        Edge::Right => (pw - awake_t, 0.0, awake_t, ph),
        Edge::Bottom => (0.0, ph - awake_t, pw, awake_t),
    };
    let _ = win.set_size(LogicalSize::new(w, h));
    let _ = win.set_position(tauri::LogicalPosition::new(x, y));
    let _ = win.eval("window.__edgeAwake && window.__edgeAwake(true)");
}

/// 回到被动状态：缩回 edge_thickness + 移除发光。
pub fn sleep(app: &AppHandle, edge: Edge, cfg: &Config) {
    let Some(win) = app.get_webview_window(edge.label()) else {
        return;
    };
    let primary = match app.primary_monitor().ok().flatten() {
        Some(m) => m,
        None => return,
    };
    let scale = primary.scale_factor();
    let pw = primary.size().width as f64 / scale;
    let ph = primary.size().height as f64 / scale;
    let passive_t = cfg.edge_thickness as f64;

    let (x, y, w, h) = match edge {
        Edge::Top => (0.0, 0.0, pw, passive_t),
        Edge::Left => (0.0, 0.0, passive_t, ph),
        Edge::Right => (pw - passive_t, 0.0, passive_t, ph),
        Edge::Bottom => (0.0, ph - passive_t, pw, passive_t),
    };
    let _ = win.set_size(LogicalSize::new(w, h));
    let _ = win.set_position(tauri::LogicalPosition::new(x, y));
    let _ = win.eval("window.__edgeAwake && window.__edgeAwake(false)");
}

/// 松手瞬间的视觉反馈：蓝色转绿色，120ms 后回到被动状态。
pub fn drop_flash(app: &AppHandle, edge: Edge, cfg: &Config) {
    if let Some(win) = app.get_webview_window(edge.label()) {
        let _ = win.eval("window.__edgeDrop && window.__edgeDrop()");
    }
    let app_clone = app.clone();
    let cfg_clone = cfg.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(120));
        sleep(&app_clone, edge, &cfg_clone);
    });
}

/// 解析 DragDrop 事件里的 label，返回它属于哪条边。
pub fn edge_from_label(label: &str) -> Option<Edge> {
    match label {
        "edge-top" => Some(Edge::Top),
        "edge-left" => Some(Edge::Left),
        "edge-right" => Some(Edge::Right),
        "edge-bottom" => Some(Edge::Bottom),
        _ => None,
    }
}

/// 处理 DragDrop::Drop：把拖入的文件存入缓存区，触发蓝→绿→消失的视觉反馈。
/// 不显示 toast、不显示文字提示。
pub fn handle_drop(
    app: &AppHandle,
    paths: Vec<String>,
    _pos: PhysicalPosition<f64>,
    edge: Edge,
    cfg: &Config,
) {
    let store = match app.try_state::<Arc<Store>>() {
        Some(s) => s.inner().clone(),
        None => return,
    };
    for p in &paths {
        let _ = store.add_file(std::path::Path::new(p), "");
    }
    drop_flash(app, edge, cfg);
}

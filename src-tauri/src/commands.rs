// commands.rs
// Tauri IPC 命令，前端通过 window.__TAURI__.core.invoke('xxx', { args }) 调用。

use crate::config::Config;
use crate::store::{Item, Store};
use crate::{menu_window, settings_window, toast};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

/// 跨平台 clipboard 模块别名
#[cfg(windows)]
mod cb {
    pub use crate::clipboard_win::*;
}
#[cfg(not(windows))]
mod cb {
    pub use crate::clipboard_stub::*;
}

#[tauri::command]
pub fn list_recent(store: State<'_, Arc<Store>>, limit: Option<u32>) -> Vec<Item> {
    store.list_recent(limit.unwrap_or(10))
}

#[tauri::command]
pub fn delete_item(store: State<'_, Arc<Store>>, id: String) -> bool {
    store.delete(&id);
    true
}

#[tauri::command]
pub fn clear_all(store: State<'_, Arc<Store>>) -> usize {
    store.clear_all()
}

#[tauri::command]
pub fn retrieve_items(
    app: AppHandle,
    store: State<'_, Arc<Store>>,
    ids: Vec<String>,
    force_zip: Option<bool>,
) -> bool {
    let force = force_zip.unwrap_or(false);
    // 单选且不强制 zip：按类型决定动作
    if ids.len() == 1 && !force {
        if let Some(item) = store.get_item(&ids[0]) {
            store.touch(&item.id);
            if item.kind == "text" {
                if let Ok(text) = std::fs::read_to_string(&item.path) {
                    let ok = cb::set_text_on_clipboard(&text);
                    toast::show_at_cursor(&app, "已取出文本 · Ctrl+V 粘贴");
                    return ok;
                }
            } else {
                let ok = cb::set_files_on_clipboard(&[item.path.clone()]);
                toast::show_at_cursor(&app, "已取出 · Ctrl+V 放置");
                return ok;
            }
        }
        return false;
    }

    // 多选 或 强制 zip：打包成 zip 再写剪贴板
    if let Some(zip_path) = store.make_zip(&ids) {
        for id in &ids {
            store.touch(id);
        }
        let path_str = zip_path.to_string_lossy().to_string();
        let ok = cb::set_files_on_clipboard(&[path_str]);
        toast::show_at_cursor(&app, "已取出 zip · Ctrl+V 放置");
        return ok;
    }
    false
}

#[tauri::command]
pub fn zip_items(store: State<'_, Arc<Store>>, ids: Vec<String>) -> Option<String> {
    store.make_zip(&ids).map(|p| p.to_string_lossy().to_string())
}

/// 真 OLE 拖出：从菜单项按住鼠标拖到任意窗口。
/// 在独立线程跑 DoDragDrop（阻塞模态调用）。
#[tauri::command]
pub fn start_drag_out(store: State<'_, Arc<Store>>, ids: Vec<String>) -> bool {
    let paths: Vec<String> = ids
        .iter()
        .filter_map(|id| store.get_item(id).map(|item| item.path))
        .collect();
    if paths.is_empty() {
        return false;
    }
    // 单选直接拖文件；多选拖多个文件（CF_HDROP 支持多文件）
    // 如果用户想 zip，应走 retrieve_items(forceZip=true) 路径
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            crate::ole_drag::start_ole_drag(paths);
        }
        #[cfg(not(windows))]
        {
            let _ = paths;
        }
    });
    true
}

#[tauri::command]
pub fn close_menu(app: AppHandle) {
    menu_window::close_menu(&app);
}

#[tauri::command]
pub fn close_settings(app: AppHandle) {
    settings_window::close_settings(&app);
}

/// 缓存当前剪贴板内容：自动检测类型，优先存文件（CF_HDROP），其次存文本。
/// 这是 lib.rs 的 Ctrl+Shift+C handler 和 Tauri 命令共用的核心逻辑。
pub fn cache_clipboard_impl(app: &AppHandle, store: &Store) -> bool {
    // 优先：剪贴板里有文件（用户在 Explorer Ctrl+C 复制了文件）
    if let Some(paths) = cb::get_clipboard_files() {
        if !paths.is_empty() {
            let mut added = 0;
            for p in &paths {
                if store.add_file(std::path::Path::new(p), "").is_some() {
                    added += 1;
                }
            }
            if added > 0 {
                toast::show_at_cursor(app, &format!("已缓存 {} 个文件", added));
                return true;
            }
        }
    }

    // 其次：纯文本
    if let Some(text) = cb::get_clipboard_text() {
        if !text.is_empty() && store.add_text(&text, "").is_some() {
            toast::show_at_cursor(app, "已缓存文本");
            return true;
        }
    }

    toast::show_at_cursor(app, "剪贴板无内容");
    false
}

/// Tauri 命令包装（设置面板或前端按钮可调）
#[tauri::command]
pub fn cache_clipboard(app: AppHandle, store: State<'_, Arc<Store>>) -> bool {
    cache_clipboard_impl(&app, &store)
}

/// 读取当前配置（前端设置面板初始化用）。
#[tauri::command]
pub fn get_config(app: AppHandle) -> Config {
    let cfg = app.state::<std::sync::Mutex<Config>>();
    let cfg = cfg.lock().unwrap();
    cfg.clone()
}

/// 保存配置（前端设置面板"应用"按钮调用）。
#[tauri::command]
pub fn save_config(app: AppHandle, config: Config) -> bool {
    {
        let cfg = app.state::<std::sync::Mutex<Config>>();
        let mut cfg = cfg.lock().unwrap();
        *cfg = config.clone();
    }
    config.save().is_ok()
}

/// 查询当前缓存统计（已用空间 / 条目数 / 容量上限）。
#[tauri::command]
pub fn get_stats(app: AppHandle) -> Stats {
    let store = app.state::<Arc<Store>>();
    let cfg = app.state::<std::sync::Mutex<Config>>();
    let cfg = cfg.lock().unwrap();
    Stats {
        total_size: store.total_size(),
        total_count: store.total_count(),
        max_total_size: cfg.max_total_size_mb * 1024 * 1024,
        items_dir: cfg.items_dir().to_string_lossy().to_string(),
    }
}

#[derive(serde::Serialize)]
pub struct Stats {
    pub total_size: u64,
    pub total_count: u64,
    pub max_total_size: u64,
    pub items_dir: String,
}

/// 重新创建边缘窗口（配置变更后调用）。
#[tauri::command]
pub fn rebuild_edges(app: AppHandle) -> bool {
    let cfg = app.state::<std::sync::Mutex<Config>>();
    let cfg = cfg.lock().unwrap().clone();
    crate::edge_windows::create_all(&app, &cfg);
    true
}

/// 打开存储目录（用户在设置里点"打开文件夹"用）。
#[tauri::command]
pub fn open_items_dir(app: AppHandle) -> bool {
    let cfg = app.state::<std::sync::Mutex<Config>>();
    let cfg = cfg.lock().unwrap();
    let path = cfg.items_dir();
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(path)
            .spawn()
            .is_ok()
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}

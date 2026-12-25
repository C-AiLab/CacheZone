// lib.rs
// 应用入口：注册插件、热键、状态、窗口事件；启动时创建边缘窗口。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod config;
mod edge_windows;
mod menu_window;
mod ole_drag;
mod settings_window;
mod store;
mod toast;

#[cfg(windows)]
mod clipboard_win;
#[cfg(not(windows))]
mod clipboard_stub;

use crate::config::Config;
use crate::store::Store;
use std::sync::{Arc, Mutex};
use tauri::{Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (cfg, _cfg_path) = Config::load();
    let cfg_for_state = cfg.clone();
    let cfg_for_setup = cfg.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state != ShortcutState::Pressed {
                        return;
                    }
                    let mods = shortcut.mods;
                    let key = shortcut.key;

                    // Ctrl+Shift+... 系列
                    let is_ctrl_shift = mods.contains(Modifiers::CONTROL) && mods.contains(Modifiers::SHIFT);
                    if !is_ctrl_shift {
                        return;
                    }

                    // 从共享状态里取最新配置（虽然按键已注册，仍可读取配置做后续处理）
                    let _cfg_state = app.state::<Mutex<Config>>();

                    match key {
                        Code::KeyV => {
                            // 取出菜单
                            let cfg = _cfg_state.lock().unwrap().clone();
                            menu_window::show_menu(app, &cfg);
                        }
                        Code::KeyC => {
                            // 缓存当前剪贴板（自动检测：文件优先 → 文本）
                            let store = match app.try_state::<Arc<Store>>() {
                                Some(s) => s.inner().clone(),
                                None => return,
                            };
                            commands::cache_clipboard_impl(app, &store);
                        }
                        Code::Comma => {
                            // 打开设置
                            let cfg = _cfg_state.lock().unwrap().clone();
                            settings_window::show_settings(app, &cfg);
                        }
                        Code::KeyQ => {
                            // 退出
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .build(),
        )
        .manage(Arc::new(Store::new(&cfg_for_state).expect("init store")))
        .manage(Mutex::new(cfg_for_state.clone()))
        .invoke_handler(tauri::generate_handler![
            commands::list_recent,
            commands::delete_item,
            commands::retrieve_items,
            commands::zip_items,
            commands::start_drag_out,
            commands::close_menu,
            commands::close_settings,
            commands::cache_clipboard,
            commands::get_config,
            commands::save_config,
            commands::get_stats,
            commands::rebuild_edges,
            commands::open_items_dir,
            commands::clear_all,
        ])
        .setup(move |app| {
            // 单实例锁：lockfile
            #[cfg(windows)]
            {
                use std::fs::OpenOptions;
                use std::os::windows::fs::OpenOptionsExt;
                let lock_path = app
                    .path()
                    .app_data_dir()
                    .unwrap_or_else(|_| std::path::PathBuf::from("."))
                    .join("cachezone.lock");
                if let Some(parent) = lock_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                // FILE_SHARE_NONE 打开即锁：第二个进程会失败
                match OpenOptions::new()
                    .write(true)
                    .create(true)
                    .share_mode(0)
                    .open(&lock_path)
                {
                    Ok(_) => {}
                    Err(_) => {
                        eprintln!("[cachezone] another instance is running, exit.");
                        app.exit(1);
                        return Ok(());
                    }
                }
            }

            // 注册全局热键
            let app_handle = app.handle().clone();
            register_hotkeys(&app_handle, &cfg_for_setup);

            // 创建边缘窗口（延迟一帧，等 webview 准备好）
            let handle = app.handle().clone();
            let cfg_clone = cfg_for_setup.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(100));
                edge_windows::create_all(&handle, &cfg_clone);
            });

            Ok(())
        })
        .on_window_event(move |window, event| {
            let label = window.label().to_string();
            // 边缘窗口的 DragDrop 事件
            if label.starts_with("edge-") {
                if let WindowEvent::DragDrop(drag) = event {
                    use tauri::DragDropEvent;
                    let app = window.app_handle();
                    let cfg_state = app.state::<Mutex<Config>>();
                    let cfg = cfg_state.lock().unwrap().clone();
                    match drag {
                        DragDropEvent::Enter { .. } => {
                            if let Some(edge) = edge_windows::edge_from_label(&label) {
                                edge_windows::awake(app, edge, &cfg);
                            }
                        }
                        DragDropEvent::Leave => {
                            if let Some(edge) = edge_windows::edge_from_label(&label) {
                                edge_windows::sleep(app, edge, &cfg);
                            }
                        }
                        DragDropEvent::Drop { paths, position } => {
                            let path_strs: Vec<String> = paths
                                .iter()
                                .filter_map(|p| p.to_str().map(|s| s.to_string()))
                                .collect();
                            if let Some(edge) = edge_windows::edge_from_label(&label) {
                                edge_windows::handle_drop(app, path_strs, *position, edge, &cfg);
                            }
                        }
                        _ => {}
                    }
                }
            }

            // 菜单窗口失焦自动关闭
            if label == "menu" {
                if let WindowEvent::Focused(false) = event {
                    let app = window.app_handle();
                    menu_window::close_menu(app);
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn register_hotkeys(app: &tauri::AppHandle, cfg: &Config) {
    let shortcuts: &[&str] = &[
        &cfg.hotkey_show_menu,
        &cfg.hotkey_cache_clipboard,
        &cfg.hotkey_open_settings,
        &cfg.hotkey_quit,
    ];
    for s in shortcuts {
        if let Some(sc) = parse_shortcut(s) {
            let _ = app.global_shortcut().register(sc);
        }
    }
}

fn parse_shortcut(s: &str) -> Option<Shortcut> {
    let parts: Vec<&str> = s.split('+').map(|p| p.trim()).collect();
    let mut mods = Modifiers::empty();
    let mut code: Option<Code> = None;
    for p in parts {
        let lower = p.to_lowercase();
        match lower.as_str() {
            "win" | "super" | "meta" => mods |= Modifiers::SUPER,
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "alt" | "option" => mods |= Modifiers::ALT,
            _ => {
                code = Some(parse_code(&lower)?);
            }
        }
    }
    code.map(|c| Shortcut::new(Some(mods), c))
}

fn parse_code(s: &str) -> Option<Code> {
    let c: Code = match s {
        "v" => Code::KeyV,
        "c" => Code::KeyC,
        "q" => Code::KeyQ,
        "b" => Code::KeyB,
        "a" => Code::KeyA,
        "x" => Code::KeyX,
        "z" => Code::KeyZ,
        "comma" => Code::Comma,
        "period" => Code::Period,
        "tab" => Code::Tab,
        "enter" | "return" => Code::Enter,
        "space" => Code::Space,
        "esc" | "escape" => Code::Escape,
        "delete" => Code::Delete,
        "backspace" => Code::Backspace,
        _ => return None,
    };
    Some(c)
}

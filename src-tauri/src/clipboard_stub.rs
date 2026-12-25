// clipboard_stub.rs
// 非 Windows 平台的占位实现，方便在 Linux 沙箱里做语法检查。
// 真实构建只在 Windows 上跑。

#![cfg(not(windows))]

pub fn set_files_on_clipboard(_paths: &[String]) -> bool {
    false
}

pub fn set_text_on_clipboard(_text: &str) -> bool {
    false
}

pub fn get_clipboard_text() -> Option<String> {
    None
}

pub fn clipboard_has_image() -> bool {
    false
}

pub fn get_clipboard_files() -> Option<Vec<String>> {
    None
}

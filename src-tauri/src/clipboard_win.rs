// clipboard_win.rs
// Windows 专用：把一组文件以 CF_HDROP 格式写入系统剪贴板。
// 之后用户在 Explorer / 微信 / 钉钉 / 浏览器上传框按 Ctrl+V 即可粘贴这些文件。
// 也支持写入纯文本（CF_UNICODETEXT）和读取当前剪贴板文本。

#![cfg(windows)]

use std::ffi::OsStr;
use std::iter;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, EnumClipboardFormats, GetClipboardData,
    IsClipboardFormatAvailable, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalFree, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_HDROP, CF_UNICODETEXT};

#[repr(C)]
#[derive(Default)]
struct DropFiles {
    p_files: u32,
    pt_x: i32,
    pt_y: i32,
    f_nc: i32,
    f_wide: i32,
}

const DROPFILES_SIZE: usize = std::mem::size_of::<DropFiles>();

/// 把若干文件路径写入剪贴板（CF_HDROP）。失败返回 false。
pub fn set_files_on_clipboard(paths: &[String]) -> bool {
    if paths.is_empty() {
        return false;
    }
    let mut wide: Vec<u16> = Vec::new();
    for p in paths {
        let abs = std::fs::canonicalize(p)
            .ok()
            .and_then(|p| p.to_str().map(|s| s.to_string()))
            .unwrap_or_else(|| p.clone());
        wide.extend(OsStr::new(&abs).encode_wide());
        wide.push(0);
    }
    wide.push(0); // 双 null 结束

    let total = DROPFILES_SIZE + wide.len() * 2;
    unsafe {
        let h_global = match GlobalAlloc(GMEM_MOVEABLE, total) {
            Ok(h) => h,
            Err(_) => return false,
        };
        let ptr = match GlobalLock(h_global) {
            Ok(p) => p,
            Err(_) => {
                let _ = GlobalFree(h_global);
                return false;
            }
        };
        let header = DropFiles {
            p_files: DROPFILES_SIZE as u32,
            pt_x: 0,
            pt_y: 0,
            f_nc: 0,
            f_wide: 1,
        };
        std::ptr::copy_nonoverlapping(
            &header as *const DropFiles as *const u8,
            ptr as *mut u8,
            DROPFILES_SIZE,
        );
        let wide_bytes: Vec<u8> = wide.iter().flat_map(|w| w.to_le_bytes()).collect();
        std::ptr::copy_nonoverlapping(
            wide_bytes.as_ptr(),
            (ptr as *mut u8).add(DROPFILES_SIZE),
            wide_bytes.len(),
        );
        let _ = GlobalUnlock(h_global);

        if OpenClipboard(None).is_err() {
            let _ = GlobalFree(h_global);
            return false;
        }
        let _ = EmptyClipboard();
        let result = SetClipboardData(CF_HDROP as u32, Some(h_global));
        let _ = CloseClipboard();
        result.is_ok()
    }
}

/// 把纯文本写入剪贴板。
pub fn set_text_on_clipboard(text: &str) -> bool {
    let wide: Vec<u16> = OsStr::new(text)
        .encode_wide()
        .chain(iter::once(0))
        .collect();
    let total = wide.len() * 2;
    unsafe {
        let h_global = match GlobalAlloc(GMEM_MOVEABLE, total) {
            Ok(h) => h,
            Err(_) => return false,
        };
        let ptr = match GlobalLock(h_global) {
            Ok(p) => p,
            Err(_) => {
                let _ = GlobalFree(h_global);
                return false;
            }
        };
        let bytes: Vec<u8> = wide.iter().flat_map(|w| w.to_le_bytes()).collect();
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len());
        let _ = GlobalUnlock(h_global);

        if OpenClipboard(None).is_err() {
            let _ = GlobalFree(h_global);
            return false;
        }
        let _ = EmptyClipboard();
        let result = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(h_global));
        let _ = CloseClipboard();
        result.is_ok()
    }
}

/// 读取当前剪贴板里的文本（CF_UNICODETEXT）。无文本返回 None。
pub fn get_clipboard_text() -> Option<String> {
    unsafe {
        if !IsClipboardFormatAvailable(CF_UNICODETEXT).as_bool() {
            return None;
        }
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result;
        let h = GetClipboardData(CF_UNICODETEXT.0 as u32);
        if h.is_invalid() {
            let _ = CloseClipboard();
            return None;
        }
        let ptr = GlobalLock(h).unwrap_or(std::ptr::null_mut());
        if ptr.is_null() {
            let _ = CloseClipboard();
            return None;
        }
        let mut len = 0;
        while *(ptr as *const u16).add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr as *const u16, len);
        let text = String::from_utf16_lossy(slice);
        let _ = GlobalUnlock(h);
        result = if text.is_empty() { None } else { Some(text) };
        let _ = CloseClipboard();
        result
    }
}

/// 判断当前剪贴板里是否有图片（CF_DIB 或 CF_BITMAP）。
pub fn clipboard_has_image() -> bool {
    use windows::Win32::System::Ole::{CF_DIB, CF_BITMAP};
    unsafe {
        IsClipboardFormatAvailable(CF_DIB).as_bool()
            || IsClipboardFormatAvailable(CF_BITMAP).as_bool()
    }
}

/// 从剪贴板读 CF_HDROP 格式的文件路径列表（用户在 Explorer 复制了文件后能取出来）。
/// 返回 None 表示剪贴板里没有文件。
pub fn get_clipboard_files() -> Option<Vec<String>> {
    use windows::core::PWSTR;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    unsafe {
        if !IsClipboardFormatAvailable(CF_HDROP).as_bool() {
            return None;
        }
        if OpenClipboard(None).is_err() {
            return None;
        }
        let result;
        let h = GetClipboardData(CF_HDROP.0 as u32);
        if h.is_invalid() {
            let _ = CloseClipboard();
            return None;
        }
        // HGLOBAL 内存布局就是 DROPFILES + 路径列表，可以直接当 HDROP 用
        let hdrop = HDROP(h.0);
        // 0xFFFFFFFF 表示查询文件总数
        let count = DragQueryFileW(hdrop, 0xFFFFFFFF, None, 0);
        let mut paths = Vec::new();
        for i in 0..count {
            // 先查长度
            let len = DragQueryFileW(hdrop, i, None, 0);
            if len == 0 {
                continue;
            }
            // 再读内容
            let mut buf = vec![0u16; (len as usize) + 1];
            let written = DragQueryFileW(hdrop, i, Some(PWSTR(buf.as_mut_ptr())), len + 1);
            if written > 0 {
                paths.push(String::from_utf16_lossy(&buf[..written as usize]));
            }
        }
        result = if paths.is_empty() { None } else { Some(paths) };
        let _ = CloseClipboard();
        result
    }
}

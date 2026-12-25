// ole_drag.rs
// Windows OLE 拖出实现：让用户从菜单项按住鼠标直接拖到目标应用（Explorer/聊天框/PS 等）。
// 流程：
//   1. 前端 menu.js 检测鼠标按下 + 移动超过 5px 阈值
//   2. 调 Tauri 命令 start_drag_out(ids)
//   3. 后端查到文件路径，构建 IDataObject (CF_HDROP) + IDropSource
//   4. 在独立线程里调 DoDragDrop（阻塞模态调用，会接管鼠标）
//   5. 用户释放鼠标，OLE 完成拖放，线程退出
//
// 非 Windows 平台返回 false，不影响编译。

#[cfg(windows)]
pub mod win {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{implement, Result};
    use windows::Win32::Foundation::{E_INVALIDARG, E_NOTIMPL, E_OUTOFMEMORY, HRESULT};
    use windows::Win32::System::Com::{IAdviseSink, IEnumSTATDATA};
    use windows::Win32::System::DataExchange::{
        IDataObject, IDataObject_Impl, FORMATETC, STGMEDIUM, TYMED_HGLOBAL, DATADIR,
        IEnumFORMATETC,
    };
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalFree, GlobalUnlock, GMEM_MOVEABLE, HGLOBAL};
    use windows::Win32::System::Ole::{
        DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize,
        CF_HDROP, DROPEFFECT_COPY, DROPEFFECT_NONE,
        DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS,
        OLE_E_ADVISENOTSUPPORTED,
    };
    use windows::Win32::UI::WindowsAndMessaging::MK_LBUTTON;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct DropFiles {
        p_files: u32,
        pt_x: i32,
        pt_y: i32,
        f_nc: i32,
        f_wide: i32,
    }

    const DROPFILES_SIZE: usize = std::mem::size_of::<DropFiles>();

    /// 把若干文件路径打包成 CF_HDROP 格式的 HGLOBAL。
    fn build_hdrop(paths: &[String]) -> Option<HGLOBAL> {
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
            let hglobal = GlobalAlloc(GMEM_MOVEABLE, total).ok()?;
            let ptr = GlobalLock(hglobal).ok()?;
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
            let _ = GlobalUnlock(hglobal);
            Some(hglobal)
        }
    }

    /// 实现 IDataObject，只支持 CF_HDROP 格式。
    #[implement(IDataObject)]
    struct FileDropDataObject {
        paths: Vec<String>,
    }

    impl Drop for FileDropDataObject {
        fn drop(&mut self) {}
    }

    impl IDataObject_Impl for FileDropDataObject {
        fn GetData(&self, pformatetc: *const FORMATETC) -> Result<STGMEDIUM> {
            unsafe {
                let fmt = &*pformatetc;
                if fmt.cfFormat != CF_HDROP as u16 {
                    return Err(windows::core::Error::new(E_NOTIMPL, "format not supported"));
                }
                let hglobal = build_hdrop(&self.paths).ok_or_else(|| {
                    windows::core::Error::new(E_OUTOFMEMORY, "build hdrop failed")
                })?;
                let mut medium = STGMEDIUM::default();
                medium.tymed = TYMED_HGLOBAL.0;
                medium.u.hGlobal = hglobal;
                medium.pUnkForRelease = None;
                Ok(medium)
            }
        }

        fn QueryGetData(&self, pformatetc: *const FORMATETC) -> Result<()> {
            unsafe {
                let fmt = &*pformatetc;
                if fmt.cfFormat == CF_HDROP as u16
                    && (fmt.tymed & TYMED_HGLOBAL.0 != 0)
                {
                    Ok(())
                } else {
                    Err(windows::core::Error::new(E_INVALIDARG, "format not supported"))
                }
            }
        }

        fn EnumFormatEtc(&self, _direction: DATADIR) -> Result<IEnumFORMATETC> {
            Err(windows::core::Error::new(E_NOTIMPL, "enum not implemented"))
        }

        fn GetDataHere(&self, _pformatetc: *const FORMATETC, _pmedium: *mut STGMEDIUM) -> Result<()> {
            Err(windows::core::Error::new(E_NOTIMPL, ""))
        }

        fn GetCanonicalFormatEtc(&self, _pformatetc: *const FORMATETC, _pformatetcout: *mut FORMATETC) -> Result<FORMATETC> {
            Err(windows::core::Error::new(E_NOTIMPL, ""))
        }

        fn SetData(&self, _pformatetc: *const FORMATETC, _pmedium: *const STGMEDIUM, _frelease: bool) -> Result<()> {
            Err(windows::core::Error::new(E_NOTIMPL, ""))
        }

        fn DAdvise(&self, _pformatetc: *const FORMATETC, _advf: u32, _padvsink: Option<&IAdviseSink>) -> Result<u32> {
            Err(windows::core::Error::new(OLE_E_ADVISENOTSUPPORTED, ""))
        }

        fn DUnadvise(&self, _dwconnection: u32) -> Result<()> {
            Err(windows::core::Error::new(E_NOTIMPL, ""))
        }

        fn EnumDAdvise(&self) -> Result<IEnumSTATDATA> {
            Err(windows::core::Error::new(E_NOTIMPL, ""))
        }
    }

    /// 实现 IDropSource，跟踪鼠标按钮状态决定何时结束/取消。
    #[implement(IDropSource)]
    struct FileDragSource;

    impl IDropSource_Impl for FileDragSource {
        fn QueryContinueDrag(&self, fescapepressed: bool, grfkeystate: u32) -> Result<()> {
            if fescapepressed {
                return Err(windows::core::Error::new(
                    HRESULT(DRAGDROP_S_CANCEL as i32),
                    "drag cancelled",
                ));
            }
            if (grfkeystate & MK_LBUTTON.0) == 0 {
                return Err(windows::core::Error::new(
                    HRESULT(DRAGDROP_S_DROP as i32),
                    "drop",
                ));
            }
            Ok(())
        }

        fn GiveFeedback(&self, _dweffect: u32) -> Result<()> {
            Err(windows::core::Error::new(
                HRESULT(DRAGDROP_S_USEDEFAULTCURSORS as i32),
                "use default cursors",
            ))
        }
    }

    /// 启动 OLE 拖拽。阻塞调用，应在独立线程里跑。
    pub fn start_ole_drag(paths: Vec<String>) -> bool {
        if paths.is_empty() {
            return false;
        }
        unsafe {
            let _ = OleInitialize(None);

            let data_obj: IDataObject = FileDropDataObject { paths }.into();
            let drop_source: IDropSource = FileDragSource.into();

            let mut effect = DROPEFFECT_NONE;
            let result = DoDragDrop(&data_obj, &drop_source, DROPEFFECT_COPY, &mut effect);

            // DRAGDROP_S_DROP / DRAGDROP_S_CANCEL 是"成功结束"
            result.is_ok()
        }
    }
}

#[cfg(not(windows))]
pub mod win {
    pub fn start_ole_drag(_paths: Vec<String>) -> bool {
        false
    }
}

pub use win::start_ole_drag;

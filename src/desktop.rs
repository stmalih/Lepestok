use super::*;
use windows::{
    core::{Interface, VARIANT},
    Win32::{System::Com::*, UI::Shell::*},
};
pub unsafe fn init() {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
}
unsafe extern "system" fn find(h: HWND, p: LPARAM) -> BOOL {
    let v = FindWindowExW(h, null_mut(), w("SHELLDLL_DefView").as_ptr(), null());
    if !v.is_null() {
        let l = FindWindowExW(v, null_mut(), w("SysListView32").as_ptr(), null());
        if !l.is_null() {
            *(p as *mut HWND) = l;
            return 0;
        }
    }
    1
}
pub unsafe fn list() -> HWND {
    let mut h: HWND = null_mut();
    EnumWindows(Some(find), &mut h as *mut _ as _);
    h
}
#[derive(Debug, Clone)]
pub struct Icon {
    pub path: String,
    pub x: i32,
    pub y: i32,
    pub size: i32,
}
pub unsafe fn icons() -> windows::core::Result<Vec<Icon>> {
    let sw: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
    let d = sw.FindWindowSW(
        &VARIANT::from(0i32),
        &VARIANT::default(),
        SWC_DESKTOP,
        &mut 0,
        SWFO_NEEDDISPATCH,
    )?;
    let sp: IServiceProvider = d.cast()?;
    let b: IShellBrowser = sp.QueryService(&SID_STopLevelBrowser)?;
    let v: IFolderView2 = b.QueryActiveShellView()?.cast()?;
    let f: IShellFolder = v.GetFolder()?;
    let mut size = 48;
    let _ = v.GetViewModeAndIconSize(&mut FOLDERVIEWMODE(0), &mut size);
    let mut out = vec![];
    for i in 0..v.ItemCount(SVGIO_ALLVIEW)? {
        let Ok(id) = v.Item(i) else { continue };
        if id.is_null() {
            continue;
        }
        let pos = v.GetItemPosition(id);
        let item: windows::core::Result<IShellItem> = SHCreateItemWithParent(None, &f, id);
        CoTaskMemFree(Some(id.cast()));
        if let (Ok(p), Ok(t)) = (pos, item) {
            if let Ok(name) = t.GetDisplayName(SIGDN_FILESYSPATH) {
                let path = name.to_string();
                CoTaskMemFree(Some(name.0.cast()));
                if let Ok(path) = path {
                    out.push(Icon {
                        path,
                        x: p.x,
                        y: p.y,
                        size,
                    })
                }
            }
        }
    }
    Ok(out)
}

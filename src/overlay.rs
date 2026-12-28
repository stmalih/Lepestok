#![allow(non_snake_case)]
mod binding;
use std::{
    collections::HashSet,
    ffi::c_void,
    sync::{Mutex, OnceLock},
    time::SystemTime,
};
use windows::{
    core::*,
    Win32::{Foundation::*, System::Com::*, UI::Shell::*},
};
use windows_sys::Win32::System::LibraryLoader::*;
const CLASS: GUID = GUID::from_u128(0x24b7a09c_7d2f_445b_9782_ee6929b18107);
#[derive(Default)]
struct Index {
    stamp: Option<(SystemTime, u64)>,
    keys: HashSet<u64>,
}
fn contains(path: &str) -> bool {
    static INDEX: OnceLock<Mutex<Index>> = OnceLock::new();
    let index = binding::index();
    let Ok(meta) = std::fs::metadata(&index) else {
        return false;
    };
    if meta.len() > 16 * 1024 * 1024 || !meta.is_file() {
        return false;
    }
    let Ok(modified) = meta.modified() else {
        return false;
    };
    let stamp = Some((modified, meta.len()));
    let Ok(mut cache) = INDEX.get_or_init(Default::default).lock() else {
        return false;
    };
    if cache.stamp != stamp {
        let Ok(contents) = std::fs::read_to_string(&index) else {
            return false;
        };
        cache.keys = contents
            .lines()
            .filter_map(|s| s.parse::<u64>().ok())
            .collect();
        cache.stamp = stamp;
    }
    cache.keys.contains(&binding::key(path))
}
#[implement(IShellIconOverlayIdentifier)]
struct Badge;
impl IShellIconOverlayIdentifier_Impl for Badge_Impl {
    fn IsMemberOf(&self, path: &PCWSTR, _: u32) -> Result<()> {
        if path.is_null() {
            return Err(E_INVALIDARG.into());
        }
        if unsafe { path.to_string() }.is_ok_and(|s| contains(&s)) {
            Ok(())
        } else {
            Err(Error::from_hresult(S_FALSE))
        }
    }
    fn GetOverlayInfo(
        &self,
        file: PWSTR,
        max: i32,
        index: *mut i32,
        flags: *mut u32,
    ) -> Result<()> {
        if file.is_null() || index.is_null() || flags.is_null() || max <= 1 {
            return Err(E_INVALIDARG.into());
        }
        unsafe {
            let mut module = std::ptr::null_mut();
            if GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                    | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                DllGetClassObject as *const u16,
                &mut module,
            ) == 0
            {
                return Err(Error::from_win32());
            }
            let n = GetModuleFileNameW(module, file.0, max as u32);
            if n == 0 || n >= max as u32 {
                return Err(E_FAIL.into());
            }
            *index = 0;
            *flags = ISIOI_ICONFILE | ISIOI_ICONINDEX;
            Ok(())
        }
    }
    fn GetPriority(&self) -> Result<i32> {
        Ok(50)
    }
}
#[implement(IClassFactory)]
struct Factory;
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Option<&IUnknown>,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> Result<()> {
        if outer.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        if iid.is_null() || out.is_null() {
            return Err(E_POINTER.into());
        }
        let cmd: IShellIconOverlayIdentifier = Badge.into();
        unsafe { cmd.query(iid, out).ok() }
    }
    fn LockServer(&self, _: BOOL) -> Result<()> {
        Ok(())
    }
}
#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    clsid: *const GUID,
    iid: *const GUID,
    out: *mut *mut c_void,
) -> HRESULT {
    if clsid.is_null() || iid.is_null() || out.is_null() {
        return E_POINTER;
    }
    *out = std::ptr::null_mut();
    if *clsid != CLASS {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = Factory.into();
    factory.query(iid, out)
}
#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

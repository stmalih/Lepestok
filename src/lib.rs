#![allow(non_snake_case)]
use std::{ffi::c_void, path::PathBuf};
use windows::{
    core::*,
    Win32::{Foundation::*, System::Com::*, UI::Shell::*},
};
mod binding;
fn id(k: usize) -> GUID {
    GUID::from_u128(0x367aa764_5801_4fa9_ad0f_abe56a724240 + k as u128)
}
fn target(items: Option<&IShellItemArray>) -> Option<String> {
    unsafe {
        let list = items?;
        if list.GetCount().ok()? != 1 {
            return None;
        }
        let path = list
            .GetItemAt(0)
            .ok()?
            .GetDisplayName(SIGDN_FILESYSPATH)
            .ok()?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        text.ok()
    }
}
fn selected(items: Option<&IShellItemArray>) -> Option<u64> {
    let key = binding::key(&target(items)?);
    std::fs::read_to_string(binding::index())
        .ok()?
        .lines()
        .any(|s| s.parse::<u64>() == Ok(key))
        .then_some(key)
}
fn library() -> Result<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::LibraryLoader::*;
    unsafe {
        let mut module = std::ptr::null_mut();
        if GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            DllGetClassObject as *const u16,
            &mut module,
        ) == 0
        {
            return Err(Error::from_win32());
        }
        let mut buf = [0; 512];
        let len = GetModuleFileNameW(module, buf.as_mut_ptr(), 512);
        if len == 0 || len >= 512 {
            return Err(E_FAIL.into());
        }
        Ok(PathBuf::from(std::ffi::OsString::from_wide(
            &buf[..len as usize],
        )))
    }
}
#[implement(IExplorerCommand)]
struct Command(usize, std::cell::Cell<Option<(i32, i32)>>);
fn cursor() -> (i32, i32) {
    unsafe {
        let mut p: windows_sys::Win32::Foundation::POINT = std::mem::zeroed();
        windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p);
        (p.x, p.y)
    }
}
impl IExplorerCommand_Impl for Command_Impl {
    fn GetTitle(&self, _: Option<&IShellItemArray>) -> Result<PWSTR> {
        unsafe {
            SHStrDupW(&HSTRING::from(
                [
                    "Создать заметку",
                    "Открыть заметку",
                    "Открепить заметку",
                    "Удалить заметку…",
                    "Лепесток",
                    "Прикрепить заметку…",
                ][self.0],
            ))
        }
    }
    fn GetIcon(&self, _: Option<&IShellItemArray>) -> Result<PWSTR> {
        unsafe { SHStrDupW(&HSTRING::from(format!("{},0", library()?.display()))) }
    }
    fn GetToolTip(&self, _: Option<&IShellItemArray>) -> Result<PWSTR> {
        self.GetTitle(None)
    }
    fn GetCanonicalName(&self) -> Result<GUID> {
        Ok(id(self.0))
    }
    fn GetState(&self, items: Option<&IShellItemArray>, _: BOOL) -> Result<u32> {
        if self.0 == 0 {
            self.1.set(Some(cursor()));
        }
        Ok(
            if match self.0 {
                0 => true,
                4 => target(items).is_some(),
                5 => target(items).is_some() && selected(items).is_none(),
                _ => selected(items).is_some(),
            } {
                0
            } else {
                2
            },
        )
    }
    fn Invoke(&self, items: Option<&IShellItemArray>, _: Option<&IBindCtx>) -> Result<()> {
        if self.0 == 4 {
            return Err(E_NOTIMPL.into());
        }
        let mut c = std::process::Command::new(library()?.with_file_name("Lepestok.exe"));
        if self.0 == 0 {
            let (x, y) = self.1.take().unwrap_or_else(cursor);
            c.args(["--new", &x.to_string(), &y.to_string()]);
        } else if self.0 == 5 {
            let path = target(items).ok_or_else(|| Error::from(E_INVALIDARG))?;
            c.arg("--file").arg(path);
        } else {
            let key = selected(items).ok_or_else(|| Error::from(E_INVALIDARG))?;
            c.args(["--attached", &self.0.to_string(), &key.to_string()]);
        }
        c.spawn().map_err(|_| Error::from_win32())?;
        Ok(())
    }
    fn GetFlags(&self) -> Result<u32> {
        Ok(if self.0 == 4 {
            ECF_HASSUBCOMMANDS.0 as u32
        } else {
            0
        })
    }
    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        if self.0 == 4 {
            Ok(Children(std::cell::Cell::new(1)).into())
        } else {
            Err(E_NOTIMPL.into())
        }
    }
}
#[implement(IEnumExplorerCommand)]
struct Children(std::cell::Cell<usize>);
impl IEnumExplorerCommand_Impl for Children_Impl {
    fn Next(
        &self,
        count: u32,
        output: *mut Option<IExplorerCommand>,
        fetched: *mut u32,
    ) -> HRESULT {
        if output.is_null() || (count != 1 && fetched.is_null()) {
            return E_POINTER;
        }
        let mut i = 0;
        while i < count && self.0.get() < 5 {
            let n = self.0.get();
            unsafe {
                output.add(i as usize).write(Some(
                    Command(if n == 4 { 5 } else { n }, Default::default()).into(),
                ));
            }
            self.0.set(n + 1);
            i += 1;
        }
        if !fetched.is_null() {
            unsafe { *fetched = i }
        }
        if i == count {
            S_OK
        } else {
            S_FALSE
        }
    }
    fn Reset(&self) -> Result<()> {
        self.0.set(1);
        Ok(())
    }
    fn Skip(&self, c: u32) -> Result<()> {
        self.0.set((self.0.get() + c as usize).min(5));
        Ok(())
    }
    fn Clone(&self) -> Result<IEnumExplorerCommand> {
        Ok(Children(std::cell::Cell::new(self.0.get())).into())
    }
}
#[implement(IClassFactory)]
struct Factory(usize);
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
        let cmd: IExplorerCommand = Command(self.0, Default::default()).into();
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
    let Some(k) = [0, 4].into_iter().find(|k| id(*k) == *clsid) else {
        return CLASS_E_CLASSNOTAVAILABLE;
    };
    let factory: IClassFactory = Factory(k).into();
    factory.query(iid, out)
}
#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}

#[path = "../binding.rs"]
mod binding;
use windows::{
    core::*,
    Win32::{System::Com::*, UI::Shell::*},
};
use windows_sys::Win32::System::LibraryLoader::*;
fn main() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let dir = std::env::current_dir()
            .unwrap()
            .join("target")
            .join("menu-test");
        std::fs::create_dir_all(dir.join("LepestokData")).unwrap();
        std::env::set_var("LOCALAPPDATA", &dir);
        let path = dir.join("Тест.txt");
        std::fs::write(&path, "test").unwrap();
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path.as_os_str()), None)?;
        let arr: IShellItemArray = SHCreateShellItemArrayFromShellItem(&item)?;
        let module = LoadLibraryW(w!("target\\LepestokMenu.dll").as_ptr());
        assert!(!module.is_null());
        let get: unsafe extern "system" fn(
            *const GUID,
            *const GUID,
            *mut *mut std::ffi::c_void,
        ) -> HRESULT =
            std::mem::transmute(GetProcAddress(module, s!("DllGetClassObject").as_ptr()).unwrap());
        for k in [0, 4] {
            let id = GUID::from_u128(0x367aa764_5801_4fa9_ad0f_abe56a724240 + k);
            let mut raw = std::ptr::null_mut();
            get(&id, &IClassFactory::IID, &mut raw).ok()?;
            let factory = IClassFactory::from_raw(raw);
            let cmd: IExplorerCommand = factory.CreateInstance(None)?;
            let name = cmd.GetTitle(None)?;
            println!("{}", name.to_string().unwrap());
            CoTaskMemFree(Some(name.0.cast()));
            std::fs::write(binding::index(), "").unwrap();
            assert_eq!(cmd.GetState(&arr, false)?, 0);
            std::fs::write(
                binding::index(),
                binding::key(path.to_str().unwrap()).to_string(),
            )
            .unwrap();
            assert_eq!(cmd.GetState(&arr, false)?, 0);
            check_icon(&cmd)?;
            if k == 4 {
                assert_eq!(cmd.GetFlags()?, 1);
                let children = cmd.EnumSubCommands()?;
                for expected in [
                    "Открыть заметку",
                    "Открепить заметку",
                    "Удалить заметку…",
                    "Прикрепить заметку…",
                ] {
                    let mut entry = [None];
                    let mut count = 0;
                    children.Next(&mut entry, Some(&mut count)).ok()?;
                    assert_eq!(count, 1);
                    let child = entry[0].as_ref().unwrap();
                    let title = child.GetTitle(None)?;
                    assert_eq!(title.to_string().unwrap(), expected);
                    CoTaskMemFree(Some(title.0.cast()));
                    check_icon(child)?;
                    let attach = expected.starts_with("Прикрепить");
                    assert_eq!(child.GetState(&arr, false)?, if attach { 2 } else { 0 });
                    std::fs::write(binding::index(), "").unwrap();
                    assert_eq!(child.GetState(&arr, false)?, if attach { 0 } else { 2 });
                    std::fs::write(
                        binding::index(),
                        binding::key(path.to_str().unwrap()).to_string(),
                    )
                    .unwrap();
                }
                let mut count = 1;
                assert_eq!(
                    children.Next(&mut [None], Some(&mut count)),
                    windows::Win32::Foundation::S_FALSE
                );
                assert_eq!(count, 0);
            }
        }
        check_badge(&path)?;
        Ok(())
    }
}

#[link(name = "shell32")]
extern "system" {
    fn ExtractIconExW(
        file: *const u16,
        index: i32,
        big: *mut isize,
        small: *mut isize,
        count: u32,
    ) -> u32;
}
unsafe fn check_icon(cmd: &IExplorerCommand) -> Result<()> {
    let raw = cmd.GetIcon(None)?;
    let src = raw.to_string().unwrap();
    CoTaskMemFree(Some(raw.0.cast()));
    let (file, index) = src.rsplit_once(',').unwrap();
    let mut big = 0;
    let mut small = 0;
    let path = HSTRING::from(file);
    assert!(
        ExtractIconExW(
            path.as_ptr(),
            index.parse().unwrap(),
            &mut big,
            &mut small,
            1
        ) > 0
    );
    assert_ne!(small, 0);
    assert_ne!(big, 0);
    for h in [big, small] {
        windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(h as _);
    }
    println!("small and large icons OK");
    Ok(())
}

unsafe fn check_badge(path: &std::path::Path) -> Result<()> {
    use windows::Win32::Foundation::{S_FALSE, S_OK};
    let dll = LoadLibraryW(w!("target\\LepestokOverlay.dll").as_ptr());
    assert!(!dll.is_null());
    let get: unsafe extern "system" fn(
        *const GUID,
        *const GUID,
        *mut *mut std::ffi::c_void,
    ) -> HRESULT =
        std::mem::transmute(GetProcAddress(dll, s!("DllGetClassObject").as_ptr()).unwrap());
    let mut raw = std::ptr::null_mut();
    let id = GUID::from_u128(0x24b7a09c_7d2f_445b_9782_ee6929b18107);
    get(&id, &IClassFactory::IID, &mut raw).ok()?;
    let factory = IClassFactory::from_raw(raw);
    let badge: IShellIconOverlayIdentifier = factory.CreateInstance(None)?;
    let mut buf = [0u16; 260];
    let mut ix = -1;
    let mut flags = 0;
    badge.GetOverlayInfo(&mut buf, &mut ix, &mut flags)?;
    assert_eq!(flags, 3);
    assert_eq!(ix, 0);
    let mut big = 0;
    let mut small = 0;
    assert!(ExtractIconExW(buf.as_ptr(), ix, &mut big, &mut small, 1) > 0);
    for icon in [big, small] {
        assert_ne!(icon, 0);
        windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(icon as _);
    }
    let check = |p: &std::path::Path| {
        let h = HSTRING::from(p.as_os_str());
        (badge.vtable().IsMemberOf)(badge.as_raw(), PCWSTR(h.as_ptr()), 0)
    };
    let dir = path.parent().unwrap();
    std::fs::write(binding::index(), "").unwrap();
    assert_eq!(check(path), S_FALSE);
    std::fs::write(
        binding::index(),
        format!(
            "{}\n{}",
            binding::key(&path.to_string_lossy()),
            binding::key(&dir.to_string_lossy())
        ),
    )
    .unwrap();
    assert_eq!(check(path), S_OK);
    assert_eq!(check(dir), S_OK);
    assert_eq!(check(&dir.join("Другая заметка.txt")), S_FALSE);
    std::fs::write(binding::index(), "").unwrap();
    assert_eq!(check(path), S_FALSE);
    println!("overlay: COM + small/large icon + attach/detach + unrelated files OK");
    Ok(())
}

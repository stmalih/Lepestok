use super::*;
use windows_sys::Win32::UI::Shell::{DragFinish, DragQueryFileW, HDROP};
const TAG: usize = 0x4c504e31;
pub const PICK: u32 = WM_APP + 43;
#[repr(C)]
struct Payload {
    tag: usize,
    len: u32,
    ptr: *const u16,
}
thread_local! {static PENDING:RefCell<Vec<String>>=RefCell::default();}
fn valid(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 32768
        && std::path::Path::new(s).is_absolute()
        && !s.contains(['\0', '"', '\r', '\n'])
        && !s.starts_with(r"\\.\")
}
pub unsafe fn forward(h: HWND, path: &str) {
    if !valid(path) {
        return;
    }
    let text = w(path);
    let payload = Payload {
        tag: TAG,
        len: (text.len() * 2) as _,
        ptr: text.as_ptr(),
    };
    let mut result = 0;
    if SendMessageTimeoutW(
        h,
        WM_COPYDATA,
        0,
        &payload as *const _ as _,
        SMTO_ABORTIFHUNG,
        3000,
        &mut result,
    ) == 0
        || result != 1
    {
        alert("Не удалось передать путь. Откройте меню объекта ещё раз.");
    }
}
pub unsafe fn receive(lp: LPARAM) -> LRESULT {
    if lp == 0 {
        return 0;
    }
    let data = &*(lp as *const Payload);
    if data.tag != TAG
        || data.len < 4
        || data.len > 65536
        || data.len % 2 != 0
        || data.ptr.is_null()
    {
        return 0;
    }
    let s = std::slice::from_raw_parts(data.ptr, data.len as usize / 2);
    if s.last() != Some(&0) {
        return 0;
    }
    if let Ok(path) = String::from_utf16(&s[..s.len() - 1]) {
        if valid(&path) {
            queue(path);
            return 1;
        }
    }
    0
}
pub unsafe fn queue(path: String) {
    if !valid(&path) {
        return;
    }
    PENDING.with_borrow_mut(|v| v.push(path));
    PostMessageW(ctrl(), PICK, 0, 0);
}
pub unsafe fn link(h: HWND, path: String) {
    if !valid(&path) {
        return;
    }
    let Some(mut n) = note(h) else { return };
    if n.path
        .as_ref()
        .is_some_and(|p| binding::key(p) != binding::key(&path))
        && MessageBoxW(
            null_mut(),
            w("Заменить текущую привязку заметки?").as_ptr(),
            w("Лепесток").as_ptr(),
            MB_YESNO | MB_DEFBUTTON2 | MB_TOPMOST,
        ) != IDYES
    {
        return;
    }
    n.external = true;
    n.path = Some(path.clone());
    if let Ok(items) = desktop::icons() {
        if let Some(icon) = items
            .iter()
            .find(|i| binding::key(&i.path) == binding::key(&path))
        {
            anchor(&mut n, icon);
        }
        ICONS.replace(items);
    }
    fit(&mut n);
    change(h, |old| *old = n.clone());
    place(&n, true);
    save();
}
pub unsafe fn dropped(h: HWND, drop: HDROP) {
    let count = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
    let mut path = vec![0u16; 32768];
    let len = if count == 1 {
        DragQueryFileW(drop, 0, path.as_mut_ptr(), 32768)
    } else {
        0
    };
    DragFinish(drop);
    if len == 0 {
        alert("Перетащите один файл или одну папку.");
        return;
    }
    if let Ok(s) = String::from_utf16(&path[..len as usize]) {
        link(h, s)
    }
}
pub unsafe fn choose() {
    let Some(path) = PENDING.with_borrow_mut(|v| v.pop()) else {
        return;
    };
    if ED.get().h != 0 {
        close();
        if ED.get().h != 0 {
            return;
        }
    }
    let all = notes();
    let key = binding::key(&path);
    let existing = all
        .iter()
        .rev()
        .find(|n| n.path.as_ref().is_some_and(|s| binding::key(s) == key));
    let m = CreatePopupMenu();
    let p = point();
    let add = |id, title: &str| {
        AppendMenuW(m, MF_STRING, id, w(title).as_ptr());
    };
    let name = std::path::Path::new(&path)
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or("Объект");
    let heading = name.chars().take(46).collect::<String>().replace('&', "&&");
    AppendMenuW(m, MF_STRING | MF_GRAYED, 0, w(&heading).as_ptr());
    if let Some(n) = existing {
        if n.hidden {
            add(7, "Показать текст")
        } else {
            add(1, "Открыть заметку")
        }
        add(3, "Открепить заметку");
        add(5, "Удалить заметку…");
    } else {
        add(2, "Создать и прикрепить заметку");
        if all.iter().any(|n| n.path.is_none()) {
            AppendMenuW(m, MF_SEPARATOR, 0, null());
            AppendMenuW(
                m,
                MF_STRING | MF_GRAYED,
                0,
                w("Прикрепить существующую").as_ptr(),
            );
            for (i, n) in all.iter().enumerate() {
                if n.path.is_none() {
                    add(100 + i, &format!("{}. {}", i + 1, privacy::caption(n)))
                }
            }
        }
    }
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    add(8, "Отмена");
    SetForegroundWindow(ctrl());
    let action = popup::track(m, p, false);
    if matches!(action, 0 | 8) {
        return;
    }
    if let Some(n) = existing {
        apply_action(n.h as _, action, &all);
        return;
    }
    if action == 2 {
        let mut pt = p;
        ScreenToClient(desk(), &mut pt);
        create(Note {
            x: pt.x,
            y: pt.y,
            path: Some(path.clone()),
            external: true,
            ..library::blank()
        });
        let current = notes();
        if current.len() == all.len() + 1 {
            let h = current.last().unwrap().h as HWND;
            link(h, path);
            edit_note(h, true)
        }
    } else if action >= 100 {
        if let Some(n) = all.get(action - 100) {
            link(n.h as _, path);
        }
    }
}
pub unsafe fn verify(h: HWND) {
    let path = std::env::current_dir()
        .unwrap()
        .join("test-data")
        .join("Тест с пробелами.txt");
    fs::write(&path, "unchanged").unwrap();
    for target in [path.clone(), path.parent().unwrap().to_path_buf()] {
        let text = target.to_string_lossy().to_string();
        forward(ctrl(), &text);
        let got = PENDING.with_borrow_mut(|v| v.pop()).unwrap();
        assert_eq!(got, text);
        link(h, got);
        let n = note(h).unwrap();
        assert!(n.external);
        assert_eq!(IsWindowVisible(h), 0);
        assert_eq!(n.path.as_ref(), Some(&text));
        assert!(dimensions(&n).0 > px(18));
        dispatch(2, binding::key(&text));
        assert!(note(h).unwrap().path.is_none());
        assert_ne!(IsWindowVisible(h), 0);
        assert_ne!(
            GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_LAYERED as isize,
            0
        );
    }
    assert_eq!(fs::read_to_string(path).unwrap(), "unchanged");
}

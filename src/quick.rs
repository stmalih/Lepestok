use super::*;
const KEYS: [u8; 10] = *b"NMJKBGQWRT";
const BASE: i32 = 411;
const VOICE: usize = 64;
thread_local! {static SPEAK:Cell<bool>=Cell::new(false);}
pub fn voice_active() -> bool {
    SPEAK.get()
}
thread_local! {static ACTIVE:Cell<[bool;2]>=Cell::new([false;2]);static VOICE_TARGET:Cell<(usize,i32)>=Cell::new((0,0));}
fn key(i: usize) -> u8 {
    library::DB.with_borrow(|db| db.keys.unwrap_or([b'N', b'M'])[i])
}
pub fn caption(i: usize) -> String {
    let k = key(i);
    if k == 0 {
        return "Отключено".into();
    }
    format!(
        "Ctrl + Alt + {}{}",
        k as char,
        if !TEST.get() && !ACTIVE.get()[i] {
            "  · занято"
        } else {
            ""
        }
    )
}
unsafe fn assign(i: usize, k: u8) -> bool {
    if k != 0 && !KEYS.contains(&k) {
        return false;
    }
    let id = BASE + i as i32;
    let mut active = ACTIVE.get();
    let old = key(i);
    if active[i] {
        UnregisterHotKey(ctrl(), id);
    }
    let register =
        |k: u8| RegisterHotKey(ctrl(), id, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, k as _) != 0;
    if k != 0 && !register(k) {
        active[i] = active[i] && register(old);
        ACTIVE.set(active);
        return false;
    }
    active[i] = k != 0;
    ACTIVE.set(active);
    true
}
pub unsafe fn init() {
    for i in 0..2 {
        assign(i, key(i));
    }
}
pub unsafe fn stop() {
    for i in 0..2 {
        if ACTIVE.get()[i] {
            UnregisterHotKey(ctrl(), BASE + i as i32);
        }
    }
    ACTIVE.set([false; 2]);
}
pub unsafe fn pick(i: usize) {
    let m = CreatePopupMenu();
    for k in KEYS {
        let state = if key(i) == k {
            MF_CHECKED
        } else if key(1 - i) == k {
            MF_GRAYED
        } else {
            0
        };
        AppendMenuW(
            m,
            state,
            k as _,
            w(&format!("Ctrl + Alt + {}", k as char)).as_ptr(),
        );
    }
    AppendMenuW(m, MF_STRING, 1, w("Отключить").as_ptr());
    let p = point();
    let chosen = TrackPopupMenu(m, TPM_RETURNCMD, p.x, p.y, 0, GetForegroundWindow(), null()) as u8;
    DestroyMenu(m);
    if chosen == 0 {
        return;
    }
    let k = if chosen == 1 { 0 } else { chosen };
    if !assign(i, k) {
        alert("Это сочетание занято. Выберите другое.");
        return;
    }
    library::DB.with_borrow_mut(|db| db.keys.get_or_insert([b'N', b'M'])[i] = k);
    if library::flush().is_err() {
        alert("Не удалось сохранить сочетание.");
    }
    launcher::redraw()
}
pub unsafe fn hot(id: i32) {
    if ![BASE, BASE + 1].contains(&id) || DRAG.get().h != 0 {
        return;
    }
    if ED.get().h != 0 {
        close();
        if ED.get().h != 0 {
            return;
        }
    }
    let len = NOTES.with_borrow(Vec::len);
    new_note();
    if let Some(n) = notes().get(len) {
        start(n.h as _, true, id == BASE + 1);
    }
}
pub unsafe fn start(h: HWND, new_blank: bool, voice: bool) {
    let Some(n) = note(h) else { return };
    if n.hidden && !(new_blank && n.text.is_empty()) {
        return;
    }
    if ED.get().h != 0 {
        if ED.get().note == h as usize {
            SetForegroundWindow(ED.get().h as _);
            return;
        }
        close();
        if ED.get().h != 0 {
            return;
        }
    }
    if n.path.is_some() {
        edit_note(h, new_blank);
        return;
    }
    let mut r: RECT = zeroed();
    GetWindowRect(h, &mut r);
    let (width, height) = (r.right - r.left, r.bottom - r.top);
    let win = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_LAYERED | if voice || new_blank { WS_EX_TOPMOST } else { 0 },
        w("Lepestok.Editor").as_ptr(),
        w("Быстрая запись").as_ptr(),
        WS_POPUP | WS_CLIPCHILDREN,
        r.left,
        r.top,
        width,
        height,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if win.is_null() {
        edit_note(h, new_blank);
        return;
    }
    let edit = CreateWindowExW(
        0,
        w("EDIT").as_ptr(),
        w(&n.text).as_ptr(),
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | (ES_MULTILINE | ES_WANTRETURN | ES_AUTOVSCROLL) as u32,
        px(14),
        px(43),
        width - px(26),
        height - px(60),
        win,
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if edit.is_null() {
        DestroyWindow(win);
        edit_note(h, new_blank);
        return;
    }
    let f = font(18, false);
    SendMessageW(edit, WM_SETFONT, f as _, 1);
    SendMessageW(edit, 0xc5, 1000000, 0);
    glass::dark_control(edit);
    ED.set(Editor {
        h: win as _,
        edit: edit as _,
        note: h as _,
        font: f as _,
        width,
        height,
        ..Editor::default()
    });
    style::apply_title(win);
    if !render(ED.get()) {
        ED.set(Editor::default());
        DestroyWindow(win);
        DeleteObject(f);
        edit_note(h, new_blank);
        return;
    }
    ShowWindow(h, SW_HIDE);
    ShowWindow(win, SW_SHOW);
    SetForegroundWindow(win);
    SetFocus(edit);
    SendMessageW(edit, 0xb1, usize::MAX, -1);
    SetTimer(win, 73, 40, None);
    pulse(ED.get());
    if voice {
        dictate()
    }
}
pub unsafe fn paint(dc: HDC, e: Editor) {
    let s = if e.width > px(245) {
        "Быстрая запись"
    } else {
        "Запись"
    };
    label(
        dc,
        s,
        area(px(14), px(10), e.width - px(115), px(25)),
        14,
        true,
        DT_SINGLELINE | DT_END_ELLIPSIS,
        0xd3c9c7,
    );
    glass::glyph(
        dc,
        area(e.width - px(110), 0, px(36), px(41)),
        0xe720,
        0xffb7c8,
    );
    glass::glyph(
        dc,
        area(e.width - px(74), 0, px(34), px(41)),
        0xe740,
        0xfff9f8,
    );
    glass::glyph(
        dc,
        area(e.width - px(40), 0, px(36), px(41)),
        0xe73e,
        0xffb7c8,
    );
}
pub unsafe fn click(e: Editor, x: i32, y: i32) {
    if y < px(41) && x < e.width - px(110) {
        ReleaseCapture();
        SendMessageW(
            e.h as _,
            WM_NCLBUTTONDOWN,
            HTCAPTION as _,
            GetMessagePos() as _,
        );
        return;
    }
    if y < px(41) && x >= e.width - px(110) {
        if x < e.width - px(74) {
            SetFocus(e.edit as _);
            dictate()
        } else if x < e.width - px(40) {
            close();
            if ED.get().h == 0 {
                open(e.note as _)
            }
        } else {
            close()
        }
    } else {
        SetFocus(e.edit as _);
    }
}
pub unsafe fn dictate() {
    if TEST.get() {
        return;
    }
    SPEAK.set(true);
    VOICE_TARGET.set((ED.get().edit, 0));
    SetTimer(ctrl(), VOICE, 55, None);
}
pub unsafe fn tick() {
    let (field, tries) = VOICE_TARGET.get();
    let e = ED.get();
    if field == 0
        || field != e.edit
        || GetForegroundWindow() != e.h as HWND
        || GetFocus() != field as HWND
        || tries > 45
    {
        cancel();
        return;
    }
    if [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .iter()
        .any(|k| GetAsyncKeyState(*k as _) < 0)
    {
        VOICE_TARGET.set((field, tries + 1));
        return;
    }
    cancel();
    SPEAK.set(true);
    // Invoke Windows voice typing only in the focused editor after a direct user command.
    let mut input: [INPUT; 4] = zeroed();
    for (i, key) in [VK_LWIN, b'H' as u16, b'H' as u16, VK_LWIN]
        .into_iter()
        .enumerate()
    {
        input[i].r#type = INPUT_KEYBOARD;
        input[i].Anonymous.ki.wVk = key;
        if i >= 2 {
            input[i].Anonymous.ki.dwFlags = KEYEVENTF_KEYUP;
        }
    }
    if SendInput(4, input.as_ptr(), size_of::<INPUT>() as _) != 4 {
        alert("Не удалось вызвать голосовой ввод. Нажмите Win + H в поле заметки.")
    }
}
pub unsafe fn cancel() {
    SPEAK.set(false);
    KillTimer(ctrl(), VOICE);
    VOICE_TARGET.set((0, 0));
}

pub unsafe fn verify(h: HWND) {
    let old = note(h).unwrap();
    start(h, false, false);
    let e = ED.get();
    assert_eq!(e.bg, 0);
    assert_ne!(e.edit, 0);
    assert_eq!(IsWindowVisible(h), 0);
    assert!(GetWindowLongPtrW(e.h as _, GWL_EXSTYLE) & WS_EX_LAYERED as isize != 0);
    SetWindowTextW(e.edit as _, w("Быстрая запись\r\nСохранено").as_ptr());
    SendMessageW(e.edit as _, 0xb1, 4, 4);
    assert!(render(e));
    close();
    assert_ne!(IsWindowVisible(h), 0);
    assert_eq!(note(h).unwrap().text, "Быстрая запись\r\nСохранено");
    change(h, |n| *n = old.clone());
    place(&old, true);
    save();
    let mut registered = false;
    for k in KEYS {
        if assign(0, k) {
            registered = true;
            break;
        }
    }
    assert!(registered);
    stop();
    fs::write(
        "quick-check.txt",
        "quick entry, save, size 2x1, hotkey registration OK",
    )
    .unwrap();
}

thread_local! {static LAST:Cell<(usize,i32,i32,isize,isize,bool)>=Cell::default();}
fn blink() -> bool {
    unsafe {
        let delay = GetCaretBlinkTime();
        delay == 0
            || delay == u32::MAX
            || (std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
                / delay as u128)
                % 2
                == 0
    }
}
pub unsafe fn pulse(e: Editor) {
    let mut p: POINT = zeroed();
    GetCaretPos(&mut p);
    let state = (
        e.edit,
        p.x,
        p.y,
        SendMessageW(e.edit as _, 0xb0, 0, 0),
        SendMessageW(e.edit as _, 0xce, 0, 0),
        blink(),
    );
    if LAST.replace(state) != state {
        render(e);
    }
}
pub unsafe fn render(e: Editor) -> bool {
    if e.h == 0 || e.bg != 0 {
        return false;
    }
    let Some(n) = note(e.note as _) else {
        return false;
    };
    let dc = GetDC(null_mut());
    let ok = glass::layer(e.h as _, dc, &n);
    ReleaseDC(null_mut(), dc);
    ok
}
// Keep the native edit control for input, selection, IME and accessibility.
// Composite only its foreground on the same per-pixel glass as the closed card.
pub unsafe fn compose(dc: HDC, e: Editor, n: &Note) {
    let p = style::get();
    let r = area(0, 0, e.width, e.height);
    let color = COLORS[n.color % 5];
    fill(dc, r, if p.system { p.plate } else { 0x302c2c });
    glass::surface(dc, r, color, 20, 3);
    glass::surface(
        dc,
        area(e.width - px(110), px(6), px(104), px(29)),
        0xffffff,
        15,
        8,
    );
    paint(dc, e);
    let field = e.edit as HWND;
    let bounds = rect(field);
    let (w, h) = (bounds.right, bounds.bottom);
    if w <= 0 || h <= 0 {
        return;
    }
    let (x, y) = (px(14), px(43));
    let mem = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, w, h);
    let old = SelectObject(mem, bmp);
    let bg = if p.system { p.plate } else { 0x332e2d };
    fill(mem, bounds, bg);
    SendMessageW(field, WM_PRINTCLIENT, mem as _, PRF_CLIENT as _);
    GdiTransparentBlt(dc, x, y, w, h, mem, 0, 0, w, h, bg);
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
    let mut caret: POINT = zeroed();
    let mut start = 0u32;
    let mut end = 0u32;
    SendMessageW(
        field,
        0xb0,
        &mut start as *mut _ as usize,
        &mut end as *mut _ as isize,
    );
    if start == end
        && (TEST.get() || blink())
        && GetFocus() == field
        && GetCaretPos(&mut caret) != 0
        && caret.x >= 0
        && caret.x <= w
        && caret.y >= 0
        && caret.y < h
    {
        fill(
            dc,
            area(
                x + caret.x,
                y + caret.y,
                px(2).max(1),
                px(23).min(h - caret.y),
            ),
            style::fg(0xfff9f8),
        );
    }
    let mut scroll: SCROLLINFO = zeroed();
    scroll.cbSize = size_of::<SCROLLINFO>() as _;
    scroll.fMask = SIF_ALL;
    if GetScrollInfo(field, SB_VERT, &mut scroll) != 0 {
        let total = (scroll.nMax - scroll.nMin + 1).max(1);
        let page = scroll.nPage as i32;
        if page > 0 && total > page {
            let size = (h * page / total).max(px(12));
            let top = (h - size) * (scroll.nPos - scroll.nMin) / (total - page);
            fill(
                dc,
                area(e.width - px(20), y + top, px(4), size),
                style::fg(0xc9bfbd),
            );
        }
    }
}

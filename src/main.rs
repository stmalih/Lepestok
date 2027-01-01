#![windows_subsystem = "windows"]
use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::*,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
mod binding;
mod confirm;
mod desktop;
mod explorer;
mod export;
mod files;
mod glass;
mod grid;
mod launcher;
mod library;
mod palette;
mod popup;
mod privacy;
mod quick;
mod scroll;
mod style;
fn index_notes() {
    if TEST.get() {
        return;
    }
    use std::collections::BTreeSet;
    use windows_sys::Win32::UI::Shell::{
        SHChangeNotify, SHCNE_UPDATEITEM, SHCNF_FLUSHNOWAIT, SHCNF_PATHW,
    };
    thread_local! {static LAST:RefCell<BTreeSet<String>>=RefCell::default();}
    let paths: BTreeSet<String> =
        NOTES.with_borrow(|v| v.iter().filter_map(|n| n.path.clone()).collect());
    let text = paths
        .iter()
        .map(|p| binding::key(p).to_string())
        .collect::<Vec<_>>()
        .join("\n");
    if fs::read_to_string(binding::index()).ok().as_ref() != Some(&text) {
        if atomic_write(data(), "attached", text.as_bytes()).is_err() {
            return;
        }
    }
    let old = LAST.replace(paths.clone());
    for path in old.symmetric_difference(&paths) {
        unsafe {
            SHChangeNotify(
                SHCNE_UPDATEITEM as _,
                SHCNF_PATHW | SHCNF_FLUSHNOWAIT,
                w(path).as_ptr().cast(),
                null(),
            )
        }
    }
}
#[derive(Default)]
struct Follow {
    proxy: usize,
    down: bool,
    start: (i32, i32),
    last: (i32, i32),
    cards: Vec<(usize, i32, i32)>,
}
thread_local! {
 static RIGHT:Cell<Option<(i32,i32,std::time::Instant)>>=Cell::new(None);
 static FOLLOW:RefCell<Follow>=RefCell::default();
 static ICONS:RefCell<Vec<Icon>>=RefCell::default();
}
unsafe fn follow() {
    if GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
        VK_LBUTTON
    } else {
        VK_RBUTTON
    } as i32)
        < 0
    {
        let p = point();
        if WindowFromPoint(p) == desk() {
            RIGHT.set(Some((p.x, p.y, std::time::Instant::now())))
        }
    }
    let down = GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
        VK_RBUTTON
    } else {
        VK_LBUTTON
    } as i32)
        < 0;
    let drag = DRAG.get();
    if drag.h != 0 && GetCapture() == drag.h as HWND {
        let mut p = point();
        ScreenToClient(drag.h as _, &mut p);
        if down {
            SendMessageW(drag.h as _, WM_MOUSEMOVE, 1, grid::pack(p));
        } else if drag.moved {
            SendMessageW(drag.h as _, WM_LBUTTONUP, 0, grid::pack(p));
        }
        return;
    }
    if !down && !FOLLOW.with_borrow(|f| f.down) {
        return;
    }
    let mut f = FOLLOW.take();
    if !down {
        if f.proxy != 0 {
            DestroyWindow(f.proxy as _);
            SetTimer(ctrl(), 9, 45, None);
        }
        return;
    }
    let p = local();
    if !f.down {
        f.down = true;
        f.start = (p.x, p.y);
        f.last = f.start;
        if DRAG.get().h == 0 && ED.get().h == 0 && WindowFromPoint(point()) == desk() {
            ICONS.with_borrow(|v| {
                if let Some(i) = hit(v, p) {
                    NOTES.with_borrow(|a| {
                        for n in a {
                            if n.path.as_ref() == Some(&i.path) {
                                f.cards.push((n.h, n.x, n.y))
                            }
                        }
                    })
                }
            });
        }
    }
    move_badges(&mut f, p);
    FOLLOW.replace(f);
}
unsafe fn move_badges(f: &mut Follow, p: POINT) {
    if !f.cards.is_empty() && f.last != (p.x, p.y) {
        let dx = p.x - f.start.0;
        let dy = p.y - f.start.1;
        if dx.abs() + dy.abs() > px(4) || f.last != f.start {
            f.last = (p.x, p.y);
            let (h, x, y) = *f.cards.last().unwrap();
            let mut dest = POINT {
                x: x + dx,
                y: y + dy,
            };
            ClientToScreen(desk(), &mut dest);
            if f.proxy == 0 {
                let side = px(18);
                let overlay = CreateWindowExW(
                    WS_EX_LAYERED
                        | WS_EX_TRANSPARENT
                        | WS_EX_TOOLWINDOW
                        | WS_EX_NOACTIVATE
                        | WS_EX_TOPMOST,
                    w("Lepestok.Card").as_ptr(),
                    null(),
                    WS_POPUP,
                    dest.x,
                    dest.y,
                    side,
                    side,
                    null_mut(),
                    null_mut(),
                    GetModuleHandleW(null()),
                    null(),
                );
                if overlay.is_null() {
                    return;
                }
                f.proxy = overlay as usize;
                SetWindowLongPtrW(overlay, GWLP_USERDATA, h as isize);
                SetLayeredWindowAttributes(overlay, 0, 255, LWA_ALPHA);
                for &(card, _, _) in &f.cards {
                    ShowWindow(card as _, SW_HIDE);
                }
                InvalidateRect(desk(), &area(x, y, side, side), 1);
                ShowWindow(overlay, SW_SHOWNOACTIVATE);
                UpdateWindow(overlay);
            } else {
                SetWindowPos(
                    f.proxy as _,
                    HWND_TOPMOST,
                    dest.x,
                    dest.y,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER,
                );
            }
        }
    }
}
unsafe fn dispatch(action: usize, key: u64) {
    if ED.get().h != 0 {
        close();
        if ED.get().h != 0 {
            return;
        }
    }
    if let Some(n) = notes()
        .iter()
        .rev()
        .find(|n| n.path.as_ref().is_some_and(|p| binding::key(p) == key))
    {
        apply_action(
            n.h as _,
            match action {
                1 => 1,
                2 => 3,
                3 => 5,
                _ => return,
            },
            &notes(),
        )
    }
}
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        desktop::init();
        if std::env::args().any(|a| a == "--probe") {
            let h = desktop::list();
            let mut r = zeroed();
            GetWindowRect(h, &mut r);
            std::fs::write(
                "probe.txt",
                format!(
                    "{h:?} {} {} {} {} {:?}",
                    r.left,
                    r.top,
                    r.right,
                    r.bottom,
                    desktop::icons().map(|v| (
                        v.len(),
                        v.iter()
                            .take(6)
                            .map(|i| (i.x, i.y, i.size))
                            .collect::<Vec<_>>()
                    ))
                ),
            )
            .unwrap();
            return;
        }
        run()
    }
}
use desktop::Icon;
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    fs,
    path::PathBuf,
};
const CLASS: &str = "Lepestok.Rust.Main.v1";
const NEW: u32 = WM_APP + 10;
const SAVE: usize = 4;
const COLORS: [u32; 5] = [0x99ecff, 0xd3f3bf, 0xffe6c6, 0xe3d1ff, 0xffdafa];
const INK: u32 = 0x32322d;
#[derive(Clone, Serialize, Deserialize, Default, Debug, PartialEq)]
struct Note {
    #[serde(default)]
    id: u64,
    #[serde(default)]
    external: bool,
    #[serde(default)]
    cols: i32,
    #[serde(default)]
    rows: i32,
    #[serde(default)]
    width_permille: i32,
    #[serde(default)]
    height_permille: i32,
    #[serde(default)]
    hidden: bool,
    x: i32,
    y: i32,
    text: String,
    color: usize,
    path: Option<String>,
    #[serde(skip)]
    h: usize,
    #[serde(skip)]
    first: i32,
    #[serde(skip)]
    limit: i32,
    #[serde(skip)]
    wheel: i32,
    #[serde(skip)]
    ready: bool,
}
#[derive(Clone, Copy, Default)]
struct Drag {
    h: usize,
    dx: i32,
    dy: i32,
    x: i32,
    y: i32,
    moved: bool,
    edges: u8,
}
#[derive(Clone, Copy, Default)]
struct Editor {
    h: usize,
    edit: usize,
    note: usize,
    bg: usize,
    font: usize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}
thread_local! {
 static NOTES:RefCell<Vec<Note>>=RefCell::new(vec![]);
 static DESK:Cell<usize>=Cell::new(0);
 static CTRL:Cell<usize>=Cell::new(0);
 static DPI:Cell<i32>=Cell::new(96);
 static DRAG:Cell<Drag>=Cell::default();
 static ED:Cell<Editor>=Cell::default();
 static BUSY:Cell<bool>=Cell::new(false);
 static ERROR:Cell<bool>=Cell::new(false);
 static TEST:Cell<bool>=Cell::new(false);
}
fn px(n: i32) -> i32 {
    n * DPI.get() / 96
}
fn desk() -> HWND {
    DESK.get() as _
}
fn ctrl() -> HWND {
    CTRL.get() as _
}
fn notes() -> Vec<Note> {
    NOTES.with_borrow(Clone::clone)
}
fn note(h: HWND) -> Option<Note> {
    NOTES.with_borrow(|v| v.iter().find(|n| n.h == h as usize).cloned())
}
fn change(h: HWND, f: impl FnOnce(&mut Note)) {
    NOTES.with_borrow_mut(|v| {
        if let Some(n) = v.iter_mut().find(|n| n.h == h as usize) {
            f(n)
        }
    })
}
fn data() -> PathBuf {
    if TEST.get() {
        return "test-data".into();
    }
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("LepestokData")
}
fn atomic_write(dir: PathBuf, name: &str, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use windows_sys::Win32::Storage::FileSystem::*;
    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!("{name}.tmp"));
    let dest = if name == "attached" {
        dir.join("attached.txt")
    } else {
        dir.join(format!("{name}.json"))
    };
    let mut file = fs::File::create(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    if unsafe {
        MoveFileExW(
            w(&tmp.to_string_lossy()).as_ptr(),
            w(&dest.to_string_lossy()).as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}
unsafe fn alert(s: &str) {
    MessageBoxW(
        null_mut(),
        w(s).as_ptr(),
        w("Лепесток").as_ptr(),
        MB_ICONWARNING | MB_TOPMOST,
    );
}
fn save_file(dir: PathBuf, list: &[Note]) -> std::io::Result<()> {
    atomic_write(dir, "notes", &serde_json::to_vec_pretty(list)?)
}
unsafe fn save() -> bool {
    if CHANGED.get() {
        read_edit();
    }
    KillTimer(ctrl(), SAVE);
    if let Err(e) = save_file(data(), &notes()) {
        if !ERROR.replace(true) {
            alert(&format!(
                "Не удалось сохранить заметки. Проверьте доступ к папке данных.\n{e}"
            ))
        }
        SetTimer(ctrl(), SAVE, 5000, None);
        false
    } else {
        index_notes();
        if library::record(&notes()).is_err() {
            alert("Не удалось записать историю. Текущие заметки сохранены.");
        }
        launcher::redraw();
        ERROR.set(false);
        true
    }
}
unsafe fn point() -> POINT {
    let mut p = zeroed();
    GetCursorPos(&mut p);
    p
}
unsafe fn local() -> POINT {
    let mut p = point();
    ScreenToClient(desk(), &mut p);
    p
}
unsafe fn rect(h: HWND) -> RECT {
    let mut r = zeroed();
    GetClientRect(h, &mut r);
    r
}
fn area(x: i32, y: i32, a: i32, b: i32) -> RECT {
    RECT {
        left: x,
        top: y,
        right: x + a,
        bottom: y + b,
    }
}
unsafe fn monitor(mut p: POINT) -> RECT {
    ClientToScreen(desk(), &mut p);
    let mut m: MONITORINFO = zeroed();
    m.cbSize = size_of::<MONITORINFO>() as _;
    GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut m);
    m.rcWork
}
unsafe fn paper_side(mut p: POINT) -> i32 {
    ClientToScreen(desk(), &mut p);
    let screen = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
    let mut x = 0;
    let mut y = 0;
    let prior = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let ok = GetDpiForMonitor(screen, MDT_RAW_DPI, &mut x, &mut y) == 0;
    if !prior.is_null() {
        SetThreadDpiAwarenessContext(prior);
    }
    let dpi = if ok && (50..=500).contains(&x) && (50..=500).contains(&y) {
        (x + y) as i32 / 2
    } else {
        DPI.get()
    };
    let side = (dpi * 760 + 127) / 254;
    let r = {
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as _;
        GetMonitorInfoW(screen, &mut info);
        info.rcWork
    };
    side.max(px(165))
        .min((r.right - r.left).min(r.bottom - r.top).max(1))
}
fn dimensions(n: &Note) -> (i32, i32) {
    if n.path.is_some() && !n.external {
        (px(18), px(18))
    } else {
        grid::size(n)
    }
}
unsafe fn fit(n: &mut Note) {
    let (a, b) = dimensions(n);
    let r = monitor(POINT { x: n.x, y: n.y });
    let mut p = POINT {
        x: r.left,
        y: r.top,
    };
    ScreenToClient(desk(), &mut p);
    n.x = n.x.clamp(p.x, p.x + (r.right - r.left - a).max(0));
    n.y = n.y.clamp(p.y, p.y + (r.bottom - r.top - b).max(0));
}
unsafe fn place(n: &Note, top: bool) {
    let editing = ED.get();
    if (editing.note == n.h && editing.h != 0 && editing.bg == 0) || n.external && n.path.is_some()
    {
        ShowWindow(n.h as _, SW_HIDE);
        return;
    }

    let (a, b) = dimensions(n);
    let h = n.h as HWND;
    let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
    let layer = WS_EX_LAYERED as isize;
    if n.path.is_none() && ex & layer == 0 {
        SetWindowRgn(h, null_mut(), 0);
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex | layer);
    }
    if n.path.is_some() && ex & layer != 0 {
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex & !layer);
    }
    SetWindowPos(
        n.h as _,
        HWND_TOP,
        n.x,
        n.y,
        a,
        b,
        SWP_NOACTIVATE | SWP_SHOWWINDOW | if top { 0 } else { SWP_NOZORDER },
    );
    if n.path.is_none() && GetWindowLongPtrW(h, GWL_EXSTYLE) & layer != 0 {
        let dc = GetDC(h);
        let ok = glass::layer(h, dc, n);
        ReleaseDC(h, dc);
        if ok {
            return;
        }
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex & !layer);
    }
    let radius = if n.path.is_none() { px(40) } else { px(4) };
    let shape = CreateRoundRectRgn(0, 0, a + 1, b + 1, radius, radius);
    if !shape.is_null() && SetWindowRgn(n.h as _, shape, 1) == 0 {
        DeleteObject(shape);
    }
    InvalidateRect(n.h as _, null(), 1);
}
unsafe fn create(mut n: Note) {
    if n.id == 0 {
        n.id = library::id()
    }
    fit(&mut n);
    let h = CreateWindowExW(
        WS_EX_NOPARENTNOTIFY | WS_EX_ACCEPTFILES,
        w("Lepestok.Card").as_ptr(),
        w("Стикер").as_ptr(),
        WS_CHILD | WS_CLIPSIBLINGS,
        0,
        0,
        1,
        1,
        desk(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if h.is_null() {
        alert("Не удалось создать стикер на рабочем столе.");
        return;
    }
    n.h = h as _;
    n.ready = false;
    scroll::setup(h);
    NOTES.with_borrow_mut(|v| v.push(n.clone()));
    place(&n, true);
}
unsafe fn new_note() {
    new_at(point())
}
unsafe fn from_menu(fallback: POINT) {
    let p = RIGHT
        .take()
        .filter(|(_, _, t)| t.elapsed().as_secs() < 120)
        .map(|(x, y, _)| POINT { x, y })
        .unwrap_or(fallback);
    new_at(p);
}
unsafe fn new_at(mut p: POINT) {
    ScreenToClient(desk(), &mut p);
    let r = monitor(p);
    let mut origin = POINT {
        x: r.left,
        y: r.top,
    };
    ScreenToClient(desk(), &mut origin);
    let (a, b) = dimensions(&Note {
        x: p.x,
        y: p.y,
        ..Note::default()
    });
    p.x =
        p.x.clamp(origin.x, origin.x + (r.right - r.left - a).max(0));
    p.y =
        p.y.clamp(origin.y, origin.y + (r.bottom - r.top - b).max(0));
    create(Note {
        x: p.x,
        y: p.y,
        ..library::blank()
    });
    save();
}
fn hit(icons: &[Icon], p: POINT) -> Option<&Icon> {
    icons
        .iter()
        .filter(|i| {
            p.x >= i.x - 12 && p.x < i.x + i.size + 12 && p.y >= i.y - 5 && p.y < i.y + i.size + 38
        })
        .min_by_key(|i| (p.x - i.x - i.size / 2).abs() + (p.y - i.y - i.size / 2).abs())
}
unsafe fn anchor(n: &mut Note, i: &Icon) {
    n.external = false;
    n.path = Some(i.path.clone());
    n.x = i.x + (i.size - px(18)).max(0);
    n.y = i.y;
    fit(n)
}
unsafe fn refresh() {
    if BUSY.replace(true) {
        return;
    }
    if IsWindow(desk()) == 0 {
        let h = desktop::list();
        if !h.is_null() {
            DESK.set(h as _);
            let old = NOTES.with_borrow_mut(std::mem::take);
            for n in old {
                create(n)
            }
        }
    }
    if FOLLOW.with_borrow(|f| f.cards.is_empty())
        && DRAG.get().h == 0
        && ED.get().h == 0
        && !desk().is_null()
        && NOTES.with_borrow(|v| v.iter().any(|n| n.path.is_some() && !n.external))
    {
        if let Ok(icons) = desktop::icons() {
            ICONS.replace(icons.clone());
            let mut dirty = false;
            for mut n in notes() {
                if n.external {
                    continue;
                }
                if let Some(i) = icons.iter().find(|i| Some(&i.path) == n.path.as_ref()) {
                    let prev = (n.x, n.y);
                    anchor(&mut n, i);
                    if prev != (n.x, n.y) {
                        change(n.h as _, |a| {
                            a.x = n.x;
                            a.y = n.y
                        });
                        place(&n, false);
                        dirty = true
                    }
                }
            }
            if dirty {
                save();
            }
        }
    }
    BUSY.set(false);
}
unsafe fn fill(dc: HDC, r: RECT, c: u32) {
    let brush = CreateSolidBrush(c);
    FillRect(dc, &r, brush);
    DeleteObject(brush);
}
unsafe fn font(size: i32, bold: bool) -> HFONT {
    CreateFontW(
        -px(size),
        0,
        0,
        0,
        if bold { 600 } else { 400 },
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        w(if bold {
            "Segoe UI Semibold"
        } else {
            "Segoe UI"
        })
        .as_ptr(),
    )
}
unsafe fn label(dc: HDC, s: &str, mut r: RECT, size: i32, bold: bool, flags: u32, c: u32) {
    let f = font(size, bold);
    let prev = SelectObject(dc, f);
    SetBkMode(dc, TRANSPARENT as _);
    SetTextColor(dc, style::fg(c));
    DrawTextW(dc, w(s).as_ptr(), -1, &mut r, flags | DT_NOPREFIX);
    SelectObject(dc, prev);
    DeleteObject(f);
}
unsafe fn paint_card(h: HWND, dc: HDC, n: &Note) {
    let r = rect(h);
    let a = r.right;
    let b = r.bottom;
    let color = COLORS[n.color % 5];
    if n.path.is_some() && !n.external {
        fill(dc, r, INK);
        fill(dc, area(1, 1, a - 2, b - 2), color);
        fill(dc, area(px(4), px(5), px(10), px(2)), INK);
        fill(dc, area(px(4), px(9), px(7), px(2)), INK);
        for j in 0..px(6) {
            fill(dc, area(a - j, b - px(6) + j, j, 1), INK)
        }
        return;
    }
    fill(
        dc,
        r,
        if style::native() {
            style::get().plate
        } else {
            0x302c2c
        },
    );
    glass::surface(dc, r, color, 20, 3);
    card_content(h, dc, n, r);
}
unsafe fn card_content(h: HWND, dc: HDC, n: &Note, r: RECT) {
    let a = r.right;
    let color = COLORS[n.color % 5];
    glass::shine(h, dc);
    glass::surface(dc, area(a - px(68), px(4), px(60), px(27)), 0xffffff, 14, 8);
    glass::surface(dc, area(px(16), px(13), px(9), px(9)), color, 5, 0);
    let single = DT_SINGLELINE | DT_END_ELLIPSIS;
    let title = if n.hidden {
        "ЗАМЕТКА"
    } else {
        n.path
            .as_ref()
            .and_then(|s| std::path::Path::new(s).file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("ЗАМЕТКА")
    };
    label(
        dc,
        title,
        area(px(33), px(10), a - px(102), px(20)),
        12,
        true,
        single,
        0xd3c9c7,
    );
    label(
        dc,
        "•••",
        area(a - px(31), px(7), px(30), px(21)),
        14,
        true,
        single,
        0xfff9f8,
    );
    privacy::eye(dc, a, color, n.hidden);
    if n.hidden {
        privacy::mask(dc, color, a);
    } else {
        scroll::paint(h, dc, n, r);
    }
    grid::paint(dc, r);
}
// Capture only the active monitor. A reduced bitmap stays in memory until closing.
unsafe fn background(r: RECT) -> usize {
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let (a, b) = (r.right - r.left, r.bottom - r.top);
    let bmp = CreateCompatibleBitmap(screen, a / 14, b / 14);
    let old = SelectObject(dc, bmp);
    SetStretchBltMode(dc, HALFTONE);
    SetBrushOrgEx(dc, 0, 0, null_mut());
    StretchBlt(
        dc,
        0,
        0,
        a / 14,
        b / 14,
        screen,
        r.left,
        r.top,
        a,
        b,
        SRCCOPY | CAPTUREBLT,
    );
    if TEST.get() {
        fill(dc, area(0, 0, a / 14, b / 14), 0x6a5560);
        fill(dc, area(a / 28, 0, a / 28, b / 14), 0x6b4432);
    }
    let tint = CreateCompatibleDC(screen);
    let pix = CreateCompatibleBitmap(screen, 1, 1);
    let t = SelectObject(tint, pix);
    fill(tint, area(0, 0, 1, 1), 0x241d19);
    GdiAlphaBlend(
        dc,
        0,
        0,
        a / 14,
        b / 14,
        tint,
        0,
        0,
        1,
        1,
        BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 115,
            AlphaFormat: 0,
        },
    );
    SelectObject(tint, t);
    DeleteObject(pix);
    DeleteDC(tint);
    SelectObject(dc, old);
    DeleteDC(dc);
    ReleaseDC(null_mut(), screen);
    bmp as _
}
unsafe fn paint_editor(dc: HDC, e: Editor) {
    if e.bg == 0 {
        quick::paint(dc, e);
        return;
    }
    let r = rect(e.h as _);
    let src = CreateCompatibleDC(dc);
    let old = SelectObject(src, e.bg as _);
    SetStretchBltMode(dc, HALFTONE);
    SetBrushOrgEx(dc, 0, 0, null_mut());
    StretchBlt(
        dc,
        0,
        0,
        r.right,
        r.bottom,
        src,
        0,
        0,
        r.right / 14,
        r.bottom / 14,
        SRCCOPY,
    );
    SelectObject(src, old);
    DeleteDC(src);
    let Some(n) = note(e.note as _) else { return };
    let (x, y, a, b) = (e.x, e.y, e.width, e.height);
    let color = COLORS[n.color % 5];
    glass::surface(dc, area(x, y, a, b), 0, 24, 2);
    glass::surface(
        dc,
        area(x + px(23), y + px(25), px(13), px(13)),
        color,
        7,
        0,
    );
    glass::surface(
        dc,
        area(x + px(12), y + px(65), a - px(24), b - px(131)),
        if style::native() {
            style::get().plate
        } else {
            0x332e2d
        },
        15,
        0,
    );
    label(
        dc,
        n.path.as_deref().unwrap_or("Моя заметка"),
        area(x + px(48), y + px(18), a - px(68), px(30)),
        19,
        true,
        DT_SINGLELINE | DT_PATH_ELLIPSIS,
        0xfff9f8,
    );
    label(
        dc,
        "Автосохранение   ·   Esc — закрыть",
        area(x + px(24), y + b - px(43), a - px(165), px(23)),
        14,
        false,
        DT_SINGLELINE | DT_END_ELLIPSIS,
        0xc9bfbd,
    );
    glass::surface(
        dc,
        area(x + a - px(128), y + b - px(52), px(108), px(38)),
        0xe0c9cc,
        19,
        9,
    );
    label(
        dc,
        "Готово",
        area(x + a - px(128), y + b - px(52), px(108), px(38)),
        16,
        true,
        DT_SINGLELINE | DT_CENTER | DT_VCENTER,
        0xffffff,
    );
}
unsafe fn open(h: HWND) {
    edit_note(h, false)
}
unsafe fn edit_note(h: HWND, new_blank: bool) {
    if ED.get().h != 0 {
        SetForegroundWindow(ED.get().h as _);
        return;
    }
    let Some(n) = note(h) else { return };
    if n.hidden && !(new_blank && n.text.is_empty()) {
        return;
    }
    let r = if n.external {
        monitor(local())
    } else {
        monitor(POINT {
            x: n.x + 20,
            y: n.y + 20,
        })
    };
    let (a, b) = (r.right - r.left, r.bottom - r.top);
    let (width, height) = (px(640).min(a - 32), px(480).min(b - 32));
    let (x, y) = ((a - width) / 2, (b - height) / 2);
    let bg = background(r);
    let win = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        w("Lepestok.Editor").as_ptr(),
        w("Лепесток").as_ptr(),
        WS_POPUP | WS_CLIPCHILDREN,
        r.left,
        r.top,
        a,
        b,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    let edit = CreateWindowExW(
        0,
        w("EDIT").as_ptr(),
        null(),
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | (ES_MULTILINE | ES_WANTRETURN | ES_AUTOVSCROLL) as u32,
        x + px(24),
        y + px(84),
        width - px(40),
        height - px(166),
        win,
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if edit.is_null() || !load_text(edit, &n.text) {
        DestroyWindow(win);
        DeleteObject(bg as _);
        alert("Не удалось открыть редактор.");
        return;
    }
    glass::dark_control(edit);
    let f = font(20, false);
    SendMessageW(edit, WM_SETFONT, f as _, 1);

    ED.set(Editor {
        h: win as _,
        edit: edit as _,
        note: h as _,
        bg,
        font: f as _,
        x,
        y,
        width,
        height,
    });
    ShowWindow(win, SW_SHOW);
    SetForegroundWindow(win);
    SetFocus(edit);
    SendMessageW(edit, 0xb1, usize::MAX, -1);
}
unsafe fn load_text(edit: HWND, text: &str) -> bool {
    // CreateWindowExW cannot carry very long strings in its title argument.
    let value = w(text);
    SendMessageW(edit, 0xc5, 1000000.max(value.len()), 0);
    SetWindowTextW(edit, value.as_ptr()) != 0
        && GetWindowTextLengthW(edit) as usize == value.len() - 1
}
thread_local! {static CHANGED:Cell<bool>=Cell::new(false);}
unsafe fn read_edit() {
    CHANGED.set(false);
    let e = ED.get();
    if e.edit == 0 {
        return;
    }
    let mut buf = vec![0; GetWindowTextLengthW(e.edit as _) as usize + 1];
    let len = GetWindowTextW(e.edit as _, buf.as_mut_ptr(), buf.len() as _) as usize;
    change(e.note as _, |n| {
        n.ready = false;
        n.text = String::from_utf16_lossy(&buf[..len])
    });
}
unsafe fn close() {
    let e = ED.get();
    if e.h == 0 {
        return;
    }
    read_edit();
    if !save() {
        return;
    }
    quick::cancel();
    ED.set(Editor::default());
    if library::record(&notes()).is_err() {
        alert("История не сохранена.");
    }
    launcher::redraw();
    DestroyWindow(e.h as _);
    if e.bg != 0 {
        DeleteObject(e.bg as _);
    }
    DeleteObject(e.font as _);
    if e.bg == 0 {
        if let Some(n) = note(e.note as _) {
            place(&n, true)
        }
    } else {
        InvalidateRect(e.note as _, null(), 1);
    }
}
unsafe fn menu(h: HWND) {
    let m = CreatePopupMenu();
    let p = point();
    let add = |id, s: &str| {
        AppendMenuW(m, MF_STRING, id, w(s).as_ptr());
    };
    let hidden = note(h).is_some_and(|n| n.hidden);
    if hidden {
        add(7, "Показать текст");
    } else {
        add(1, "Открыть заметку");
    }
    add(2, "Создать заметку");
    if note(h).is_some_and(|n| n.path.is_some()) {
        add(3, "Открепить заметку");
    }
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    for (i, title) in ["Лимон", "Мята", "Небо", "Персик", "Сирень"]
        .iter()
        .enumerate()
    {
        add(10 + i, title);
    }
    if !hidden {
        add(7, "Скрыть текст");
    }
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    let all = notes();
    let sub = CreatePopupMenu();
    for (i, n) in all.iter().enumerate() {
        let s = privacy::caption(n);
        AppendMenuW(
            sub,
            MF_STRING,
            100 + i,
            w(&format!("{}. {}", i + 1, s)).as_ptr(),
        );
    }
    AppendMenuW(m, MF_POPUP, sub as _, w("Все заметки").as_ptr());
    if !hidden && note(h).is_some_and(|n| n.path.is_none()) {
        add(15, "Диктовать в заметку");
        add(16, "Уменьшить стикер");
        add(17, "Увеличить стикер");
        add(18, "Исходный размер");
    }
    add(8, "Открыть лаунчер");
    add(6, "Как пользоваться");
    add(5, "Удалить заметку…");
    SetForegroundWindow(ctrl());
    if TEST.get() {
        palette::verify(m);
    }
    let id = popup::track(m, p, true);
    if TEST.get() {
        KillTimer(ctrl(), 87);
        return;
    }
    apply_action(h, id, &all);
}
unsafe fn reveal(h: HWND) -> bool {
    if !note(h).is_some_and(|n| n.hidden) {
        return true;
    }
    if MessageBoxW(
        null_mut(),
        w("Показать текст этой заметки и отключить его скрытие?").as_ptr(),
        w("Лепесток").as_ptr(),
        MB_YESNO | MB_DEFBUTTON2 | MB_TOPMOST,
    ) != IDYES
    {
        return false;
    }
    privacy::toggle(h);
    true
}
unsafe fn apply_action(h: HWND, id: usize, all: &[Note]) {
    match id {
        6 => {
            if let Ok(path) = std::env::current_exe() {
                let guide = path.with_file_name("Lepestok.Uninstall.exe");
                if std::process::Command::new(guide)
                    .arg("--guide")
                    .spawn()
                    .is_err()
                {
                    alert("Обучение доступно в установщике Лепестка.");
                }
            }
        }
        8 => launcher::show(),
        7 => privacy::toggle(h),
        1 => {
            if reveal(h) {
                open(h)
            }
        }
        2 => new_note(),
        3 => {
            if let Some(mut n) = note(h) {
                n.path = None;
                n.external = false;
                fit(&mut n);
                change(h, |v| *v = n.clone());
                place(&n, true);
                save();
            }
        }
        5 => {
            if confirm::ask() {
                library::trash(h);
            }
        }
        15 => quick::start(h, false, true),
        16..=18 => grid::preset(h, id),
        10..=14 => {
            change(h, |n| n.color = id - 10);
            InvalidateRect(h, null(), 1);
            save();
        }
        100.. => {
            if let Some(n) = all.get(id - 100) {
                place(n, true);
                open(n.h as _)
            }
        }
        _ => {}
    }
}
unsafe extern "system" fn card(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let source = GetWindowLongPtrW(h, GWLP_USERDATA);
            if let Some(n) = note(if source == 0 { h } else { source as HWND }) {
                if source == 0
                    && n.path.is_none()
                    && GetWindowLongPtrW(h, GWL_EXSTYLE) & WS_EX_LAYERED as isize != 0
                    && glass::layer(h, dc, &n)
                {
                    EndPaint(h, &ps);
                    return 0;
                }
                let r = rect(h);
                let mem = CreateCompatibleDC(dc);
                let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
                if bmp.is_null() {
                    paint_card(h, dc, &n)
                } else {
                    let old = SelectObject(mem, bmp);
                    paint_card(h, mem, &n);
                    BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY);
                    SelectObject(mem, old);
                    DeleteObject(bmp);
                }
                DeleteDC(mem);
            }
            EndPaint(h, &ps);
        }
        WM_SETCURSOR if note(h).is_some_and(|n| n.path.is_none()) => {
            let mut p = point();
            ScreenToClient(h, &mut p);
            if grid::cursor(grid::edges(h, p)) {
                return 1;
            }
            return DefWindowProcW(h, msg, wp, lp);
        }
        WM_MOUSEWHEEL => scroll::legacy(h, wp),
        WM_DESTROY => scroll::cleanup(h),
        WM_DROPFILES => files::dropped(h, wp as _),
        WM_RBUTTONUP => menu(h),
        WM_LBUTTONDOWN => {
            if let Some(n) = note(h) {
                let client = grid::mouse(lp);
                let p = POINT {
                    x: n.x + client.x,
                    y: n.y + client.y,
                };
                if privacy::hit(&n, p) {
                    privacy::toggle(h);
                    return 0;
                }
                if (n.path.is_none() || n.external)
                    && p.x - n.x > dimensions(&n).0 - px(36)
                    && p.y - n.y < px(30)
                {
                    menu(h);
                    return 0;
                }
                place(&n, true);
                SetCapture(h);
                DRAG.set(Drag {
                    h: h as _,
                    dx: p.x - n.x,
                    dy: p.y - n.y,
                    x: p.x,
                    y: p.y,
                    moved: false,
                    edges: if n.path.is_none() {
                        grid::edges(h, client)
                    } else {
                        0
                    },
                });
            }
        }
        WM_MOUSEMOVE if DRAG.get().h == h as usize => {
            let mut d = DRAG.get();
            if d.edges != 0 {
                let c = grid::mouse(lp);
                let offset = POINT {
                    x: c.x - d.dx,
                    y: c.y - d.dy,
                };
                if d.moved || offset.x.abs() + offset.y.abs() >= px(2) {
                    d.moved = true;
                    DRAG.set(d);
                    grid::resize(h, d, offset, false);
                }
                return 0;
            }
            let p = local();
            if d.moved || (p.x - d.x).abs() + (p.y - d.y).abs() > px(5) {
                if d.moved && p.x == d.x && p.y == d.y {
                    return 0;
                }
                d.x = p.x;
                d.y = p.y;
                d.moved = true;
                DRAG.set(d);
                explorer::ghost(
                    NOTES.with_borrow(|v| v.iter().find(|n| n.h == d.h).map_or(0, |n| n.color)),
                );
                SetWindowPos(
                    h,
                    HWND_TOP,
                    p.x - d.dx,
                    p.y - d.dy,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
                // Windows moves the existing layer. Refresh wallpaper at the drop point.
            }
        }
        WM_LBUTTONUP if DRAG.get().h == h as usize => {
            let d = DRAG.replace(Drag::default());
            ReleaseCapture();
            explorer::hide_ghost();
            if d.edges != 0 {
                let c = grid::mouse(lp);
                let offset = POINT {
                    x: c.x - d.dx,
                    y: c.y - d.dy,
                };
                if d.moved || offset.x.abs() + offset.y.abs() >= px(2) {
                    grid::resize(h, d, offset, true)
                }
                return 0;
            }
            if !d.moved {
                quick::start(h, false, false)
            } else if let Some(mut n) = note(h) {
                let p = local();
                if GetKeyState(VK_SHIFT as i32) >= 0 && explorer::release(&n) {
                    return 0;
                }
                n.x = p.x - d.dx;
                n.y = p.y - d.dy;
                if !n.external {
                    n.path = None;
                }
                if GetKeyState(VK_SHIFT as i32) >= 0 {
                    if let Ok(icons) = desktop::icons() {
                        if let Some(i) = hit(&icons, p).filter(|_| {
                            WindowFromPoint(point()) == desk() || WindowFromPoint(point()) == h
                        }) {
                            anchor(&mut n, i);
                            ICONS.replace(icons.clone());
                        }
                    }
                }
                grid::snap(&mut n);
                fit(&mut n);
                NOTES.with_borrow_mut(|v| {
                    v.retain(|a| a.h != n.h);
                    v.push(n.clone())
                });
                place(&n, true);
                save();
            }
        }
        WM_CAPTURECHANGED if DRAG.get().h == h as usize => {
            DRAG.set(Drag::default());
            explorer::hide_ghost();
            if let Some(n) = note(h) {
                place(&n, true)
            }
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
unsafe extern "system" fn editor(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let e = ED.get();
    if e.h != h as usize {
        return DefWindowProcW(h, msg, wp, lp);
    }
    match msg {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            if e.bg != 0 || !quick::render(e) {
                paint_editor(dc, e);
            }
            EndPaint(h, &ps);
        }
        WM_TIMER if e.bg == 0 && wp == 73 => quick::pulse(e),
        WM_CTLCOLOREDIT => return glass::edit_colors(wp as _),
        WM_COMMAND if wp >> 16 == 0x300 => {
            CHANGED.set(true);
            if e.bg == 0 {
                InvalidateRect(h, null(), 0);
            }
            SetTimer(ctrl(), SAVE, 350, None);
        }
        WM_LBUTTONDOWN => {
            let x = (lp & 65535) as i32 - e.x;
            let y = (lp >> 16) as i32 - e.y;
            if e.bg == 0 {
                quick::click(e, x, y);
                return 0;
            }
            if x < 0
                || y < 0
                || x >= e.width
                || y >= e.height
                || (x >= e.width - px(128) && y >= e.height - px(54))
            {
                close()
            } else {
                SetFocus(e.edit as _);
            }
        }
        WM_EXITSIZEMOVE if e.bg == 0 => {
            let mut pos = POINT { x: 0, y: 0 };
            ClientToScreen(h, &mut pos);
            ScreenToClient(desk(), &mut pos);
            if let Some(mut n) = note(e.note as _) {
                n.x = pos.x;
                n.y = pos.y;
                grid::snap(&mut n);
                fit(&mut n);
                change(e.note as _, |old| *old = n.clone());
                place(&n, false);
                let mut screen = POINT { x: n.x, y: n.y };
                ClientToScreen(desk(), &mut screen);
                SetWindowPos(
                    h,
                    null_mut(),
                    screen.x,
                    screen.y,
                    0,
                    0,
                    SWP_NOZORDER | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                save();
            }
        }
        WM_ACTIVATE if wp & 65535 == 0 && e.bg == 0 && !quick::voice_active() => {
            PostMessageW(h, WM_APP + 88, 0, 0);
        }
        m if m == WM_APP + 88 && GetForegroundWindow() != h => close(),
        WM_CLOSE => close(),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
unsafe extern "system" fn controller(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => quick::hot(wp as _),
        WM_TIMER if wp == 64 => quick::tick(),
        WM_DRAWITEM if wp == 0 && lp != 0 => return popup::draw(lp),
        WM_MEASUREITEM if wp == 0 && lp != 0 => return popup::measure(lp),
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE
            if msg == WM_DISPLAYCHANGE || wp == SPI_SETDESKWALLPAPER as usize =>
        {
            glass::refresh_wall();
            for n in notes() {
                InvalidateRect(n.h as _, null(), 0);
            }
        }
        WM_THEMECHANGED | WM_SETTINGCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED if style::native() => {
            style::redraw()
        }
        launcher::SHOW => launcher::show(),
        launcher::TRAY => launcher::notify(lp as u32),
        m if launcher::restarted(m) => launcher::tray(true),
        WM_COPYDATA => return files::receive(lp),
        files::PICK => files::choose(),
        NEW => from_menu(POINT {
            x: wp as i32,
            y: lp as i32,
        }),
        WM_TIMER if wp == 87 && TEST.get() => palette::inspect(),
        WM_TIMER if wp == SAVE => {
            save();
        }
        WM_INPUT => {
            scroll::raw(lp);
            return DefWindowProcW(h, msg, wp, lp);
        }
        WM_TIMER if wp == 41 => explorer::scan(),
        WM_TIMER if wp == 12 => {
            scroll::track();
            explorer::render();
        }
        WM_TIMER if wp == 8 => {
            follow();
            if DRAG.get().h == 0 {
                glass::track();
            }
            explorer::tick();
        }
        WM_TIMER if wp == 9 => {
            KillTimer(h, 9);
            refresh();
            for n in notes() {
                if n.path.is_some() && !n.external {
                    place(&n, false)
                }
            }
        }
        m if m == NEW + 1 => dispatch(wp, lp as u64),
        WM_TIMER => refresh(),
        WM_QUERYENDSESSION => {
            read_edit();
            save();
            return 1;
        }
        WM_CLOSE => {
            close();
            if ED.get().h == 0 {
                quick::stop();
                explorer::stop();
                launcher::shutdown();
                for n in notes() {
                    DestroyWindow(n.h as _);
                }
                DestroyWindow(h);
            }
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
unsafe fn register(name: &str, proc: WNDPROC) {
    let name = w(name);
    let mut c: WNDCLASSW = zeroed();
    c.hInstance = GetModuleHandleW(null());
    c.lpfnWndProc = proc;
    c.lpszClassName = name.as_ptr();
    c.hCursor = LoadCursorW(
        null_mut(),
        if proc.is_some() && name == w("Lepestok.Card") {
            IDC_HAND
        } else {
            IDC_ARROW
        },
    );
    RegisterClassW(&c);
}
unsafe fn run() {
    let args = std::env::args().collect::<Vec<_>>();
    let file = if args.get(1).map(String::as_str) == Some("--file") {
        args.get(2).cloned()
    } else {
        args.get(1)
            .filter(|s| std::path::Path::new(s).is_absolute())
            .cloned()
    };
    let home = args.len() == 1 || args.iter().any(|a| a == "--launcher" || a == "--welcome");
    let new = args.iter().any(|a| a == "--new");
    let origin = args
        .get(2)
        .and_then(|v| v.parse::<i32>().ok())
        .zip(args.get(3).and_then(|v| v.parse::<i32>().ok()))
        .map(|(x, y)| POINT { x, y })
        .unwrap_or_else(|| point());
    let test = args.iter().any(|a| a == "--test-ui");
    TEST.set(test);
    if test {
        std::panic::set_hook(Box::new(|p| {
            let _ = std::fs::write("test-error.txt", p.to_string());
        }));
    }
    let class = if test { "Lepestok.Test" } else { CLASS };
    let lock = windows_sys::Win32::System::Threading::CreateMutexW(null(), 0, w(class).as_ptr());
    if !lock.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
        for _ in 0..100 {
            if !FindWindowW(w(class).as_ptr(), null()).is_null() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    let attached = if args.get(1).map(String::as_str) == Some("--attached") {
        args.get(2)
            .and_then(|a| a.parse::<usize>().ok())
            .zip(args.get(3).and_then(|b| b.parse::<u64>().ok()))
    } else {
        None
    };
    let other = FindWindowW(w(class).as_ptr(), null());
    if !other.is_null() {
        if home {
            PostMessageW(other, launcher::SHOW, 0, 0);
        }
        if let Some(path) = file {
            files::forward(other, &path);
            return;
        }
        if let Some((action, key)) = attached {
            PostMessageW(other, NEW + 1, action, key as isize);
        }
        if new {
            PostMessageW(other, NEW, origin.x as usize, origin.y as isize);
        }
        return;
    }
    let mut list = desktop::list();
    for _ in 0..30 {
        if !list.is_null() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        list = desktop::list()
    }
    if list.is_null() {
        alert("Не найден рабочий стол Проводника.");
        return;
    }
    DESK.set(list as _);
    DPI.set(GetDpiForSystem() as _);
    let path = data().join("notes.json");
    let mut old: Vec<Note> = vec![];
    if !test && path.exists() {
        match fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
        {
            Some(v) => old = v,
            None => {
                alert("Не удалось прочитать notes.json. Файл оставлен без изменений.");
                return;
            }
        }
    }
    if !library::load() {
        alert("Не удалось прочитать library.json. Данные не изменены.");
        return;
    }
    library::prepare(&mut old);
    style::refresh();
    register(class, Some(controller));
    register("Lepestok.Card", Some(card));
    register("Lepestok.Editor", Some(editor));
    let h = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        w(class).as_ptr(),
        w("Лепесток").as_ptr(),
        WS_POPUP,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    CTRL.set(h as _);
    if !test {
        quick::init();
    }
    launcher::init();
    explorer::init();
    let expected = old.len();
    for n in old {
        create(n)
    }
    if NOTES.with_borrow(Vec::len) != expected {
        launcher::shutdown();
        alert("Не все стикеры открылись. Сохранённые данные оставлены без изменений.");
        return;
    }
    if new || test {
        new_at(origin)
    }
    if test {
        let n = notes()[0].clone();
        assert_ne!(IsWindowVisible(n.h as _), 0);
        open(n.h as _);
        let e = ED.get();
        assert_ne!(e.edit, 0);
        SetWindowTextW(e.edit as _, w("Тест 📝\r\nПривет").as_ptr());
        UpdateWindow(e.h as _);
        let dc = GetDC(e.h as _);
        let buf = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, e.width, e.height);
        let prev = SelectObject(buf, bmp);
        SetViewportOrgEx(buf, -e.x, -e.y, null_mut());
        paint_editor(buf, e);
        SetViewportOrgEx(buf, px(24), px(84), null_mut());
        SendMessageW(e.edit as _, WM_PRINTCLIENT, buf as _, PRF_CLIENT as _);
        SetViewportOrgEx(buf, 0, 0, null_mut());
        palette::save_image(dc, buf, e.width, e.height, "editor");
        SelectObject(buf, prev);
        DeleteObject(bmp);
        DeleteDC(buf);
        ReleaseDC(e.h as _, dc);
        close();
        let saved: Vec<Note> =
            serde_json::from_slice(&fs::read(data().join("notes.json")).unwrap()).unwrap();
        assert_eq!(saved[0].text, "Тест 📝\r\nПривет");
        let card = n.h as HWND;
        if args.iter().any(|a| a == "--measure") {
            measure_cards(card);
            return;
        }
        grid::verify(card);
        quick::verify(card);
        confirm::verify();
        privacy::verify(card);
        files::verify(card);
        menu(card);
        let swatches = palette::CHECKED.get();
        change(card, |v| {
            v.text =
                "ОченьДлинноеСлово".repeat(12) + "\r\n" + &"Строка текста\r\n".repeat(50) + "Итог";
            v.ready = false;
        });
        InvalidateRect(card, null(), 0);
        UpdateWindow(card);
        assert!(note(card).unwrap().limit > 3);
        let layout = GetDlgItem(card, 77);
        let count = SendMessageW(layout, 0xba, 0, 0);
        let mut line = [0u16; 80];
        line[0] = 80;
        let len = SendMessageW(layout, 0xc4, (count - 1) as _, line.as_mut_ptr() as _) as usize;
        assert_eq!(String::from_utf16_lossy(&line[..len]), "Итог");
        scroll::wheel(card, -60);
        scroll::wheel(card, -60);
        assert_eq!(note(card).unwrap().first, 3);
        scroll::wheel(card, -12000);
        let last = note(card).unwrap();
        assert_eq!(last.first, last.limit);
        UpdateWindow(card);
        scroll::wheel(card, 12000);
        assert_eq!(note(card).unwrap().first, 0);
        change(card, |v| {
            v.text = "Короткая".into();
            v.ready = false;
        });
        InvalidateRect(card, null(), 0);
        UpdateWindow(card);
        assert_eq!(note(card).unwrap().limit, 0);
        library::verify(card);
        export::verify();
        launcher::verify();
        explorer::verify();
        let icons = desktop::icons().unwrap();
        let mut checked = 0;
        for icon in icons.iter().take(8) {
            let picked = hit(
                &icons,
                POINT {
                    x: icon.x + icon.size / 2,
                    y: icon.y + icon.size / 2,
                },
            )
            .unwrap();
            assert_eq!(picked.path, icon.path);
            let mut attached = n.clone();
            anchor(&mut attached, picked);
            place(&attached, true);
            change(n.h as _, |a| *a = attached);
            refresh();
            assert_eq!(note(n.h as _).unwrap().path.as_ref(), Some(&picked.path));
            let a = note(n.h as _).unwrap();
            assert!(dimensions(&a).0 <= px(18));
            let mut f = Follow {
                proxy: 0,
                down: true,
                start: (a.x, a.y),
                last: (a.x, a.y),
                cards: vec![(a.h, a.x, a.y)],
            };
            for step in 1..=4 {
                move_badges(
                    &mut f,
                    POINT {
                        x: a.x + step * 8,
                        y: a.y + step * 5,
                    },
                );
                let mut pos = POINT { x: 0, y: 0 };
                assert_ne!(f.proxy, 0);
                assert_eq!(IsWindowVisible(a.h as _), 0);
                ClientToScreen(f.proxy as _, &mut pos);
                ScreenToClient(desk(), &mut pos);
                assert_eq!((pos.x, pos.y), (a.x + step * 8, a.y + step * 5));
            }
            DestroyWindow(f.proxy as _);
            assert_eq!(IsWindow(f.proxy as _), 0);
            dispatch(2, binding::key(&picked.path));
            assert!(note(n.h as _).unwrap().path.is_none());
            checked += 1;
        }
        DestroyWindow(n.h as _);
        NOTES.with_borrow_mut(|v| v.clear());
        let mut tested = 0;
        let mut sizes = Vec::new();
        for x in [
            GetSystemMetrics(SM_XVIRTUALSCREEN) + 30,
            30,
            GetSystemMetrics(SM_XVIRTUALSCREEN) + GetSystemMetrics(SM_CXVIRTUALSCREEN) - 30,
        ] {
            let mut p = POINT { x, y: 120 };
            ScreenToClient(desk(), &mut p);
            let r = monitor(p);
            let target = (r.left + 50, r.top + 60);
            RIGHT.set(Some((target.0, target.1, std::time::Instant::now())));
            from_menu(POINT {
                x: target.0 + 200,
                y: target.1 + 120,
            });
            let n = notes()[0].clone();
            let mut actual: RECT = zeroed();
            GetWindowRect(n.h as _, &mut actual);
            assert_eq!((actual.left, actual.top), target);
            assert_eq!(actual.right - actual.left, actual.bottom - actual.top);
            sizes.push(actual.right - actual.left);
            DestroyWindow(n.h as _);
            NOTES.with_borrow_mut(|v| v.clear());
            new_at(POINT {
                x: r.right - 1,
                y: r.bottom - 1,
            });
            let n = notes()[0].clone();
            GetWindowRect(n.h as _, &mut actual);
            assert_eq!((actual.right, actual.bottom), (r.right, r.bottom));
            DestroyWindow(n.h as _);
            NOTES.with_borrow_mut(|v| v.clear());
            tested += 1;
        }
        fs::write(
            "ui-ok.txt",
            format!(
                "ok export tray launcher history trash files privacy; {swatches} colors; {checked} badges; {tested} click and edge pairs; sizes {sizes:?}"
            ),
        )
        .unwrap();
        return;
    }
    if !notes().is_empty() {
        save();
    } else {
        index_notes();
    }
    if home || args.iter().any(|s| s == "--restore") && library::DB.with_borrow(|db| db.open_start)
    {
        launcher::show();
    }
    if let Some(path) = file {
        files::queue(path)
    }
    refresh();
    if let Some((action, key)) = attached {
        dispatch(action, key)
    }
    SetTimer(h, 12, 100, None);
    SetTimer(h, 8, 16, None);
    SetTimer(h, 1, 1800, None);
    let mut m: MSG = zeroed();
    loop {
        if FOLLOW.with_borrow(|f| !f.cards.is_empty())
            && PeekMessageW(&mut m, null_mut(), 0, 0, PM_NOREMOVE) == 0
        {
            MsgWaitForMultipleObjectsEx(0, null(), 4, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            follow();
            continue;
        }
        if GetMessageW(&mut m, null_mut(), 0, 0) <= 0 {
            break;
        }
        if m.message == WM_KEYDOWN && ED.get().h != 0 && m.wParam == VK_F2 as usize {
            let e = ED.get();
            if e.bg == 0 {
                quick::click(e, e.width - px(52), 0);
            }
            continue;
        }
        if m.message == WM_KEYDOWN && launcher::search_key(m.wParam) {
            continue;
        }
        if m.message == WM_KEYDOWN && m.wParam == 27 && launcher::escape() {
            continue;
        }
        if ED.get().h != 0 && m.message == WM_KEYDOWN {
            let control = GetKeyState(VK_CONTROL as i32) < 0;
            if m.wParam == 27 || control && m.wParam == 13 {
                close();
                continue;
            }
            if control && m.wParam == 65 {
                SendMessageW(ED.get().edit as _, 0xb1, 0, -1);
                continue;
            }
        }
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
}

unsafe fn measure_cards(card: HWND) {
    let mut report = String::new();
    for ratio in [1000, 3000] {
        change(card, |v| {
            v.text = "Сроки и задачи на неделю • тестирование\r\n".repeat(3000);
            v.ready = false;
            v.width_permille = ratio;
            v.height_permille = ratio;
            v.first = 0;
        });
        let mut n = note(card).unwrap();
        fit(&mut n);
        change(card, |v| *v = n.clone());
        place(&n, true);
        UpdateWindow(card);
        let r = rect(card);
        let start = std::time::Instant::now();
        for _ in 0..18 {
            scroll::wheel(card, -120);
            UpdateWindow(card);
        }
        let scroll_ms = start.elapsed().as_secs_f64() * 1000. / 18.;
        assert!(note(card).unwrap().first > 0);
        let start = std::time::Instant::now();
        let d = Drag {
            h: card as usize,
            edges: 3,
            moved: true,
            ..Default::default()
        };
        DRAG.set(d);
        for k in 1..=8 {
            grid::resize(card, d, POINT { x: k * 3, y: k * 2 }, false);
        }
        DRAG.set(Drag::default());
        let resize_ms = start.elapsed().as_secs_f64() * 1000. / 8.;
        place(&note(card).unwrap(), true);
        change(card, |v| {
            v.text = "Сроки и задачи на неделю • тестирование\r\n".repeat(500);
            v.ready = false;
        });
        quick::start(card, false, false);
        let e = ED.get();
        let start = std::time::Instant::now();
        assert_ne!(e.edit, 0);
        let len = GetWindowTextLengthW(e.edit as _);
        SendMessageW(e.edit as _, 0xb1, len as _, len as _);
        for _ in 0..12 {
            SendMessageW(e.edit as _, WM_CHAR, 65, 1);
            UpdateWindow(e.h as _);
        }
        let edit_ms = start.elapsed().as_secs_f64() * 1000. / 12.;
        close();
        assert!(note(card).unwrap().text.ends_with("AAAAAAAAAAAA"));
        report.push_str(&format!(
            "{}x{} scroll={:.2} resize={:.2} edit={:.2} ms\n",
            r.right, r.bottom, scroll_ms, resize_ms, edit_ms
        ));
        fs::write("performance.txt", &report).unwrap();
    }
    let long = "Строка текста 📝 и кириллица 1234567890\r\n".repeat(3000);
    change(card, |v| {
        v.text = long.clone();
        v.ready = false;
    });
    quick::start(card, false, false);
    let e = ED.get();
    assert_ne!(e.edit, 0);
    assert_eq!(e.bg, 0);
    let len = long.encode_utf16().count();
    assert_eq!(GetWindowTextLengthW(e.edit as _) as usize, len);
    SendMessageW(e.edit as _, 0xb1, len, len as _);
    SendMessageW(e.edit as _, WM_CHAR, 65, 1);
    SendMessageW(ctrl(), WM_TIMER, SAVE, 0);
    let expected = long + "A";
    let saved: Vec<Note> =
        serde_json::from_slice(&fs::read(data().join("notes.json")).unwrap()).unwrap();
    assert!(saved[0].text == expected);
    close();
    edit_note(card, false);
    assert_ne!(ED.get().edit, 0);
    close();
    assert!(note(card).unwrap().text == expected);
    fs::write(
        "performance.txt",
        report + "3000 lines: edit, save and reopen OK",
    )
    .unwrap();
}

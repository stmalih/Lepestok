use super::*;
use windows_sys::Win32::System::Registry::*;
#[derive(Default, Copy, Clone)]
pub struct Palette {
    pub system: bool,
    pub light: bool,
    pub base: u32,
    pub plate: u32,
    pub ink: u32,
    pub soft: u32,
    pub accent: u32,
    pub line: u32,
}
thread_local! {static THEME:Cell<Palette>=Cell::default();}
pub fn get() -> Palette {
    THEME.get()
}
pub fn native() -> bool {
    get().system
}
pub unsafe fn refresh() {
    let mut value = 1u32;
    let mut len = 4;
    RegGetValueW(
        HKEY_CURRENT_USER,
        w(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize").as_ptr(),
        w("AppsUseLightTheme").as_ptr(),
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut value as *mut u32).cast(),
        &mut len,
    );
    apply(value != 0);
}
pub unsafe fn apply(light: bool) {
    let mut accent = 0;
    let mut opaque = 0;
    let rgb = if windows_sys::Win32::Graphics::Dwm::DwmGetColorizationColor(
        &mut accent,
        &mut opaque,
    ) >= 0
    {
        ((accent & 255) << 16) | (accent & 0xff00) | ((accent >> 16) & 255)
    } else {
        GetSysColor(COLOR_HIGHLIGHT)
    };
    let high = GetSysColor(COLOR_WINDOW);
    let ink = GetSysColor(COLOR_WINDOWTEXT);
    let system = library::DB.with_borrow(|db| db.system);
    THEME.set(Palette {
        system,
        light,
        base: if light {
            GetSysColor(COLOR_BTNFACE)
        } else {
            0x202020
        },
        plate: if light { high } else { 0x2d2d2d },
        ink: if light { ink } else { 0xf6f6f6 },
        soft: if light { 0x545454 } else { 0xcecece },
        accent: rgb,
        line: if light { 0xd5d5d5 } else { 0x525252 },
    });
}
pub fn fg(c: u32) -> u32 {
    let p = get();
    if !p.system {
        return c;
    }
    match c {
        0xc9bfbd | 0xd3cfc6 | 0xc6bdbb | 0xd3c9c7 => p.soft,
        0xb0a1ff => {
            if p.light {
                0x2020bb
            } else {
                0x9999ff
            }
        }
        _ => p.ink,
    }
}
pub unsafe fn redraw() {
    refresh();
    launcher::restyle();
    for n in notes() {
        place(&n, false)
    }
    let e = ED.get();
    if e.h != 0 {
        glass::dark_control(e.edit as _);
        InvalidateRect(e.h as _, null(), 1);
        InvalidateRect(e.edit as _, null(), 1);
    }
}
pub unsafe fn panel(dc: HDC, r: RECT, c: u32, rad: i32, kind: u8) {
    let p = get();
    if kind == 5 {
        return;
    }
    let active = matches!(kind, 7 | 9);
    let base = match kind {
        1 | 2 => p.base,
        3 => glass::mix(p.plate, c, if p.light { 0.38 } else { 0.10 }),
        6 | 8 => p.base,
        7 | 9 => glass::mix(p.plate, p.accent, 0.24),
        _ => p.plate,
    };
    let edge = if active {
        p.accent
    } else if kind == 1 || kind == 2 {
        base
    } else {
        p.line
    };
    let b = CreateSolidBrush(base);
    let pen = CreatePen(PS_SOLID, 1, edge);
    let pb = SelectObject(dc, b);
    let pp = SelectObject(dc, pen);
    let d = px(rad.min(if kind == 3 { 10 } else { 5 }) * 2);
    RoundRect(dc, r.left, r.top, r.right, r.bottom, d, d);
    SelectObject(dc, pp);
    SelectObject(dc, pb);
    DeleteObject(b);
    DeleteObject(pen);
}
pub unsafe fn apply_title(h: HWND) {
    let p = get();
    let dark = if p.system && p.light { 0i32 } else { 1 };
    let bg = if p.system { -1 } else { 0x443c3ci32 };
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    DwmSetWindowAttribute(h, 20, (&dark as *const i32).cast(), 4);
    DwmSetWindowAttribute(h, 35, (&bg as *const i32).cast(), 4);
}

use super::*;
use windows_sys::Win32::{
    Graphics::Dwm::DwmSetWindowAttribute,
    UI::Controls::{DRAWITEMSTRUCT, ODS_FOCUS, ODS_SELECTED},
};

struct Prompt {
    native: bool,
    bg: Cell<usize>,
    test: i32,
}
fn box_at(x: i32, y: i32, width: i32, height: i32) -> RECT {
    area(px(x), px(y), px(width), px(height))
}
unsafe fn text(dc: HDC, s: &str, mut r: RECT, size: i32, bold: bool, c: u32, align: u32) {
    let f = font(size, bold);
    let old = SelectObject(dc, f);
    SetTextColor(dc, c);
    SetBkMode(dc, TRANSPARENT as _);
    DrawTextW(
        dc,
        w(s).as_ptr(),
        -1,
        &mut r,
        DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | align,
    );
    SelectObject(dc, old);
    DeleteObject(f);
}
unsafe fn paint(h: HWND, dc: HDC, p: &Prompt) {
    let r = rect(h);
    if p.native {
        fill(dc, r, 0x2b2b2b);
        fill(dc, box_at(0, 116, 424, 78), 0x202020);
        fill(dc, box_at(0, 116, 424, 1), 0x393939);
    } else {
        fill(dc, r, 0x403739);
        if p.bg.get() != 0 {
            let src = CreateCompatibleDC(dc);
            let old = SelectObject(src, p.bg.get() as _);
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
        }
        glass::surface(dc, r, 0, 10, 4);
        glass::surface(dc, box_at(22, 22, 44, 44), 0x967aff, 22, 9);
        glass::glyph(dc, box_at(22, 22, 44, 44), 0xe74d, 0xcac0ff);
    }
    let x = if p.native { 24 } else { 80 };
    text(
        dc,
        "Удалить заметку?",
        box_at(x, 22, 320, 36),
        22,
        true,
        0xfffbfa,
        DT_LEFT,
    );
    text(
        dc,
        "Её можно восстановить из корзины",
        box_at(x, 60, 338, 22),
        15,
        false,
        0xded7d6,
        DT_LEFT,
    );
    text(
        dc,
        "в лаунчере «Лепестка».",
        box_at(x, 82, 338, 22),
        15,
        false,
        0xded7d6,
        DT_LEFT,
    );
}
unsafe fn button(item: &DRAWITEMSTRUCT, native: bool) {
    let dc = item.hDC;
    let r = item.rcItem;
    let del = item.CtlID == IDYES as u32;
    let down = item.itemState & ODS_SELECTED != 0;
    let focus = item.itemState & ODS_FOCUS != 0;
    let rad = if native { 5 } else { 19 };
    // Paint the underlying panel at the same origin as the parent.
    let mut pos = POINT { x: 0, y: 0 };
    let parent = GetParent(item.hwndItem);
    MapWindowPoints(item.hwndItem, parent, &mut pos, 1);
    let save = SaveDC(dc);
    SetViewportOrgEx(dc, -pos.x, -pos.y, null_mut());
    paint(
        parent,
        dc,
        &*(GetWindowLongPtrW(parent, GWLP_USERDATA) as *const Prompt),
    );
    RestoreDC(dc, save);
    let base = if del {
        if native {
            0xaaaaFF
        } else {
            0xbcb2ff
        }
    } else if native {
        0x393939
    } else {
        0x514b4c
    };
    let edge = if focus {
        0xffe6da
    } else if del {
        base
    } else {
        0x706967
    };
    glass::surface(dc, r, edge, rad, 0);
    let t = if focus { px(2) } else { 1 };
    glass::surface(
        dc,
        area(t, t, r.right - 2 * t, r.bottom - 2 * t),
        if down { glass::mix(base, 0, 0.2) } else { base },
        rad - 1,
        0,
    );
    text(
        dc,
        if del {
            "В корзину"
        } else {
            "Отмена"
        },
        r,
        15,
        true,
        if del { 0x282032 } else { 0xffffff },
        DT_CENTER,
    );
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> isize {
    if msg == WM_INITDIALOG {
        SetWindowLongPtrW(h, GWLP_USERDATA, lp);
        let p = &*(lp as *const Prompt);
        let mut m: MONITORINFO = zeroed();
        m.cbSize = size_of::<MONITORINFO>() as _;
        GetMonitorInfoW(MonitorFromPoint(point(), MONITOR_DEFAULTTONEAREST), &mut m);
        let a = m.rcWork;
        let (width, height) = (px(424), px(194));
        let r = area(
            (a.left + a.right - width) / 2,
            (a.top + a.bottom - height) / 2,
            width,
            height,
        );
        SetWindowPos(
            h,
            HWND_TOPMOST,
            r.left,
            r.top,
            width,
            height,
            SWP_NOACTIVATE,
        );
        if !p.native {
            p.bg.set(background(r));
        }
        for (attr, v) in [
            (20, 1i32),
            (33, 2),
            (34, if p.native { 0x505050 } else { 0x796f71 }),
        ] {
            DwmSetWindowAttribute(h, attr, (&v as *const i32).cast(), 4);
        }
        SetWindowTextW(h, w("Удалить заметку?").as_ptr());
        for (id, x, title) in [(IDCANCEL, 22, "Отмена"), (IDYES, 218, "В корзину")] {
            let b = CreateWindowExW(
                0,
                w("BUTTON").as_ptr(),
                w(title).as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW as u32,
                px(x),
                px(134),
                px(184),
                px(39),
                h,
                id as HMENU,
                GetModuleHandleW(null()),
                null(),
            );
            if b.is_null() {
                EndDialog(h, IDCANCEL as _);
                return 1;
            }
        }
        SetFocus(GetDlgItem(h, IDCANCEL));
        if TEST.get() {
            SetTimer(h, 1, 100, None);
        }
        return 0;
    }
    let ptr = GetWindowLongPtrW(h, GWLP_USERDATA) as *const Prompt;
    if ptr.is_null() {
        return 0;
    }
    let p = &*ptr;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            paint(h, dc, p);
            EndPaint(h, &ps);
            1
        }
        WM_DRAWITEM => {
            button(&*(lp as *const DRAWITEMSTRUCT), p.native);
            1
        }
        WM_COMMAND => {
            let id = (wp & 65535) as i32;
            if id == IDCANCEL || id == IDYES || id == IDOK {
                let yes = id == IDYES || (id == IDOK && GetFocus() == GetDlgItem(h, IDYES));
                EndDialog(h, if yes { IDYES } else { IDCANCEL } as isize);
                1
            } else {
                0
            }
        }
        WM_CLOSE => {
            EndDialog(h, IDCANCEL as _);
            1
        }
        WM_TIMER if TEST.get() && wp == 1 => {
            KillTimer(h, 1);
            if p.test == IDCANCEL {
                let dc = GetWindowDC(h);
                let r = rect(h);
                palette::save_image(
                    dc,
                    dc,
                    r.right,
                    r.bottom,
                    if p.native {
                        "confirm-dark"
                    } else {
                        "confirm-glass"
                    },
                );
                ReleaseDC(h, dc);
            }
            let b = GetDlgItem(h, p.test);
            SendMessageW(b, BM_CLICK, 0, 0);
            1
        }
        _ => 0,
    }
}
unsafe fn show(native: bool, test: i32) -> bool {
    // DWORD-aligned DLGTEMPLATE with no menu, default class and empty title.
    let template = [WS_POPUP | WS_CLIPCHILDREN, WS_EX_TOPMOST, 0, 0, 0, 0];
    let mut prompt = Prompt {
        native,
        bg: Cell::new(0),
        test,
    };
    let active = GetActiveWindow();
    let owner = if launcher::is_home(active) {
        active
    } else {
        null_mut()
    };
    let result = DialogBoxIndirectParamW(
        GetModuleHandleW(null()),
        template.as_ptr().cast(),
        owner,
        Some(proc),
        (&mut prompt as *mut Prompt) as _,
    );
    if prompt.bg.get() != 0 {
        DeleteObject(prompt.bg.get() as _);
    }
    result == IDYES as isize
}
pub unsafe fn ask() -> bool {
    show(style::native(), IDCANCEL)
}
pub unsafe fn verify() {
    for native in [true, false] {
        assert!(!show(native, IDCANCEL));
        assert!(show(native, IDYES));
    }
}

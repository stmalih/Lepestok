use super::*;
use windows_sys::Win32::UI::Controls::{
    DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_DISABLED, ODS_GRAYED, ODS_SELECTED,
};
const BG: u32 = 0x342f2e;
struct Entry {
    text: String,
    sub: bool,
    sep: bool,
    dot: Option<usize>,
}
thread_local! {static ITEMS:RefCell<Vec<Entry>>=RefCell::default();}
unsafe fn decorate(m: HMENU, brush: HBRUSH, colors: bool) {
    let mut info: MENUINFO = zeroed();
    info.cbSize = size_of::<MENUINFO>() as _;
    info.fMask = MIM_BACKGROUND;
    info.hbrBack = brush;
    SetMenuInfo(m, &info);
    for pos in 0..GetMenuItemCount(m).max(0) as u32 {
        let mut buf = [0u16; 512];
        let mut a: MENUITEMINFOW = zeroed();
        a.cbSize = size_of::<MENUITEMINFOW>() as _;
        a.fMask = MIIM_FTYPE | MIIM_ID | MIIM_STRING | MIIM_SUBMENU;
        a.dwTypeData = buf.as_mut_ptr();
        a.cch = 511;
        if GetMenuItemInfoW(m, pos, 1, &mut a) == 0 {
            continue;
        }
        let sub = !a.hSubMenu.is_null();
        if sub {
            decorate(a.hSubMenu, brush, false)
        }
        let sep = a.fType & MFT_SEPARATOR != 0;
        let item = Entry {
            text: String::from_utf16_lossy(&buf[..(a.cch as usize).min(511)]).replace("&&", "&"),
            sub,
            sep,
            dot: if colors && (10..=14).contains(&a.wID) {
                Some(a.wID as usize - 10)
            } else {
                None
            },
        };
        a.dwItemData = ITEMS.with_borrow_mut(|v| {
            v.push(item);
            v.len()
        });
        a.fMask = MIIM_FTYPE | MIIM_DATA;
        a.fType = MFT_OWNERDRAW;
        if sep {
            a.fMask |= MIIM_STATE;
            a.fState = MFS_DISABLED;
        }
        SetMenuItemInfoW(m, pos, 1, &a);
    }
}
pub unsafe fn track(m: HMENU, p: POINT, colors: bool) -> usize {
    let start = ITEMS.with_borrow(Vec::len);
    if style::native() && style::get().light && !colors {
        let id = TrackPopupMenu(
            m,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            0,
            ctrl(),
            null(),
        );
        DestroyMenu(m);
        return id as usize;
    }
    let brush = CreateSolidBrush(if style::native() {
        style::get().plate
    } else {
        BG
    });
    decorate(m, brush, colors);
    let result = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        p.x,
        p.y,
        0,
        ctrl(),
        null(),
    ) as usize;
    DestroyMenu(m);
    DeleteObject(brush);
    ITEMS.with_borrow_mut(|v| v.truncate(start));
    result
}
pub unsafe fn measure(lp: LPARAM) -> LRESULT {
    let a = &mut *(lp as *mut MEASUREITEMSTRUCT);
    ITEMS.with_borrow(|v| {
        if let Some(e) = v.get(a.itemData.wrapping_sub(1)) {
            a.itemHeight = px(if e.sep { 9 } else { 33 }) as _;
            a.itemWidth = px((e.text.chars().count() as i32 * 8 + 46).clamp(210, 400)) as _;
            1
        } else {
            0
        }
    })
}
pub unsafe fn draw(lp: LPARAM) -> LRESULT {
    let a = &*(lp as *const DRAWITEMSTRUCT);
    ITEMS.with_borrow(|v| {
        let Some(e) = v.get(a.itemData.wrapping_sub(1)) else {
            return 0;
        };
        let dc = a.hDC;
        let r = a.rcItem;
        let (x, y, width, height) = (r.left, r.top, r.right - r.left, r.bottom - r.top);
        fill(
            dc,
            r,
            if style::native() {
                style::get().plate
            } else {
                BG
            },
        );
        if e.sep {
            fill(
                dc,
                area(x + px(14), y + height / 2, width - px(28), 1),
                0x50494a,
            );
            return 1;
        }
        let active = a.itemState & ODS_SELECTED != 0;
        if active {
            glass::surface(
                dc,
                area(x + px(4), y + 1, width - px(8), height - 2),
                0,
                10,
                7,
            )
        }
        let color = if a.itemState & (ODS_DISABLED | ODS_GRAYED) != 0 {
            0xaaa19e
        } else if e.text.starts_with("Удалить") {
            0xb0a1ff
        } else if active {
            0xffc7d7
        } else {
            0xfff8f6
        };
        if let Some(i) = e.dot {
            glass::surface(
                dc,
                area(x + px(14), y + (height - px(14)) / 2, px(14), px(14)),
                COLORS[i],
                7,
                0,
            )
        } else {
            let code = match e.text.split_whitespace().next().unwrap_or("") {
                "Открыть" => 0xe8a7,
                "Создать" => 0xe710,
                "Скрыть" | "Показать" => 0xe7b3,
                "Удалить" => 0xe74d,
                "Как" => 0xe897,
                "Все" => 0xe8a5,
                "Открепить" => 0xe77a,
                "Выйти" => 0xe8bb,
                _ => 0,
            };
            if code != 0 {
                glass::glyph(dc, area(x + px(10), y, px(22), height), code, color)
            }
        }
        label(
            dc,
            &e.text,
            area(x + px(41), y, width - px(61), height),
            15,
            false,
            DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            color,
        );
        if e.sub {
            glass::glyph(dc, area(r.right - px(32), y, px(18), height), 0xe76c, color)
        }
        1
    })
}

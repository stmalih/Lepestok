use super::*;
use windows_sys::Win32::UI::Input::*;
thread_local! {static ACTIVE:Cell<bool>=Cell::new(false);}
pub unsafe fn track() {
    let over = if ED.get().h != 0 || DRAG.get().h != 0 {
        false
    } else {
        let h = WindowFromPoint(point()) as usize;
        NOTES.with_borrow(|a| {
            a.iter()
                .any(|n| n.h == h && !n.hidden && (n.path.is_none() || n.external) && n.limit > 0)
        })
    };
    if ACTIVE.get() == over {
        return;
    }
    let dev = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: if over { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: if over { ctrl() } else { null_mut() },
    };
    if RegisterRawInputDevices(&dev, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 {
        ACTIVE.set(over)
    }
}
pub unsafe fn raw(lp: LPARAM) {
    let mut input: RAWINPUT = zeroed();
    let mut size = size_of::<RAWINPUT>() as u32;
    if GetRawInputData(
        lp as _,
        RID_INPUT,
        &mut input as *mut _ as _,
        &mut size,
        size_of::<RAWINPUTHEADER>() as _,
    ) == u32::MAX
        || input.header.dwType != RIM_TYPEMOUSE
    {
        return;
    }
    let b = input.data.mouse.Anonymous.Anonymous;
    if b.usButtonFlags & 0x400 != 0 {
        wheel(WindowFromPoint(point()), b.usButtonData as i16 as i32)
    }
}
pub unsafe fn legacy(h: HWND, wp: WPARAM) {
    if !ACTIVE.get() && WindowFromPoint(point()) == h {
        wheel(h, (wp >> 16) as i16 as i32)
    }
}
pub unsafe fn wheel(h: HWND, delta: i32) {
    if ED.get().h != 0 || DRAG.get().h != 0 || GetAsyncKeyState(VK_CONTROL as _) < 0 {
        return;
    }
    let mut dirty = false;
    change(h, |n| {
        if n.hidden || (n.path.is_some() && !n.external) || n.limit == 0 {
            return;
        }
        n.wheel += delta;
        let step = n.wheel / 120;
        n.wheel %= 120;
        let next = (n.first - step * library::lines()).clamp(0, n.limit);
        dirty = n.first != next;
        n.first = next;
    });
    if dirty {
        InvalidateRect(h, null(), 0);
    }
}
pub unsafe fn paint(h: HWND, dc: HDC, n: &Note, r: RECT) {
    // A hidden multiline edit provides native Windows word wrapping and Unicode line boundaries.
    let layout = GetDlgItem(h, 77);
    if layout.is_null() {
        return;
    }
    let f = font(18, false);
    let old = SelectObject(dc, f);
    let mut tm: TEXTMETRICW = zeroed();
    GetTextMetricsW(dc, &mut tm);
    let row = tm.tmHeight.max(1);
    let top = px(42);
    let visible = ((r.bottom - top - px(25)) / row).max(1);
    let width = (r.right - px(35)).max(1);
    let drag = DRAG.get();
    let preview = drag.h == h as usize && drag.edges != 0 && drag.moved;
    if !n.ready || rect(layout).right != width && !(preview && n.text.len() > 8192) {
        SetWindowPos(
            layout,
            null_mut(),
            0,
            0,
            width,
            r.bottom,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
        SendMessageW(layout, 0xd3, 3, 0);
        if !n.ready {
            SetWindowTextW(
                layout,
                w(if n.text.is_empty() {
                    "Нажмите, чтобы написать"
                } else {
                    &n.text
                })
                .as_ptr(),
            );
        }
    }
    let count = SendMessageW(layout, 0xba, 0, 0).max(1) as i32;
    let limit = (count - visible).max(0);
    let first = n.first.min(limit);
    change(h, |a| {
        a.first = first;
        a.limit = limit;
        a.ready = true;
    });
    SetBkMode(dc, TRANSPARENT as _);
    SetTextColor(
        dc,
        if style::native() {
            style::get().ink
        } else if n.text.is_empty() {
            0xc6bdbb
        } else {
            0xfff9f8
        },
    );
    for i in 0..visible.min(count - first) {
        let mut buf = [0u16; 1024];
        buf[0] = 1024;
        let len = SendMessageW(layout, 0xc4, (i + first) as _, buf.as_mut_ptr() as _);
        let mut line = area(px(17), top + row * i, r.right - px(34), row);
        if len > 0 {
            DrawTextW(
                dc,
                buf.as_ptr(),
                len as i32,
                &mut line,
                DT_SINGLELINE | DT_NOPREFIX | DT_EXPANDTABS,
            );
        }
    }
    if limit > 0 {
        let height = visible * row;
        let thumb = (height * visible / count).max(px(12));
        let x = r.right - px(8);
        let y = top + ((height - thumb) as i64 * first as i64 / limit as i64) as i32;
        fill(dc, area(x, top, px(3), height), 0x514b4c);
        fill(dc, area(x, y, px(3), thumb), 0xbfb5b4);
    }
    SelectObject(dc, old);
    DeleteObject(f);
}
pub unsafe fn setup(h: HWND) {
    let layout = CreateWindowExW(
        WS_EX_NOPARENTNOTIFY,
        w("EDIT").as_ptr(),
        null(),
        WS_CHILD | ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32,
        0,
        0,
        px(177),
        px(120),
        h,
        77 as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    SendMessageW(layout, 0xc5, 1000000, 0);
    let f = font(18, false);
    SendMessageW(layout, WM_SETFONT, f as _, 0);
    SetWindowLongPtrW(layout, GWLP_USERDATA, f as _);
}
pub unsafe fn cleanup(h: HWND) {
    let layout = GetDlgItem(h, 77);
    if !layout.is_null() {
        let f = GetWindowLongPtrW(layout, GWLP_USERDATA);
        SendMessageW(layout, WM_SETFONT, 0, 0);
        DeleteObject(f as _);
    }
}

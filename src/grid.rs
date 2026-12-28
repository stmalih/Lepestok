use super::*;
pub fn size(n: &Note) -> (i32, i32) {
    let p = POINT { x: n.x, y: n.y };
    let side = unsafe { paper_side(p) };
    let r = unsafe { monitor(p) };
    let axis = |cells: i32, ratio: i32, min: i32, max: i32| {
        let v = if ratio > 0 {
            (side * ratio.min(4000) + 500) / 1000
        } else {
            side * cells.clamp(1, 4)
        };
        v.max(px(min)).min(max.max(1))
    };
    (
        axis(n.cols, n.width_permille, 176, r.right - r.left),
        axis(n.rows, n.height_permille, 128, r.bottom - r.top),
    )
}
pub unsafe fn snap(n: &mut Note) {
    if n.path.is_some()
        || !library::DB.with_borrow(|db| db.snap)
        || GetKeyState(VK_SHIFT as i32) < 0
    {
        return;
    }
    let pos = POINT { x: n.x, y: n.y };
    let r = monitor(pos);
    let mut base = POINT {
        x: r.left,
        y: r.top,
    };
    ScreenToClient(desk(), &mut base);
    let step = paper_side(pos).max(1);
    n.x = base.x + ((n.x - base.x + step / 2) / step) * step;
    n.y = base.y + ((n.y - base.y + step / 2) / step) * step;
}
pub fn mouse(lp: LPARAM) -> POINT {
    POINT {
        x: lp as i16 as i32,
        y: (lp >> 16) as i16 as i32,
    }
}
pub fn pack(p: POINT) -> LPARAM {
    (p.x as u16 as isize) | ((p.y as u16 as isize) << 16)
}
pub unsafe fn resize(h: HWND, d: Drag, offset: POINT, commit: bool) {
    let Some(mut n) = note(h) else { return };
    if n.path.is_some() {
        return;
    }
    let unit = paper_side(POINT { x: n.x, y: n.y }).max(1);
    let snap = library::DB.with_borrow(|db| db.snap) && GetKeyState(VK_SHIFT as i32) >= 0;
    let calc = |v: i32| {
        let v = if snap {
            ((v + unit / 2) / unit).clamp(1, 4) * unit
        } else {
            v
        };
        ((v * 1000 + unit / 2) / unit).clamp(1, 4000)
    };
    let (w, h0) = size(&n);
    if d.edges & 1 != 0 {
        n.width_permille = calc(w + offset.x);
        n.cols = ((n.width_permille + 500) / 1000).max(1);
    }
    if d.edges & 2 != 0 {
        n.height_permille = calc(h0 + offset.y);
        n.rows = ((n.height_permille + 500) / 1000).max(1);
    }
    n.ready = false;
    if commit {
        fit(&mut n);
        change(h, |old| *old = n.clone());
        place(&n, true);
        save();
    } else {
        let r = rect(h);
        if (r.right, r.bottom) != dimensions(&n) {
            place(&n, true)
        }
    }
}
pub unsafe fn paint(dc: HDC, r: RECT) {
    for row in 0..3 {
        for col in 0..3 - row {
            glass::surface(
                dc,
                area(
                    r.right - px(15 + col * 4),
                    r.bottom - px(15 + row * 4),
                    px(2).max(2),
                    px(2).max(2),
                ),
                style::fg(0xc9bfbd),
                1,
                0,
            );
        }
    }
}
pub unsafe fn edges(h: HWND, p: POINT) -> u8 {
    let r = rect(h);
    let x = r.right - p.x;
    let y = r.bottom - p.y;
    if x <= px(34) && y <= px(34) {
        3
    } else if x <= px(8) && p.y >= px(36) {
        1
    } else if y <= px(8) {
        2
    } else {
        0
    }
}
pub unsafe fn cursor(edges: u8) -> bool {
    if edges == 0 {
        return false;
    }
    SetCursor(LoadCursorW(
        null_mut(),
        match edges {
            1 => IDC_SIZEWE,
            2 => IDC_SIZENS,
            _ => IDC_SIZENWSE,
        },
    ));
    true
}
pub unsafe fn verify(h: HWND) {
    let old = note(h).unwrap();
    let side = dimensions(&old).0;
    let r = monitor(POINT { x: old.x, y: old.y });
    let mut origin = POINT {
        x: r.left + 10,
        y: r.top + 10,
    };
    ScreenToClient(desk(), &mut origin);
    change(h, |n| {
        n.x = origin.x;
        n.y = origin.y;
    });
    place(&note(h).unwrap(), true);
    let drag = |delta_x: i32, delta_y: i32| {
        let r = rect(h);
        let p = POINT {
            x: r.right - px(16),
            y: r.bottom - px(16),
        };
        SendMessageW(h, WM_LBUTTONDOWN, 1, pack(p));
        assert_eq!(DRAG.get().edges, 3);
        let end = pack(POINT {
            x: p.x + delta_x,
            y: p.y + delta_y,
        });
        SendMessageW(h, WM_MOUSEMOVE, 1, end);
        let preview = rect(h);
        SendMessageW(h, WM_LBUTTONUP, 0, end);
        assert_eq!(
            (preview.right, preview.bottom),
            (rect(h).right, rect(h).bottom)
        );
        assert_eq!(ED.get().h, 0);
    };
    drag(37, 23);
    assert_eq!((rect(h).right, rect(h).bottom), (side + 37, side + 23));
    drag(-64, -49);
    assert_eq!((rect(h).right, rect(h).bottom), (side - 27, side - 26));
    let after: Vec<Note> =
        serde_json::from_slice(&fs::read(data().join("notes.json")).unwrap()).unwrap();
    assert_eq!(dimensions(&after[0]), (side - 27, side - 26));
    library::DB.with_borrow_mut(|db| db.snap = true);
    drag(side, 0);
    assert_eq!(dimensions(&note(h).unwrap()), (side * 2, side));
    library::DB.with_borrow_mut(|db| db.snap = false);
    change(h, |n| *n = old.clone());
    place(&old, true);
    save();
    fs::write(
        "resize-check.txt",
        format!("desktop mouse messages: {side} +37/+23, -64/-49, persisted, snap 2x1 OK"),
    )
    .unwrap();
}
pub unsafe fn preset(h: HWND, id: usize) {
    let Some(mut n) = note(h) else { return };
    if n.path.is_some() {
        return;
    }
    let unit = paper_side(POINT { x: n.x, y: n.y }).max(1);
    let (w, b) = size(&n);
    let delta = if id == 16 { -1 } else { 1 };
    let snap = library::DB.with_borrow(|db| db.snap);
    let next = |v: i32| {
        if id == 18 {
            1000
        } else if snap {
            (((v + unit / 2) / unit) + delta).clamp(1, 4) * 1000
        } else {
            ((v * 1000 + unit / 2) / unit + delta * 200).clamp(1, 4000)
        }
    };
    n.width_permille = next(w);
    n.height_permille = next(b);
    n.cols = ((n.width_permille + 500) / 1000).max(1);
    n.rows = ((n.height_permille + 500) / 1000).max(1);
    n.ready = false;
    fit(&mut n);
    change(h, |old| *old = n.clone());
    place(&n, true);
    save();
}

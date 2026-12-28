use super::*;
// Render a fixed, soft-edged mask. Never feed private glyphs to the preview renderer.
fn raster(
    dc: HDC,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    _bg: u32,
    shade: impl Fn(f32, f32) -> f32,
) {
    unsafe { glass::mask(dc, area(x, y, width, height), shade) }
}
pub fn eye(dc: HDC, width: i32, bg: u32, hidden: bool) {
    raster(dc, width - px(63), px(6), px(24), px(22), bg, |x, y| {
        let x = x - 12.;
        let y = y - 11.;
        let edge = (y.abs() - 6. * (1. - (x / 10.).powi(2))).abs();
        let mut v = (1.35 - edge).min(10.8 - x.abs()).max(3.55 - x.hypot(y));
        if hidden {
            let slash = (y - 0.85 * x).abs() / 1.31;
            if slash < 2.6 && x.abs() < 10.5 {
                v = (1.55 - slash).min(9.8 - x.abs());
            }
        }
        v
    });
}
pub fn mask(dc: HDC, bg: u32, side: i32) {
    let factor = px(191) as f32 / (side - px(13)).max(1) as f32;
    raster(
        dc,
        px(6),
        px(33),
        (side - px(13)).max(1),
        px(104),
        bg,
        |x, y| {
            let x = x * factor;
            let row = ((y / 24.) as usize).min(3);
            let dy = y - 14. - 24. * row as f32;
            let dx = (12. - x).max(x - [152., 171., 127., 90.][row]).max(0.);
            let r = (dx * dx + dy * dy) / 63.;
            0.41 / (1. + r + r * r * 0.6)
        },
    )
}
pub fn hit(n: &Note, p: POINT) -> bool {
    (n.path.is_none() || n.external)
        && (dimensions(n).0 - px(68)..=dimensions(n).0 - px(36)).contains(&(p.x - n.x))
        && (px(4)..px(31)).contains(&(p.y - n.y))
}
pub unsafe fn toggle(h: HWND) {
    change(h, |n| {
        n.hidden = !n.hidden;
        n.ready = false;
        n.wheel = 0;
    });
    let layout = GetDlgItem(h, 77);
    if !layout.is_null() {
        SetWindowTextW(layout, w("").as_ptr());
    }
    InvalidateRect(h, null(), 0);
    UpdateWindow(h);
    save();
}
pub fn caption(n: &Note) -> String {
    if n.hidden {
        return "Скрытая заметка".into();
    }
    n.text
        .lines()
        .next()
        .unwrap_or("Пустая заметка")
        .chars()
        .take(38)
        .collect::<String>()
        .replace('&', "&&")
}
pub unsafe fn verify(h: HWND) {
    let n = note(h).unwrap();
    assert!(hit(
        &n,
        POINT {
            x: n.x + dimensions(&n).0 - px(51),
            y: n.y + px(17)
        }
    ));
    assert!(!hit(
        &n,
        POINT {
            x: n.x + dimensions(&n).0 - px(20),
            y: n.y + px(17)
        }
    ));
    let mut old = serde_json::to_value(&n).unwrap();
    old.as_object_mut().unwrap().remove("hidden");
    assert!(!serde_json::from_value::<Note>(old).unwrap().hidden);
    toggle(h);
    let hidden = note(h).unwrap();
    assert!(hidden.hidden);
    assert_eq!(caption(&hidden), "Скрытая заметка");
    assert_eq!(GetWindowTextLengthW(GetDlgItem(h, 77)), 0);
    let saved: Vec<Note> =
        serde_json::from_slice(&fs::read(data().join("notes.json")).unwrap()).unwrap();
    assert!(saved[0].hidden);
    assert_eq!(saved[0].text, n.text);
    open(h);
    assert_eq!(ED.get().h, 0);
    apply_action(h, 100, &notes());
    assert_eq!(ED.get().h, 0);
    toggle(h);
    assert!(!note(h).unwrap().hidden);
    assert_eq!(note(h).unwrap().text, n.text);
}

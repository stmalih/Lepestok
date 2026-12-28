use super::*;
use library::{Event, DB};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
pub const SHOW: u32 = WM_APP + 66;
pub const TRAY: u32 = WM_APP + 67;
const PAGES: [&str; 7] = [
    "Все заметки",
    "Рабочий стол",
    "Прикреплённые",
    "Корзина",
    "История",
    "Настройки",
    "Вид и клавиши",
];
const DARK: u32 = 0x383128;
const GREEN: u32 = 0x536316;
const GRAY: u32 = 0xc9bfbd;
const LILAC: u32 = 0xffb7c8;
const FOG: u32 = 0xf6e9e3;
const WHITE: u32 = 0xffffff;
thread_local! {
 static WINDOW:Cell<usize>=Cell::new(0);
 static PAGE:Cell<usize>=Cell::new(0);
 static OFFSET:Cell<usize>=Cell::new(0);
 static TASKBAR:Cell<u32>=Cell::new(0);
 static ROWS:RefCell<Vec<Event>>=RefCell::default();
}
pub fn is_home(h: HWND) -> bool {
    h == win()
}
fn win() -> HWND {
    WINDOW.get() as _
}
unsafe fn icon() -> HICON {
    let i = LoadIconW(GetModuleHandleW(null()), 1usize as _);
    if i.is_null() {
        LoadIconW(null_mut(), IDI_APPLICATION)
    } else {
        i
    }
}
pub unsafe fn tray(add: bool) {
    let mut d: NOTIFYICONDATAW = zeroed();
    d.cbSize = size_of::<NOTIFYICONDATAW>() as _;
    d.hWnd = ctrl();
    d.uID = 1;
    d.uCallbackMessage = TRAY;
    d.uFlags = NIF_ICON | NIF_TIP | NIF_MESSAGE;
    d.hIcon = icon();
    let tip = w("Лепесток • Открыть лаунчер");
    d.szTip[..tip.len()].copy_from_slice(&tip);
    let result = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &d);
    if TEST.get() {
        assert_ne!(result, 0);
    }
}
pub unsafe fn init() {
    TASKBAR.set(RegisterWindowMessageW(w("TaskbarCreated").as_ptr()));
    register("Lepestok.Home", Some(proc));
    tray(true);
}
pub fn restarted(m: u32) -> bool {
    m != 0 && TASKBAR.get() == m
}
pub unsafe fn shutdown() {
    tray(false);
    if !win().is_null() {
        DestroyWindow(win());
    }
}
pub unsafe fn notify(msg: u32) {
    match msg {
        WM_LBUTTONUP | WM_LBUTTONDBLCLK => show(),
        WM_RBUTTONUP | WM_CONTEXTMENU => {
            let menu = CreatePopupMenu();
            let p = point();
            for (i, s) in [
                "Открыть лаунчер",
                "Создать заметку",
                "Как пользоваться",
                "Выйти из Лепестка",
            ]
            .iter()
            .enumerate()
            {
                AppendMenuW(menu, MF_STRING, i + 1, w(s).as_ptr());
            }
            SetForegroundWindow(ctrl());
            let id = popup::track(menu, p, false);
            PostMessageW(ctrl(), WM_NULL, 0, 0);
            match id {
                1 => show(),
                2 => new_note(),
                3 => apply_action(null_mut(), 6, &[]),
                4 => {
                    PostMessageW(ctrl(), WM_CLOSE, 0, 0);
                }
                _ => {}
            }
        }
        _ => {}
    }
}
pub unsafe fn show() {
    if ED.get().h != 0 {
        close();
        if ED.get().h != 0 {
            return;
        }
    }
    if win().is_null() {
        let r = monitor(local());
        let style = WS_CLIPCHILDREN | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_POPUP;
        let mut rc = area(0, 0, px(818), px(548));
        AdjustWindowRect(&mut rc, style, 0);
        let width = rc.right - rc.left;
        let height = rc.bottom - rc.top;
        let h = CreateWindowExW(
            WS_EX_LAYERED,
            w("Lepestok.Home").as_ptr(),
            w("Лепесток — лаунчер").as_ptr(),
            style,
            r.left + ((r.right - r.left - width) / 2).max(0),
            r.top + ((r.bottom - r.top - height) / 2).max(0),
            width,
            height,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if h.is_null() {
            alert("Не удалось открыть лаунчер.");
            return;
        }
        WINDOW.set(h as _);
        create_search(h);
        style::apply_title(h);
        glass::alpha_launcher(h);
        SendMessageW(h, WM_SETICON, 1, icon() as _);
        SendMessageW(h, WM_SETICON, 0, icon() as _);
    }
    ShowWindow(win(), SW_RESTORE);
    SetForegroundWindow(win());
    redraw();
    UpdateWindow(win());
}
pub unsafe fn restyle() {
    let h = win();
    if !h.is_null() {
        style::apply_title(h);
        glass::alpha_launcher(h);
        glass::dark_control(field());
        InvalidateRect(field(), null(), 1);
        redraw()
    }
}
const SEARCH_ID: usize = 47;
unsafe fn field() -> HWND {
    GetDlgItem(win(), SEARCH_ID as i32)
}
unsafe fn create_search(h: HWND) {
    let edit = CreateWindowExW(
        0,
        w("EDIT").as_ptr(),
        null(),
        WS_CHILD | ES_AUTOHSCROLL as u32,
        px(264),
        px(56),
        px(300),
        px(21),
        h,
        SEARCH_ID as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    if edit.is_null() {
        return;
    }
    let f = font(15, false);
    SetWindowLongPtrW(edit, GWLP_USERDATA, f as _);
    SendMessageW(edit, WM_SETFONT, f as _, 0);
    SendMessageW(edit, 0xc5, 256, 0);
    glass::dark_control(edit);
}
unsafe fn query() -> String {
    let mut buf = [0u16; 257];
    let len = GetWindowTextW(field(), buf.as_mut_ptr(), 257);
    String::from_utf16_lossy(&buf[..len as usize])
}
fn fold(s: &str) -> String {
    s.to_lowercase().replace('ё', "е")
}
fn matches_query(n: &Note, terms: &[&str]) -> bool {
    if terms.is_empty() {
        return true;
    }
    if n.hidden {
        return false;
    }
    let name = n
        .path
        .as_deref()
        .unwrap_or("")
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("");
    let name = fold(name);
    let body = fold(&n.text);
    terms.iter().all(|t| body.contains(t) || name.contains(t))
}
unsafe fn sync_search() {
    let e = field();
    if e.is_null() {
        return;
    }
    let visible = PAGE.get() < 5 && (GetFocus() == e || GetWindowTextLengthW(e) > 0);
    if !visible && GetFocus() == e {
        SetFocus(win());
    }
    if visible != (IsWindowVisible(e) != 0) {
        ShowWindow(e, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
    }
    InvalidateRect(win(), null(), 0);
}
unsafe fn focus_search() {
    end_preview();
    if PAGE.get() >= 5 {
        go(0);
    }
    let e = field();
    ShowWindow(e, SW_SHOWNOACTIVATE);
    SetFocus(e);
    SendMessageW(e, 0xb1, 0, -1);
}
pub unsafe fn search_key(key: usize) -> bool {
    if win().is_null() || GetForegroundWindow() != win() {
        return false;
    }
    if GetKeyState(VK_CONTROL as i32) < 0 && GetKeyState(VK_MENU as i32) >= 0 {
        if key == 70 {
            focus_search();
            return true;
        }
        if key == 65 && GetFocus() == field() {
            SendMessageW(field(), 0xb1, 0, -1);
            return true;
        }
    }
    if key == 13 && GetFocus() == field() {
        if ROWS.with_borrow(|r| !r.is_empty()) {
            click(300, 100);
        }
        return true;
    }
    false
}
unsafe fn search_bar(dc: HDC) {
    let e = field();
    let active = GetFocus() == e;
    let bg = if style::native() {
        style::get().plate
    } else {
        0x332e2d
    };
    glass::surface(
        dc,
        area(px(228), px(50), px(380), px(32)),
        if active { LILAC } else { style::fg(0x696362) },
        16,
        0,
    );
    glass::surface(dc, area(px(229), px(51), px(378), px(30)), bg, 15, 0);
    glass::glyph(dc, area(px(232), px(50), px(31), px(32)), 0xe721, GRAY);
    if GetWindowTextLengthW(e) > 0 {
        glass::glyph(dc, area(px(572), px(50), px(32), px(32)), 0xe711, GRAY);
    } else if !active {
        text(
            dc,
            "Поиск по тексту и имени файла",
            264,
            56,
            267,
            14,
            false,
            GRAY,
        );
        text(dc, "Ctrl+F", 548, 56, 54, 14, false, GRAY);
    }
}

fn entries(page: usize) -> Vec<Event> {
    if page >= 5 {
        return vec![];
    }
    if page == 3 || page == 4 {
        return library::archived(page == 3);
    }
    let mut rows = Vec::new();
    for n in notes().into_iter().rev() {
        if page == 1 && n.path.is_some() || page == 2 && n.path.is_none() {
            continue;
        }
        let kind = if n.path.is_some() {
            "Прикреплена"
        } else {
            "На рабочем столе"
        };
        rows.push(Event {
            kind: kind.into(),
            when: String::new(),
            note: n,
        })
    }
    rows.sort_by_key(|e| std::cmp::Reverse(e.note.id));
    rows
}
pub unsafe fn redraw() {
    if win().is_null() || IsWindowVisible(win()) == 0 {
        return;
    }
    end_preview();
    sync_search();
    let mut rows = entries(PAGE.get());
    let q = fold(&query());
    let terms = q.split_whitespace().collect::<Vec<_>>();
    if !terms.is_empty() {
        rows.retain(|e| matches_query(&e.note, &terms));
    }
    OFFSET.set(OFFSET.get().min(rows.len().saturating_sub(5)));
    ROWS.replace(rows);
    InvalidateRect(win(), null(), 0);
}
unsafe fn go(page: usize) {
    PAGE.set(page);
    OFFSET.set(0);
    redraw()
}
unsafe fn scroll(by: i32) {
    let len = ROWS.with_borrow(Vec::len);
    OFFSET.set(
        (OFFSET.get() as i32 + by)
            .max(0)
            .min(len.saturating_sub(5) as i32) as usize,
    );
    InvalidateRect(win(), null(), 0);
}
unsafe fn block(dc: HDC, x: i32, y: i32, a: i32, b: i32, c: u32) {
    let r = area(px(x), px(y), px(a), px(b));
    let (rad, kind) = match (a, b) {
        (818, 548) => (0, 1),
        (202, 548) => (0, 2),
        (564, _) => (17, 4),
        (25, 25) => (6, 0),
        (_, 40) => (14, 0),
        (_, 32 | 36) => (12, 0),
        _ => (0, 0),
    };
    if rad == 0 && kind == 0 {
        fill(dc, r, c)
    } else {
        glass::surface(dc, r, c, rad, kind)
    }
}
unsafe fn text(dc: HDC, s: &str, x: i32, y: i32, width: i32, size: i32, bold: bool, c: u32) {
    label(
        dc,
        s,
        area(px(x), px(y), px(width), px(28)),
        size,
        bold,
        DT_SINGLELINE | DT_END_ELLIPSIS,
        if c == DARK { 0xfff9f8 } else { c },
    )
}
unsafe fn button(dc: HDC, s: &str, x: i32, y: i32, width: i32, bg: u32, fg: u32) {
    let chosen = bg == DARK || bg == GREEN || bg == COLORS[0] && width > 110;
    let kind = if chosen {
        9
    } else if bg == WHITE {
        8
    } else {
        6
    };
    let fg = if fg == GRAY {
        0x968e8d
    } else if bg == GREEN {
        0xe0ffbd
    } else {
        0xfff9f8
    };
    glass::surface(
        dc,
        area(px(x), px(y), px(width), px(32)),
        if chosen { 0xe0c9cc } else { bg },
        16,
        kind,
    );
    label(
        dc,
        s,
        area(
            px(x + if width == 94 { 6 } else { 0 }),
            px(y),
            px(width),
            px(32),
        ),
        14,
        true,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        fg,
    )
}
unsafe fn paint(dc: HDC) {
    let page = PAGE.get();
    block(dc, 0, 0, 818, 548, FOG);
    glass::shine(win(), dc);
    glass::surface(dc, area(px(8), px(8), px(194), px(532)), 0, 22, 2);
    glass::glyph(dc, area(px(21), px(21), px(26), px(31)), 0xe70b, LILAC);
    text(dc, "Лепесток", 55, 20, 139, 23, true, WHITE);
    for (i, name) in PAGES.iter().enumerate() {
        let y = 83 + i as i32 * 48;
        if i == page {
            glass::surface(dc, area(px(16), px(y), px(178), px(40)), 0, 13, 7);
        }
        let color = if i == page { LILAC } else { GRAY };
        glass::glyph(
            dc,
            area(px(24), px(y), px(24), px(40)),
            [0xe8a5, 0xe7f4, 0xe723, 0xe74d, 0xe81c, 0xe713, 0xe790][i],
            color,
        );
        text(dc, name, 54, y + 9, 140, 15, true, color);
    }
    button(dc, "Выгрузить в TXT", 14, 421, 174, COLORS[0], DARK);
    text(dc, "Как пользоваться", 24, 461, 166, 15, true, LILAC);
    button(
        dc,
        concat!("Обновить  ·  ", env!("CARGO_PKG_VERSION")),
        14,
        493,
        174,
        FOG,
        DARK,
    );
    text(dc, PAGES[page], 228, 19, 335, 23, true, DARK);
    button(dc, "+   Новая заметка", 622, 21, 170, DARK, WHITE);
    if page == 6 {
        let (sys, snap) = DB.with_borrow(|d| (d.system, d.snap));
        text(
            dc,
            "Настройки сохраняются автоматически",
            229,
            53,
            548,
            14,
            false,
            GRAY,
        );
        block(dc, 228, 90, 564, 380, WHITE);
        text(dc, "Тема приложения", 248, 107, 300, 18, true, DARK);
        for (i, s) in ["Стекло", "Как в Windows"].iter().enumerate() {
            button(
                dc,
                s,
                248 + 176 * i as i32,
                144,
                164,
                if sys == (i == 1) { DARK } else { FOG },
                WHITE,
            )
        }
        text(
            dc,
            "«Как в Windows» повторяет тему и цвет акцента системы.",
            248,
            186,
            532,
            14,
            false,
            GRAY,
        );
        text(
            dc,
            "Привязка стикеров к сетке",
            248,
            233,
            381,
            16,
            true,
            DARK,
        );
        button(
            dc,
            if snap { "Вкл." } else { "Выкл." },
            680,
            227,
            88,
            if snap { GREEN } else { FOG },
            WHITE,
        );
        text(
            dc,
            "Для изменения размера потяните за правый нижний угол.",
            248,
            269,
            532,
            14,
            false,
            GRAY,
        );
        for i in 0..2 {
            let y = 311 + i * 48;
            text(
                dc,
                ["Быстрая запись", "Запись голосом"][i as usize],
                248,
                y + 5,
                284,
                16,
                true,
                DARK,
            );
            button(dc, &quick::caption(i as usize), 540, y, 228, FOG, WHITE);
        }
        text(
            dc,
            "Диктовка Windows   ·   Win + H в поле ввода",
            248,
            419,
            523,
            14,
            false,
            GRAY,
        );
        return;
    }
    if page == 5 {
        let (color, private, open_start) =
            DB.with_borrow(|db| (db.color % 5, db.private, db.open_start));
        text(
            dc,
            "Изменения сохраняются автоматически",
            229,
            53,
            550,
            14,
            false,
            GRAY,
        );
        block(dc, 228, 92, 564, 380, WHITE);
        text(dc, "Цвет новых стикеров", 248, 112, 490, 18, true, DARK);
        for i in 0..5 {
            let x = 248 + i * 103;
            let active = i as usize == color;
            if active {
                glass::surface(dc, area(px(x - 1), px(152), px(96), px(34)), 0, 17, 7);
            }
            button(
                dc,
                ["Лимон", "Мята", "Небо", "Персик", "Сирень"][i as usize],
                x,
                153,
                94,
                FOG,
                DARK,
            );
            glass::surface(
                dc,
                area(px(x + 10), px(165), px(8), px(8)),
                COLORS[i as usize],
                4,
                0,
            );
        }
        text(
            dc,
            "Прокрутка за один шаг колеса",
            248,
            212,
            470,
            17,
            true,
            DARK,
        );
        for (i, n) in [1, 3, 5].iter().enumerate() {
            let on = *n == library::lines();
            button(
                dc,
                ["1 строка", "3 строки", "5 строк"][i],
                248 + i as i32 * 113,
                249,
                102,
                if on { DARK } else { FOG },
                if on { WHITE } else { DARK },
            )
        }
        for (i, (s, on)) in [
            ("Скрывать текст новых стикеров", private),
            ("Открывать лаунчер при входе в Windows", open_start),
        ]
        .iter()
        .enumerate()
        {
            let y = 312 + 55 * i as i32;
            text(dc, s, 248, y + 5, 412, 16, true, DARK);
            button(
                dc,
                if *on { "Вкл." } else { "Выкл." },
                680,
                y,
                88,
                if *on { GREEN } else { FOG },
                if *on { WHITE } else { DARK },
            );
        }
        text(
            dc,
            "Для входа в Windows включите автозапуск в установщике.",
            248,
            425,
            520,
            14,
            false,
            GRAY,
        );
        return;
    }
    let rows = ROWS.with_borrow(Vec::len);
    let start = OFFSET.get();
    search_bar(dc);
    if rows == 0 {
        text(
            dc,
            if !query().trim().is_empty() {
                "Ничего не найдено"
            } else {
                [
                    "Пока нет заметок",
                    "На столе нет стикеров",
                    "Нет привязанных заметок",
                    "Корзина пуста",
                    "История пуста",
                    "",
                ][page]
            },
            249,
            224,
            514,
            21,
            true,
            DARK,
        );
    }
    ROWS.with_borrow(|items| {
        for (i, e) in items.iter().skip(start).take(5).enumerate() {
            let n = &e.note;
            let y = 88 + i as i32 * 78;
            block(dc, 228, y, 564, 70, WHITE);
            glass::surface(
                dc,
                area(px(236), px(y + 29), px(9), px(9)),
                COLORS[n.color % 5],
                5,
                0,
            );
            let title = privacy::caption(n).replace("&&", "&");
            text(dc, &title, 249, y + 9, 308, 17, true, DARK);
            let desc = if page >= 3 {
                format!("{}  ·  {}", e.when, e.kind)
            } else if n.hidden {
                "Текст скрыт".into()
            } else {
                n.path.clone().unwrap_or_else(|| e.kind.clone())
            };
            text(dc, &desc, 249, y + 37, 310, 13, false, GRAY);
            if page < 3 {
                button(
                    dc,
                    if n.hidden {
                        "Скрыто"
                    } else {
                        "Открыть"
                    },
                    568,
                    y + 18,
                    95,
                    FOG,
                    DARK,
                );
                button(
                    dc,
                    if page == 2 {
                        "Открепить"
                    } else {
                        "В корзину"
                    },
                    671,
                    y + 18,
                    106,
                    FOG,
                    DARK,
                );
            } else {
                button(
                    dc,
                    if page == 3 {
                        "Восстановить"
                    } else {
                        "Вернуть копию"
                    },
                    600,
                    y + 18,
                    176,
                    0xd7f0e2,
                    GREEN,
                );
            }
        }
    });
    text(
        dc,
        &format!(
            "{}–{}  из  {}",
            if rows == 0 { 0 } else { start + 1 },
            (start + 5).min(rows),
            rows
        ),
        229,
        498,
        252,
        15,
        false,
        GRAY,
    );
    button(
        dc,
        "← Назад",
        575,
        489,
        103,
        WHITE,
        if start == 0 { GRAY } else { DARK },
    );
    button(
        dc,
        "Далее →",
        686,
        489,
        106,
        WHITE,
        if start + 5 >= rows { GRAY } else { DARK },
    );
}

unsafe fn click(x: i32, y: i32) {
    if PAGE.get() < 5 && (228..608).contains(&x) && (50..82).contains(&y) {
        if x >= 570 {
            SetWindowTextW(field(), w("").as_ptr());
        }
        focus_search();
        return;
    }
    if GetFocus() == field() {
        SetFocus(win());
    }
    if x < 202 {
        if (83..419).contains(&y) {
            go(((y - 83) / 48) as usize)
        }
        if (14..188).contains(&x) && (421..453).contains(&y) {
            export::run(win());
            return;
        }
        if (14..188).contains(&x) && (493..525).contains(&y) {
            if let Ok(exe) = std::env::current_exe() {
                if std::process::Command::new(exe.with_file_name("Lepestok.Uninstall.exe"))
                    .arg("--updates")
                    .spawn()
                    .is_err()
                {
                    alert("Установите Лепесток полностью, чтобы проверять обновления.");
                }
            }
            return;
        }
        if (454..490).contains(&y) {
            apply_action(null_mut(), 6, &[])
        }
        return;
    }
    if (622..792).contains(&x) && (21..53).contains(&y) {
        ShowWindow(win(), SW_HIDE);
        let len = notes().len();
        new_note();
        if let Some(n) = notes().get(len) {
            quick::start(n.h as _, true, false)
        }
        return;
    }
    let page = PAGE.get();
    if page == 6 {
        if (144..176).contains(&y) && ((248..412).contains(&x) || (424..588).contains(&x)) {
            DB.with_borrow_mut(|d| d.system = x >= 424);
            style::redraw()
        } else if (227..259).contains(&y) && (680..768).contains(&x) {
            DB.with_borrow_mut(|d| d.snap = !d.snap)
        } else if (540..768).contains(&x) && (311..343).contains(&y) {
            quick::pick(0);
            return;
        } else if (540..768).contains(&x) && (359..391).contains(&y) {
            quick::pick(1);
            return;
        } else {
            return;
        }
        if library::flush().is_err() {
            alert("Не удалось сохранить настройки.");
        }
        redraw();
        return;
    }
    if page == 5 {
        DB.with_borrow_mut(|db| {
            if (153..186).contains(&y) && (248..754).contains(&x) {
                db.color = ((x - 248) / 103) as usize;
            }
            if (249..282).contains(&y) && (248..577).contains(&x) {
                db.lines = [1, 3, 5][((x - 248) / 113) as usize];
            }
            if (312..345).contains(&y) {
                db.private = !db.private
            }
            if (367..400).contains(&y) {
                db.open_start = !db.open_start
            }
        });
        if library::flush().is_err() {
            alert("Не удалось сохранить настройки.");
        }
        redraw();
        return;
    }
    if (489..522).contains(&y) && x >= 575 {
        scroll(if x < 686 { -5 } else { 5 });
        return;
    }
    if !(228..792).contains(&x) || !(88..478).contains(&y) || (y - 88) % 78 >= 70 {
        return;
    }
    let Some(row) = ROWS.with_borrow(|a| a.get(OFFSET.get() + ((y - 88) / 78) as usize).cloned())
    else {
        return;
    };
    let n = row.note;
    if page >= 3 {
        if x >= 600 {
            library::restore(n, page == 4);
            go(0);
        } else if !n.hidden {
            preview(&n)
        }
        return;
    }
    if x >= 671 {
        apply_action(n.h as _, if page == 2 { 3 } else { 5 }, &notes());
        redraw();
        return;
    }
    if !reveal(n.h as _) {
        return;
    }
    ShowWindow(win(), SW_HIDE);
    place(&n, true);
    open(n.h as _)
}
unsafe fn preview(n: &Note) {
    let h = win();
    let preview = CreateWindowExW(
        0,
        w("EDIT").as_ptr(),
        w(&n.text).as_ptr(),
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32,
        px(228),
        px(88),
        px(564),
        px(390),
        h,
        45 as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    if preview.is_null() {
        return;
    }
    let f = font(18, false);
    SetWindowLongPtrW(preview, GWLP_USERDATA, f as _);
    SendMessageW(preview, WM_SETFONT, f as _, 1);
    let b = CreateWindowExW(
        0,
        w("BUTTON").as_ptr(),
        w("Закрыть просмотр   ·   Esc").as_ptr(),
        WS_CHILD | WS_VISIBLE,
        px(553),
        px(488),
        px(240),
        px(37),
        h,
        46 as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    glass::dark_control(preview);
    glass::dark_control(b);
    SendMessageW(b, WM_SETFONT, f as _, 1);
    SetFocus(preview);
}
unsafe fn end_preview() -> bool {
    if win().is_null() {
        return false;
    }
    let e = GetDlgItem(win(), 45);
    if e.is_null() {
        return false;
    }
    let f = GetWindowLongPtrW(e, GWLP_USERDATA);
    DestroyWindow(e);
    DestroyWindow(GetDlgItem(win(), 46));
    DeleteObject(f as _);
    InvalidateRect(win(), null(), 0);
    true
}
pub unsafe fn escape() -> bool {
    if win().is_null() || GetForegroundWindow() != win() {
        return false;
    }
    if !end_preview() {
        if PAGE.get() < 5 && GetWindowTextLengthW(field()) > 0 {
            SetWindowTextW(field(), w("").as_ptr());
            return true;
        }
        if GetFocus() == field() {
            SetFocus(win());
            return true;
        }
        ShowWindow(win(), SW_HIDE);
    }
    true
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let r = rect(h);
            let buf = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, r.right, r.bottom);
            let prev = SelectObject(buf, bmp);
            paint(buf);
            BitBlt(dc, 0, 0, r.right, r.bottom, buf, 0, 0, SRCCOPY);
            SelectObject(buf, prev);
            DeleteObject(bmp);
            DeleteDC(buf);
            EndPaint(h, &ps);
        }
        WM_LBUTTONUP => {
            let x = (lp & 65535) as i32 * 96 / DPI.get();
            let y = (lp >> 16) as i32 * 96 / DPI.get();
            if !end_preview() || x < 202 {
                click(x, y)
            }
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => return glass::edit_colors(wp as _),
        WM_COMMAND if wp & 65535 == SEARCH_ID => match (wp >> 16) as u32 {
            0x300 => {
                OFFSET.set(0);
                redraw();
            }
            0x100 | 0x200 => {
                PostMessageW(h, WM_APP + 88, 0, 0);
            }
            _ => {}
        },
        m if m == WM_APP + 88 => sync_search(),
        WM_COMMAND if wp & 65535 == 46 => {
            end_preview();
        }
        WM_MOUSEWHEEL => {
            if GetDlgItem(h, 45).is_null() {
                scroll(if (wp >> 16) as i16 > 0 { -1 } else { 1 })
            }
        }
        WM_CLOSE => {
            end_preview();
            ShowWindow(h, SW_HIDE);
            ROWS.with_borrow_mut(Vec::clear);
        }
        WM_DESTROY => {
            DeleteObject(GetWindowLongPtrW(field(), GWLP_USERDATA) as _);
            WINDOW.set(0);
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
pub unsafe fn verify() {
    show();
    assert_ne!(IsWindowVisible(win()), 0);
    go(0);
    let mut sample = library::blank();
    sample.text = "План\r\nСъёмка видео".into();
    sample.path = Some(r"C:\Секрет\Проект.txt".into());
    assert!(matches_query(&sample, &["съемка", "проект"]));
    assert!(!matches_query(&sample, &["секрет"]));
    sample.hidden = true;
    assert!(!matches_query(&sample, &["проект"]));
    assert!(!matches_query(&sample, &["видео"]));
    let total = entries(0).len();
    focus_search();
    SetWindowTextW(field(), w("НетТакогоТекста079").as_ptr());
    assert_eq!(ROWS.with_borrow(Vec::len), 0);
    click(580, 64);
    assert_eq!(ROWS.with_borrow(Vec::len), total);
    SetFocus(win());
    sync_search();
    UpdateWindow(win());
    let dc = GetDC(win());
    let r = rect(win());
    palette::save_image(dc, dc, r.right, r.bottom, "search");
    ReleaseDC(win(), dc);
    for p in 0..6 {
        go(p);
        UpdateWindow(win());
        if p == 0 || p == 4 || p == 5 {
            render_test(p);
        }
    }
    let original = entries(0)
        .into_iter()
        .map(|e| e.note.id)
        .collect::<Vec<_>>();
    NOTES.with_borrow_mut(|v| v.reverse());
    assert_eq!(
        original,
        entries(0)
            .into_iter()
            .map(|e| e.note.id)
            .collect::<Vec<_>>()
    );
    NOTES.with_borrow_mut(|v| v.reverse());
    go(6);
    render_test(6);
    click(448, 155);
    assert!(style::native());
    render_test(7);
    style::apply(!style::get().light);
    render_test(8);
    style::refresh();
    click(699, 243);
    assert!(DB.with_borrow(|d| d.snap));
    click(699, 243);
    click(290, 155);
    assert!(!style::native());
    go(5);
    click(358, 160);
    assert_eq!(library::blank().color, 1);
    click(257, 257);
    assert_eq!(library::lines(), 1);
    click(712, 331);
    assert!(library::blank().hidden);
    click(712, 331);
    click(360, 256);
    click(250, 160);
    go(4);
    click(316, 100);
    assert!(!GetDlgItem(win(), 45).is_null());
    end_preview();
    SendMessageW(win(), WM_CLOSE, 0, 0);
    assert_eq!(IsWindowVisible(win()), 0);
    notify(WM_LBUTTONUP);
    assert_ne!(IsWindowVisible(win()), 0);
    shutdown();
}

unsafe fn render_test(page: usize) {
    let dc = GetDC(win());
    let buf = CreateCompatibleDC(dc);
    let r = if page == 0 {
        rect(notes()[0].h as _)
    } else {
        rect(win())
    };
    let mut info: BITMAPINFO = zeroed();
    let a = &mut info.bmiHeader;
    a.biSize = 40;
    a.biWidth = r.right;
    a.biHeight = -r.bottom;
    a.biPlanes = 1;
    a.biBitCount = 32;
    let mut data = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
    if !bmp.is_null() {
        let old = SelectObject(buf, bmp);
        if page != 0 {
            paint(buf);
        }
        if page == 0 {
            let mut n = notes()[0].clone();
            n.text = "План на пятницу\r\n\r\nВстреча в 15:00\r\nЗабрать заказ".into();
            n.hidden = false;
            n.ready = false;
            n.path = None;
            n.first = 0;
            paint_card(n.h as _, buf, &n);
            assert!(glass::layer(n.h as _, dc, &n));
        }
        GdiFlush();
        let len = (r.right * r.bottom * 4) as u32;
        let mut bytes = Vec::from(*b"BM");
        bytes.extend((54 + len).to_le_bytes());
        bytes.extend([0; 4]);
        bytes.extend(54u32.to_le_bytes());
        bytes.extend_from_slice(std::slice::from_raw_parts(
            &info as *const _ as *const u8,
            40,
        ));
        bytes.extend_from_slice(std::slice::from_raw_parts(data as *const u8, len as usize));
        fs::write(data_path(page), bytes).unwrap();
        SelectObject(buf, old);
        DeleteObject(bmp);
    }
    DeleteDC(buf);
    ReleaseDC(win(), dc);
}
fn data_path(page: usize) -> PathBuf {
    data().join(format!("launcher-{page}.bmp"))
}

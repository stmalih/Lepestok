use super::*;
use std::{
    sync::mpsc::{self, Receiver, Sender},
    time::Instant,
};
use windows::{
    core::{Interface, Result as WinResult, VARIANT},
    Win32::{
        System::Com::*,
        UI::{Accessibility::*, Shell::*},
    },
};

#[derive(Clone, Debug)]
struct Mark {
    root: usize,
    view: usize,
    left: i32,
    top: i32,
    x: i32,
    y: i32,
    size: i32,
    color: usize,
}
type Links = Vec<(String, usize)>;
enum Request {
    Watch(Links),
    Drop(u64, i32, i32),
    Stop,
}
enum Response {
    Marks(Vec<Mark>),
    Target(u64, Option<String>),
}
struct Monitor {
    send: Sender<Request>,
    recv: Receiver<Response>,
    pending: bool,
}
thread_local! {
 static WATCH:RefCell<Option<Monitor>>=const{RefCell::new(None)};
 static BADGES:RefCell<Vec<usize>>=RefCell::default();
 static LAST:RefCell<Option<(Instant,Vec<Mark>)>>=RefCell::default();
 static GHOST:Cell<usize>=Cell::new(0);
}
unsafe fn name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    let raw = item.GetDisplayName(kind).ok()?;
    let s = raw.to_string().ok();
    CoTaskMemFree(Some(raw.0.cast()));
    s
}
fn relevant(dir: &str, links: &Links) -> bool {
    let key = binding::key(dir.trim_end_matches('\\'));
    links.iter().any(|(s, _)| {
        std::path::Path::new(s)
            .parent()
            .and_then(|v| v.to_str())
            .is_some_and(|p| binding::key(p.trim_end_matches('\\')) == key)
    })
}
unsafe fn class(h: HWND) -> bool {
    let mut b = [0u16; 80];
    let n = GetClassNameW(h, b.as_mut_ptr(), 80);
    matches!(
        String::from_utf16_lossy(&b[..n.max(0) as usize]).as_str(),
        "CabinetWClass" | "ExploreWClass"
    )
}
unsafe fn root_at(x: i32, y: i32) -> HWND {
    GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT)
}
unsafe fn bounds(h: HWND) -> RECT {
    let mut r = zeroed();
    GetWindowRect(h, &mut r);
    r
}
fn inside(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

struct Scanner {
    ui: IUIAutomation,
    cond: IUIAutomationCondition,
    cache: IUIAutomationCacheRequest,
}
impl Scanner {
    unsafe fn new() -> WinResult<Self> {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let cond = ui.CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &VARIANT::from(UIA_ListItemControlTypeId.0),
        )?;
        let cache = ui.CreateCacheRequest()?;
        for prop in [
            UIA_NamePropertyId,
            UIA_BoundingRectanglePropertyId,
            UIA_AutomationIdPropertyId,
        ] {
            cache.AddProperty(prop)?
        }
        Ok(Self { ui, cond, cache })
    }
    unsafe fn visit(
        &self,
        d: IDispatch,
        links: &Links,
        drop: Option<(i32, i32)>,
        test: bool,
        out: &mut Vec<(Mark, String)>,
    ) -> WinResult<()> {
        let sp: IServiceProvider = d.cast()?;
        let browser: IShellBrowser = sp.QueryService(&SID_STopLevelBrowser)?;
        let view = browser.QueryActiveShellView()?;
        let h = view.GetWindow()?.0;
        if IsWindowVisible(h) == 0 {
            return Ok(());
        }
        let root = GetAncestor(h, GA_ROOT);

        if !class(root) || IsIconic(root) != 0 {
            return Ok(());
        }
        let viewport = bounds(h);
        if let Some((x, y)) = drop {
            if !inside(&viewport, x, y) || root_at(x, y) != root {
                return Ok(());
            }
        }
        let v: IFolderView2 = view.cast()?;
        let folder: IShellItem = v.GetFolder()?;
        let dir = name(&folder, SIGDN_FILESYSPATH);
        if !test && drop.is_none() && dir.as_ref().is_some_and(|s| !relevant(s, links)) {
            return Ok(());
        }
        let el = self
            .ui
            .ElementFromHandle(windows::Win32::Foundation::HWND(h))?;
        let rows = el.FindAllBuildCache(TreeScope_Descendants, &self.cond, &self.cache)?;
        let mut mode = FOLDERVIEWMODE(0);
        let mut size = 16;
        let _ = v.GetViewModeAndIconSize(&mut mode, &mut size);

        let first = v.GetVisibleItem(-1, false).unwrap_or(0).max(0);
        let count = v.ItemCount(SVGIO_ALLVIEW)?;
        let scale = GetDpiForWindow(h).max(96) as i32;
        let px = |n: i32| n * scale / 96;
        for ordinal in 0..rows.Length()?.min(2048) {
            let Ok(row) = rows.GetElement(ordinal) else {
                continue;
            };
            let Ok(r) = row.CachedBoundingRectangle() else {
                continue;
            };
            if r.right <= r.left
                || r.bottom <= r.top
                || r.bottom < viewport.top
                || r.top > viewport.bottom
            {
                continue;
            }
            if let Some((x, y)) = drop {
                if x < r.left || x >= r.right || y < r.top || y >= r.bottom {
                    continue;
                }
            }
            let Ok(title) = row.CachedName() else {
                continue;
            };
            let title = title.to_string();
            if title.is_empty() {
                continue;
            }
            if drop.is_none()
                && !test
                && !links.iter().any(|(s, _)| {
                    std::path::Path::new(s)
                        .file_name()
                        .and_then(|q| q.to_str())
                        .is_some_and(|t| t.to_lowercase().starts_with(&title.to_lowercase()))
                })
            {
                continue;
            }
            let raw = row
                .CachedAutomationId()
                .ok()
                .and_then(|s| s.to_string().parse::<i32>().ok())
                .unwrap_or(-1);
            let mut found = None;
            for index in [
                first + ordinal,
                raw,
                first + ordinal - 1,
                first + ordinal + 1,
            ] {
                if index < 0 || index >= count {
                    continue;
                }
                let Ok(item) = v.GetItem::<IShellItem>(index) else {
                    continue;
                };
                if name(&item, SIGDN_NORMALDISPLAY).as_deref() != Some(&title) {
                    continue;
                }
                if let Some(path) = name(&item, SIGDN_FILESYSPATH) {
                    found = Some(path);
                    break;
                }
            }
            let Some(path) = found else { continue };
            let color = links
                .iter()
                .find(|(s, _)| binding::key(s) == binding::key(&path))
                .map(|(_, c)| *c);
            if drop.is_none() && !test && color.is_none() {
                continue;
            }
            let width = r.right - r.left;
            let height = r.bottom - r.top;
            let large = matches!(mode.0, 1 | 5 | 7) || height > px(60) && width < height * 2;
            let icon = size.clamp(px(16), height.max(px(16))).min(width);
            let side = if large {
                (icon / 3).clamp(px(14), px(24))
            } else {
                px(12).min(height)
            };
            let (x, y) = if large {
                (r.left + (width + icon) / 2 - side, r.top + px(2))
            } else {
                let mut edge = r.left + icon + px(2);
                if let Ok(walker) = self.ui.ControlViewWalker() {
                    if let Ok(label) = walker.GetFirstChildElement(&row) {
                        if let Ok(box_) = label.CurrentBoundingRectangle() {
                            if box_.left - r.left >= icon && box_.left - r.left < icon + px(48) {
                                edge = box_.left - px(3);
                            }
                        }
                    }
                }
                (edge - side, r.top + (height - icon) / 2)
            };
            if drop.is_none()
                && (!inside(&viewport, x, y) || !inside(&viewport, x + side - 1, y + side - 1))
            {
                continue;
            }
            out.push((
                Mark {
                    root: root as _,
                    view: h as _,
                    left: viewport.left,
                    top: viewport.top,
                    x,
                    y,
                    size: side,
                    color: color.unwrap_or(0),
                },
                path,
            ));
            if drop.is_some() {
                break;
            }
        }
        Ok(())
    }
    unsafe fn scan(
        &self,
        links: &Links,
        drop: Option<(i32, i32)>,
        test: bool,
    ) -> WinResult<Vec<(Mark, String)>> {
        let sw: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
        let mut out = vec![];
        for i in 0..sw.Count()? {
            if let Ok(d) = sw.Item(&VARIANT::from(i)) {
                let _ = self.visit(d, links, drop, test, &mut out);
            }
        }
        Ok(out)
    }
}
pub unsafe fn init() {
    register("Lepestok.FileBadge", Some(paint));
    if TEST.get() {
        return;
    }
    let (tx, rx) = mpsc::channel();
    let (back, front) = mpsc::channel();
    WATCH.replace(Some(Monitor {
        send: tx,
        recv: front,
        pending: false,
    }));
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return;
        }
        if let Ok(scanner) = Scanner::new() {
            while let Ok(req) = rx.recv() {
                let answer = match req {
                    Request::Stop => break,
                    Request::Watch(links) => Response::Marks(
                        scanner
                            .scan(&links, None, false)
                            .unwrap_or_default()
                            .into_iter()
                            .map(|(m, _)| m)
                            .collect(),
                    ),
                    Request::Drop(id, x, y) => Response::Target(
                        id,
                        scanner
                            .scan(&vec![], Some((x, y)), false)
                            .unwrap_or_default()
                            .pop()
                            .map(|(_, s)| s),
                    ),
                };
                if back.send(answer).is_err() {
                    break;
                }
            }
        }
        CoUninitialize();
    });
    SetTimer(ctrl(), 41, 260, None);
}
unsafe fn window() -> HWND {
    let h = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
        w("Lepestok.FileBadge").as_ptr(),
        null(),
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
    SetLayeredWindowAttributes(h, 0, 255, LWA_ALPHA);
    h
}
unsafe extern "system" fn paint(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCHITTEST {
        return HTTRANSPARENT as _;
    }
    if msg != WM_PAINT {
        return DefWindowProcW(h, msg, wp, lp);
    }
    let mut ps = zeroed();
    let dc = BeginPaint(h, &mut ps);
    let r = rect(h);
    let a = r.right;
    let c = COLORS[GetWindowLongPtrW(h, GWLP_USERDATA) as usize % 5];
    fill(dc, r, INK);
    fill(dc, area(1, 1, a - 2, a - 2), c);
    fill(dc, area(a / 5, a / 4, a * 3 / 5, (a / 8).max(1)), INK);
    fill(dc, area(a / 5, a / 2, a * 2 / 5, (a / 8).max(1)), INK);
    for j in 0..a / 3 {
        fill(dc, area(a - j, a - a / 3 + j, j, 1), INK)
    }
    EndPaint(h, &ps);
    0
}
unsafe fn position(h: HWND, x: i32, y: i32, size: i32, color: usize) {
    let prev = SetWindowLongPtrW(h, GWLP_USERDATA, color as _);
    let r = bounds(h);
    if IsWindowVisible(h) == 0 || r.left != x || r.top != y || r.right - r.left != size {
        SetWindowPos(
            h,
            HWND_TOPMOST,
            x,
            y,
            size,
            size,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
    if prev != color as isize {
        InvalidateRect(h, null(), 0);
    }
    UpdateWindow(h);
}
pub unsafe fn render() {
    let marks = LAST.with_borrow(|v| {
        v.as_ref()
            .filter(|(t, _)| t.elapsed().as_millis() < 1600)
            .map(|(_, a)| a.clone())
            .unwrap_or_default()
    });
    let mut pool = BADGES.take();
    let mut used = 0;
    for m in marks {
        let r = bounds(m.view as _);
        if r.left != m.left
            || r.top != m.top
            || IsWindowVisible(m.view as _) == 0
            || IsIconic(m.root as _) != 0
        {
            continue;
        }
        let top = root_at(m.x + m.size / 2, m.y + m.size / 2);
        if top != m.root as HWND {
            continue;
        }
        if pool.len() == used {
            pool.push(window() as usize)
        }
        position(pool[used] as _, m.x, m.y, m.size, m.color);
        used += 1;
    }
    for &h in &pool[used..] {
        if IsWindowVisible(h as _) != 0 {
            ShowWindow(h as _, SW_HIDE);
        }
    }
    BADGES.replace(pool);
}
pub unsafe fn scan() {
    let links = NOTES.with_borrow(|v| {
        v.iter()
            .filter_map(|n| n.path.clone().map(|s| (s, n.color)))
            .collect::<Links>()
    });
    if links.is_empty() {
        LAST.take();
        render();
        return;
    }
    WATCH.with_borrow_mut(|v| {
        if let Some(m) = v {
            if !m.pending {
                m.pending = m.send.send(Request::Watch(links)).is_ok();
            }
        }
    });
}
pub unsafe fn tick() {
    let results = WATCH.with_borrow(|v| {
        v.as_ref()
            .map(|m| m.recv.try_iter().collect::<Vec<_>>())
            .unwrap_or_default()
    });
    for response in results {
        match response {
            Response::Marks(a) => {
                WATCH.with_borrow_mut(|v| {
                    if let Some(m) = v {
                        m.pending = false;
                    }
                });
                LAST.replace(Some((Instant::now(), a)));
                render();
            }
            Response::Target(id, path) => {
                if let Some(n) = notes().iter().find(|n| n.id == id) {
                    if let Some(s) = path {
                        files::link(n.h as _, s);
                        scan()
                    } else {
                        alert("Не удалось определить объект. Отпустите стикер на значке или имени файла в открытой папке.");
                    }
                }
            }
        }
    }
}
pub unsafe fn ghost(color: usize) {
    let p = point();
    if class(root_at(p.x, p.y)) {
        let mut h = GHOST.get() as HWND;
        if h.is_null() {
            h = window();
            GHOST.set(h as _);
        }
        position(h, p.x + px(12), p.y + px(16), px(20), color);
    } else {
        hide_ghost()
    }
}
pub unsafe fn hide_ghost() {
    let h = GHOST.get() as HWND;
    if !h.is_null() {
        ShowWindow(h, SW_HIDE);
    }
}
pub unsafe fn release(n: &Note) -> bool {
    hide_ghost();
    let p = point();
    if !class(root_at(p.x, p.y)) {
        return false;
    }
    place(n, true);
    WATCH.with_borrow(|v| {
        v.as_ref()
            .is_some_and(|m| m.send.send(Request::Drop(n.id, p.x, p.y)).is_ok())
    })
}
pub unsafe fn stop() {
    if let Some(m) = WATCH.take() {
        let _ = m.send.send(Request::Stop);
    }
    for h in BADGES.take() {
        DestroyWindow(h as _);
    }
    if GHOST.get() != 0 {
        DestroyWindow(GHOST.replace(0) as _);
    }
}
pub unsafe fn verify() {
    let result = std::thread::spawn(|| unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().ok()?;
        let scanner = Scanner::new().ok()?;
        let rows = scanner.scan(&vec![], None, true).ok()?;
        let mut samples = Vec::new();
        for (m, path) in &rows {
            if samples.iter().filter(|a: &&Mark| a.root == m.root).count() >= 2 {
                continue;
            }
            let xy = (m.x + m.size / 2, m.y + m.size / 2);
            if root_at(xy.0, xy.1) != m.root as HWND {
                continue;
            }
            let resolved = scanner.scan(&vec![], Some(xy), false).ok()?;
            assert!(resolved.iter().any(|(_, p)| p == path));
            let marks = scanner.scan(&vec![(path.clone(), 0)], None, false).ok()?;
            assert!(marks
                .iter()
                .any(|(a, p)| p == path && a.x == m.x && a.y == m.y));
            samples.push(m.clone());
        }
        Some((rows.len(), samples))
    })
    .join()
    .unwrap()
    .unwrap_or_default();
    let (count, samples) = result;
    let tested = samples.len();
    let mut visible = 0;
    for m in samples {
        LAST.replace(Some((Instant::now(), vec![m.clone()])));
        render();
        std::thread::sleep(std::time::Duration::from_millis(100));
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, m.size, m.size);
        let old = SelectObject(dc, bmp);
        BitBlt(
            dc,
            0,
            0,
            m.size,
            m.size,
            screen,
            m.x,
            m.y,
            SRCCOPY | CAPTUREBLT,
        );
        let yellow = (1..m.size - 1)
            .filter(|j| GetPixel(dc, 2, *j) == COLORS[0])
            .count()
            >= 3;
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
        if yellow {
            visible += 1
        }
        LAST.take();
        render();
    }
    fs::write(
        "explorer-check.txt",
        format!("rows={count} tested={tested} verified_overlays={visible}"),
    )
    .unwrap();
    stop();
}

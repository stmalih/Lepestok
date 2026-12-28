use super::*;
thread_local! {static MENU:Cell<usize>=Cell::new(0);pub static CHECKED:Cell<usize>=Cell::new(0);}
pub unsafe fn verify(m: HMENU) {
    MENU.set(m as _);
    SetTimer(ctrl(), 87, 450, None);
}
pub unsafe fn inspect() {
    KillTimer(ctrl(), 87);
    let m = MENU.get() as HMENU;
    let dc = GetDC(null_mut());
    let mut found = 0;
    for (i, color) in COLORS.iter().enumerate() {
        let mut r: RECT = zeroed();
        if GetMenuItemRect(null_mut(), m, (3 + i) as _, &mut r) == 0 {
            continue;
        }
        let y = (r.top + r.bottom) / 2;
        if (r.left..(r.left + px(44)).min(r.right)).any(|x| GetPixel(dc, x, y) == *color) {
            found += 1
        }
    }
    let mut first: RECT = zeroed();
    let mut last: RECT = zeroed();
    if GetMenuItemRect(null_mut(), m, 0, &mut first) != 0
        && GetMenuItemRect(null_mut(), m, (GetMenuItemCount(m) - 1) as _, &mut last) != 0
    {
        let a = first.right - first.left;
        let b = last.bottom - first.top;
        let mem = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, a, b);
        let old = SelectObject(mem, bmp);
        for i in 0..GetMenuItemCount(m) {
            let mut rect: RECT = zeroed();
            GetMenuItemRect(null_mut(), m, i as _, &mut rect);
            let mut info: MENUITEMINFOW = zeroed();
            info.cbSize = size_of::<MENUITEMINFOW>() as _;
            info.fMask = MIIM_DATA;
            GetMenuItemInfoW(m, i as _, 1, &mut info);
            let mut item: windows_sys::Win32::UI::Controls::DRAWITEMSTRUCT = zeroed();
            item.hDC = mem;
            item.itemData = info.dwItemData;
            item.rcItem = area(0, rect.top - first.top, a, rect.bottom - rect.top);
            if i == 4 {
                item.itemState = 1;
            }
            popup::draw(&item as *const _ as _);
        }
        assert_eq!(GetPixel(mem, 1, 1), 0x342f2e);
        save_image(dc, mem, a, b, "menu");
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
    }
    ReleaseDC(null_mut(), dc);
    CHECKED.set(found);
    EndMenu();
}

pub unsafe fn save_image(dc: HDC, mem: HDC, a: i32, b: i32, name: &str) {
    let mut info: BITMAPINFO = zeroed();
    let head = &mut info.bmiHeader;
    head.biSize = 40;
    head.biWidth = a;
    head.biHeight = -b;
    head.biPlanes = 1;
    head.biBitCount = 32;
    let mut raw = null_mut();
    let buf = CreateCompatibleDC(dc);
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut raw, null_mut(), 0);
    let old = SelectObject(buf, bmp);
    BitBlt(buf, 0, 0, a, b, mem, 0, 0, SRCCOPY);
    GdiFlush();
    let mut out = Vec::new();
    out.extend(a.to_le_bytes());
    out.extend(b.to_le_bytes());
    out.extend_from_slice(std::slice::from_raw_parts(
        raw as *const u8,
        (a * b * 4) as usize,
    ));
    fs::write(format!("{name}.bgra"), out).unwrap();
    SelectObject(buf, old);
    DeleteObject(bmp);
    DeleteDC(buf);
}

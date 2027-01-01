use super::*;
// Premultiplied glass surfaces. Cache only the material, never text or screenshots.
struct Tile {
    key: (i32, i32, u32, i32, u8),
    bitmap: usize,
}
impl Drop for Tile {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.bitmap as _);
        }
    }
}
thread_local! {static TILES:RefCell<Vec<Tile>>=RefCell::default();}
fn pixel(c: u32, alpha: f32) -> u32 {
    let a = (255. * alpha.clamp(0., 1.) + 0.5) as u32;
    let ch = |i: u32| (((c >> i) & 255) * a + 127) / 255;
    (a << 24) | (ch(0) << 16) | (ch(8) << 8) | ch(16)
}
pub fn mix(c: u32, d: u32, t: f32) -> u32 {
    let f = |i: u32| {
        let a = ((c >> i) & 255) as f32;
        let b = ((d >> i) & 255) as f32;
        (a + (b - a) * t.clamp(0., 1.) + 0.5) as u32
    };
    f(0) | (f(8) << 8) | (f(16) << 16)
}
unsafe fn bitmap(dc: HDC, w: i32, h: i32, mut f: impl FnMut(f32, f32) -> u32) -> HBITMAP {
    let mut info: BITMAPINFO = zeroed();
    let a = &mut info.bmiHeader;
    a.biSize = 40;
    a.biWidth = w;
    a.biHeight = -h;
    a.biPlanes = 1;
    a.biBitCount = 32;
    let mut raw = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut raw, null_mut(), 0);
    if !bmp.is_null() {
        let data = std::slice::from_raw_parts_mut(raw as *mut u32, w as usize * h as usize);
        for (j, row) in data.chunks_exact_mut(w as usize).enumerate() {
            for (i, v) in row.iter_mut().enumerate() {
                *v = f(i as f32 + 0.5, j as f32 + 0.5)
            }
        }
    }
    bmp
}
unsafe fn draw(dc: HDC, r: RECT, b: HBITMAP) {
    if b.is_null() {
        return;
    }
    let mem = CreateCompatibleDC(dc);
    let old = SelectObject(mem, b);
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    GdiAlphaBlend(
        dc,
        r.left,
        r.top,
        w,
        h,
        mem,
        0,
        0,
        w,
        h,
        BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        },
    );
    SelectObject(mem, old);
    DeleteDC(mem);
}
pub unsafe fn mask(dc: HDC, r: RECT, shade: impl Fn(f32, f32) -> f32) {
    let s = DPI.get() as f32 / 96.;
    let b = bitmap(dc, r.right - r.left, r.bottom - r.top, |x, y| {
        pixel(style::fg(0xfff9f8), shade(x / s, y / s))
    });
    draw(dc, r, b);
    DeleteObject(b);
}
pub unsafe fn surface(dc: HDC, r: RECT, c: u32, rad: i32, kind: u8) {
    if style::native() && kind != 0 {
        style::panel(dc, r, c, rad, kind);
        return;
    }
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 0 || h <= 0 {
        return;
    }
    let radius = px(rad).min(w / 2).min(h / 2);
    let key = (w, h, c, radius, kind);
    TILES.with_borrow_mut(|tiles| {
        if let Some(t) = tiles.iter().find(|t| t.key == key) {
            draw(dc, r, t.bitmap as _);
            return;
        }
        let scale = DPI.get() as f32 / 96.;
        let b = bitmap(dc, w, h, |x, y| {
            let (a, b) = (w as f32, h as f32);
            let (u, v) = (x / a, y / b);
            let light = |cx: f32, cy: f32, s: f32| {
                let q = ((u - cx).powi(2) + (v - cy).powi(2)) * s;
                1. / (1. + q * q)
            };
            if kind == 5 {
                return pixel(
                    0xffffff,
                    0.055
                        * (1. - 4. * ((u - 0.5).powi(2) + (v - 0.5).powi(2)))
                            .max(0.)
                            .powi(3),
                );
            }
            if kind == 1 {
                let c = mix(0x443c3c, 0x453731, light(0.55, 0., 6.));
                let c = mix(c, 0x49382a, light(0.73, 1., 6.));
                return pixel(mix(c, 0x524549, 0.65 * light(0.30, 0.60, 6.)), 1.);
            }
            let rad = radius as f32;
            let dx = rad - x.min(a - x);
            let dy = rad - y.min(b - y);
            let d = (rad - (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt() - dx.max(dy).min(0.))
                / scale;
            if d < -0.5 {
                return 0;
            }
            let inside = (d + 0.5).clamp(0., 1.);
            if kind == 0 {
                return pixel(c, inside);
            }
            let edge = (1.03 - d).clamp(0., 1.);
            let big = matches!(kind, 2 | 3 | 4);
            let base = match kind {
                3 => {
                    let base = mix(0x302b2b, 0x3e322b, light(0.12, 0.98, 3.));
                    mix(base, c, 0.035 + 0.085 * light(0.98, 0.04, 5.))
                }
                2 | 4 => mix(0x302b2c, 0x382e28, 0.65 * light(0.25, 1., 5.)),
                6 => 0xf2daeb,
                7 => 0xe3c4bd,
                8 => 0x302d2d,
                _ => c,
            };
            let opacity = match kind {
                3 => 1.,
                2 => 0.84,
                4 => 0.72,
                6 => 0.113,
                7 => 0.17,
                8 => 0.88,
                9 => 0.26,
                _ => 0.94,
            };
            let rim = (1. - d / if big { 13. } else { 7. }).clamp(0., 1.).powi(3);
            let glint = if big {
                0.036 + 0.12 * v.powi(9) + 0.029 * (1. - v).powi(12)
            } else {
                0.043 + 0.07 * v.powi(4)
            };
            let line = if big {
                0.06 + 0.21 * (v - 0.48).abs() * 2.
            } else if kind == 6 || kind == 7 {
                0.02
            } else {
                0.17
            };
            let k = (glint * rim + line * edge).min(1.);
            let alpha = opacity + (1. - opacity) * k;
            pixel(mix(base, 0xfffcfa, k / alpha), alpha * inside)
        });
        if b.is_null() {
            fill(dc, r, c);
            return;
        }
        draw(dc, r, b);
        if kind == 3 {
            tiles.retain(|t| t.key.4 != 3 || t.key.2 != c || t.key.0 == w && t.key.1 == h);
        }
        if tiles.len() >= 36 {
            tiles.remove(0);
        }
        tiles.push(Tile {
            key,
            bitmap: b as _,
        })
    });
}

thread_local! {static HOVER:Cell<(usize,i32,i32)>=Cell::new((0,0,0));}
pub unsafe fn track() {
    let p = point();
    let h = WindowFromPoint(p);
    let active = !h.is_null()
        && (launcher::is_home(h)
            || NOTES.with_borrow(|v| v.iter().any(|n| n.h == h as usize && n.path.is_none())));
    let next = if active {
        (h as usize, p.x, p.y)
    } else {
        (0, 0, 0)
    };
    let old = HOVER.replace(next);
    if old != next {
        if old.0 != 0 && old.0 != next.0 && IsWindow(old.0 as _) != 0 {
            InvalidateRect(old.0 as _, null(), 0);
        }
        if active {
            InvalidateRect(h, null(), 0);
        }
    }
}
pub unsafe fn shine(h: HWND, dc: HDC) {
    let (id, x, y) = HOVER.get();
    if id == 0 || id != h as usize {
        return;
    }
    let mut p = POINT { x, y };
    ScreenToClient(h, &mut p);
    let size = px(105);
    surface(
        dc,
        area(p.x - size, p.y - size, size * 2, size * 2),
        0xffffff,
        0,
        5,
    );
}

pub unsafe fn glyph(dc: HDC, r: RECT, code: u16, color: u32) {
    let f = CreateFontW(
        -px(16),
        0,
        0,
        0,
        400,
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        w("Segoe MDL2 Assets").as_ptr(),
    );
    let old = SelectObject(dc, f);
    SetTextColor(dc, style::fg(color));
    SetBkMode(dc, TRANSPARENT as _);
    let mut pos = r;
    DrawTextW(
        dc,
        &code,
        1,
        &mut pos,
        DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_NOPREFIX,
    );
    SelectObject(dc, old);
    DeleteObject(f);
}

pub unsafe fn dark_control(h: HWND) {
    windows_sys::Win32::UI::Controls::SetWindowTheme(
        h,
        w(if style::native() && style::get().light {
            "Explorer"
        } else {
            "DarkMode_Explorer"
        })
        .as_ptr(),
        null(),
    );
}
pub unsafe fn edit_colors(dc: HDC) -> LRESULT {
    if style::native() {
        let p = style::get();
        SetTextColor(dc, p.ink);
        SetBkColor(dc, p.plate);
        SetDCBrushColor(dc, p.plate);
        return GetStockObject(DC_BRUSH) as _;
    }
    SetTextColor(dc, 0xfff9f8);
    SetBkColor(dc, 0x332e2d);
    SetDCBrushColor(dc, 0x332e2d);
    GetStockObject(DC_BRUSH) as _
}
pub unsafe fn alpha_launcher(h: HWND) {
    SetLayeredWindowAttributes(h, 0, if style::native() { 255 } else { 239 }, LWA_ALPHA);
}
// Only the bare material is retained. Neither letters nor controls enter this cache.
struct Material {
    key: (i32, i32, i32, i32, u32, i32),
    raw: Vec<u32>,
    glass: Vec<u32>,
    partial: usize,
}
thread_local! {static MATERIAL:RefCell<Option<Material>>=const{RefCell::new(None)};}
struct Shader<'a> {
    a: i32,
    b: i32,
    rad: f32,
    rim: f32,
    pos: POINT,
    frost: Option<&'a Frost>,
    native: bool,
}
impl Shader<'_> {
    fn shade(&self, p: u32, i: i32, j: i32) -> u32 {
        let x = i.min(self.a - 1 - i) as f32 + 0.5;
        let y = j.min(self.b - 1 - j) as f32 + 0.5;
        let interior = x.min(y) >= self.rad.max(self.rim);
        let mut coverage = 1.;
        let mut rim = 0.;
        if !interior {
            let dx = (self.rad - x).max(0.);
            let dy = (self.rad - y).max(0.);
            let edge = (self.rad - (dx * dx + dy * dy).sqrt()).min(x).min(y);
            coverage = (edge + 0.5).clamp(0., 1.);
            rim = (1. - edge / self.rim).clamp(0., 1.).powi(3);
        }
        let l = ((p >> 16) & 255).max((p >> 8) & 255).max(p & 255);
        let body = if self.native {
            0.
        } else {
            1. - ((l as f32 - 75.) / 105.).clamp(0., 1.)
        };
        if body == 0. && coverage == 1. {
            return p | 0xff000000;
        }
        let mut c = p;
        if body > 0. {
            if let Some(f) = self.frost {
                let bend = 0.16 * rim;
                let sample = f.sample(
                    (self.pos.x + i) as f32 + (self.a as f32 * 0.5 - i as f32) * bend,
                    (self.pos.y + j) as f32 + (self.b as f32 * 0.5 - j as f32) * bend,
                );
                c = mix(c, sample, body * (0.175 + 0.29 * rim));
            }
            if rim > 0. {
                c = mix(
                    c,
                    0xffffff,
                    body * rim * (0.21 + 0.13 * ((i + j) as f32 / self.a as f32 * 5.).cos()),
                );
            }
        }
        let alpha = (coverage * (1. - 0.105 * body) * 255. + 0.5) as u32;
        let mul = |s: u32| (((c >> s) & 255) * alpha + 127) / 255;
        (alpha << 24) | (mul(16) << 16) | (mul(8) << 8) | mul(0)
    }
}
pub unsafe fn layer(h: HWND, dc: HDC, n: &Note) -> bool {
    let r = rect(h);
    let (a, b) = (r.right, r.bottom);
    if a <= 0 || b <= 0 {
        return false;
    }
    let mut info: BITMAPINFO = zeroed();
    let head = &mut info.bmiHeader;
    head.biSize = 40;
    head.biWidth = a;
    head.biHeight = -b;
    head.biPlanes = 1;
    head.biBitCount = 32;
    let mut raw = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut raw, null_mut(), 0);
    if bmp.is_null() {
        return false;
    }
    let mem = CreateCompatibleDC(dc);
    let old = SelectObject(mem, bmp);
    let e = ED.get();
    let editing = e.h == h as usize && e.bg == 0;
    let theme = style::get();
    let mut pos = POINT { x: 0, y: 0 };
    ClientToScreen(h, &mut pos);
    if !theme.system && WALL.with_borrow(Option::is_none) {
        WALL.replace(wall(dc));
    }
    let key = (a, b, pos.x, pos.y, COLORS[n.color % 5], DPI.get());
    let dragging = DRAG.get();
    let resize = dragging.h == h as usize && dragging.edges != 0 && dragging.moved;
    let cacheable = !theme.system && !resize && a as i64 * b as i64 <= 4_000_000;
    let mut material = if cacheable {
        MATERIAL.take().filter(|v| v.key == key)
    } else {
        None
    };
    let count = a as usize * b as usize;
    let pixels = || std::slice::from_raw_parts_mut(raw as *mut u32, count);
    let mut partial = 0;
    let shader = Shader {
        a,
        b,
        pos,
        rad: px(if theme.system { 10 } else { 20 }) as f32,
        rim: px(12).max(1) as f32,
        native: theme.system,
        frost: None,
    };
    if let Some(base) = material.as_ref() {
        pixels().copy_from_slice(&base.raw);
    } else {
        fill(mem, r, if theme.system { theme.plate } else { 0x302c2c });
        if resize && !theme.system {
            // Reuse the gradient while the mouse is down, then draw the exact rim at release.
            let reused = TILES.with_borrow(|tiles| {
                if let Some(t) = tiles
                    .iter()
                    .rev()
                    .find(|t| t.key.4 == 3 && t.key.2 == key.4)
                {
                    let src = CreateCompatibleDC(mem);
                    let old = SelectObject(src, t.bitmap as _);
                    let inset = px(7).min(t.key.0 / 4).min(t.key.1 / 4);
                    let ok = StretchBlt(
                        mem,
                        0,
                        0,
                        a,
                        b,
                        src,
                        inset,
                        inset,
                        t.key.0 - inset * 2,
                        t.key.1 - inset * 2,
                        SRCCOPY,
                    );
                    SelectObject(src, old);
                    DeleteDC(src);
                    ok != 0
                } else {
                    false
                }
            });
            if !reused {
                surface(mem, r, key.4, 20, 3);
            }
        } else {
            surface(mem, r, key.4, 20, 3);
        }
        if cacheable {
            GdiFlush();
            let raw = pixels().to_vec();
            let mut glass = raw.clone();
            WALL.with_borrow(|wall| {
                let s = Shader {
                    frost: wall.as_ref(),
                    ..shader
                };
                for (j, row) in glass.chunks_exact_mut(a as usize).enumerate() {
                    for (i, p) in row.iter_mut().enumerate() {
                        *p = s.shade(*p, i as i32, j as i32);
                        if *p >> 24 > 0 && *p >> 24 < 200 {
                            partial += 1;
                        }
                    }
                }
            });
            material = Some(Material {
                key,
                raw,
                glass,
                partial,
            });
        }
    }
    if editing {
        quick::compose(mem, e);
    } else {
        card_content(h, mem, n, r);
    }
    GdiFlush();
    let data = pixels();
    WALL.with_borrow(|wall| {
        let s = Shader {
            frost: wall.as_ref(),
            ..shader
        };
        if let Some(base) = material.as_ref() {
            partial = base.partial;
            for (j, ((row, orig), shaded)) in data
                .chunks_exact_mut(a as usize)
                .zip(base.raw.chunks_exact(a as usize))
                .zip(base.glass.chunks_exact(a as usize))
                .enumerate()
            {
                for (i, ((p, before), after)) in row.iter_mut().zip(orig).zip(shaded).enumerate() {
                    *p = if *p == *before {
                        *after
                    } else {
                        s.shade(*p, i as i32, j as i32)
                    };
                }
            }
        } else {
            let margin = px(21).min(a / 2);
            for (j, row) in data.chunks_exact_mut(a as usize).enumerate() {
                let j = j as i32;
                for (i, p) in row.iter_mut().enumerate() {
                    let i = i as i32;
                    if (resize || theme.system)
                        && (i >= margin && i < a - margin || j >= margin && j < b - margin)
                    {
                        if theme.system || (*p & 0x00808080) != 0 {
                            *p |= 0xff000000;
                        } else {
                            let rb = ((*p & 0xff00ff) * 229 >> 8) & 0xff00ff;
                            let g = ((*p & 0xff00) * 229 >> 8) & 0xff00;
                            *p = 0xe4000000 | rb | g;
                        }
                    } else {
                        *p = s.shade(*p, i, j);
                        if *p >> 24 > 0 && *p >> 24 < 200 {
                            partial += 1;
                        }
                    }
                }
            }
        }
    });
    if material.is_some() {
        MATERIAL.replace(material);
    }
    let ok = UpdateLayeredWindow(
        h,
        null_mut(),
        null(),
        &SIZE { cx: a, cy: b },
        mem,
        &POINT { x: 0, y: 0 },
        0,
        &BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        },
        ULW_ALPHA,
    );
    if TEST.get() {
        let mid = data[data.len() / 2 + a as usize / 2] >> 24;
        fs::write(
            "glass-check.txt",
            format!(
                "layered={ok} edge={partial} alpha={mid} frost={}",
                WALL.with_borrow(Option::is_some)
            ),
        )
        .ok();
        if ok != 0 {
            if editing || n.text.starts_with("План на пятницу") {
                let mut out = Vec::new();
                out.extend(a.to_le_bytes());
                out.extend(b.to_le_bytes());
                out.extend_from_slice(std::slice::from_raw_parts(
                    raw as *const u8,
                    (a * b * 4) as usize,
                ));
                fs::write(if editing { "typing.bgra" } else { "glass.bgra" }, out).unwrap();
            }
            assert!(partial > 8);
            assert_eq!(data[0], 0);
        }
    }
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
    ok != 0
}

// PaintDesktop only renders wallpaper. Never sample other windows or sticky text.
struct Frost {
    cols: usize,
    rows: usize,
    x: i32,
    y: i32,
    pixels: Vec<u32>,
}
thread_local! {static WALL:RefCell<Option<Frost>>=const{RefCell::new(None)};}
pub unsafe fn refresh_wall() {
    MATERIAL.take();
    WALL.take();
}
unsafe fn wall(dc: HDC) -> Option<Frost> {
    let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let w = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    let h = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    if w <= 0 || h <= 0 || w as i64 * h as i64 > 48000000 {
        return None;
    }
    let cols = (w + 19) / 20;
    let rows = (h + 19) / 20;
    let mut pixels = vec![0u32; (cols * rows) as usize];
    let buf = CreateCompatibleDC(dc);
    let bmp = CreateCompatibleBitmap(dc, w, h);
    if bmp.is_null() {
        DeleteDC(buf);
        return None;
    }
    let prev = SelectObject(buf, bmp);
    SetViewportOrgEx(buf, -x, -y, null_mut());
    let ok = PaintDesktop(buf);
    SetViewportOrgEx(buf, 0, 0, null_mut());
    let small = CreateCompatibleDC(dc);
    let mini = CreateCompatibleBitmap(dc, cols, rows);
    let orig = SelectObject(small, mini);
    SetStretchBltMode(small, HALFTONE);
    SetBrushOrgEx(small, 0, 0, null_mut());
    StretchBlt(small, 0, 0, cols, rows, buf, 0, 0, w, h, SRCCOPY);
    SelectObject(small, orig);
    SelectObject(buf, prev);
    DeleteObject(bmp);
    DeleteDC(buf);
    let mut info: BITMAPINFO = zeroed();
    let head = &mut info.bmiHeader;
    head.biSize = 40;
    head.biWidth = cols;
    head.biHeight = -rows;
    head.biPlanes = 1;
    head.biBitCount = 32;
    let count = GetDIBits(
        small,
        mini,
        0,
        rows as _,
        pixels.as_mut_ptr().cast(),
        &mut info,
        DIB_RGB_COLORS,
    );
    DeleteObject(mini);
    DeleteDC(small);
    if count != rows || ok == 0 {
        return None;
    }
    for _ in 0..2 {
        let source = pixels.clone();
        for j in 1..rows - 1 {
            for i in 1..cols - 1 {
                let id = (j * cols + i) as usize;
                let step = cols as usize;
                pixels[id] = mix(
                    source[id],
                    mix(
                        mix(source[id - 1], source[id + 1], 0.5),
                        mix(source[id - step], source[id + step], 0.5),
                        0.5,
                    ),
                    0.75,
                );
            }
        }
    }
    if TEST.get() {
        for j in 0..rows {
            for i in 0..cols {
                pixels[(j * cols + i) as usize] = if ((j + i) / 5) % 2 == 0 {
                    0x4069d0
                } else {
                    0x261a52
                };
            }
        }
    }
    Some(Frost {
        cols: cols as _,
        rows: rows as _,
        x,
        y,
        pixels,
    })
}
impl Frost {
    fn sample(&self, x: f32, y: f32) -> u32 {
        let x = ((x - self.x as f32) / 20. - 0.5).clamp(0., (self.cols - 1) as f32);
        let y = ((y - self.y as f32) / 20. - 0.5).clamp(0., (self.rows - 1) as f32);
        let row = |j: usize| {
            let i = j * self.cols;
            mix(
                self.pixels[i + x as usize],
                self.pixels[i + (x as usize + 1).min(self.cols - 1)],
                x.fract(),
            )
        };
        mix(
            row(y as usize),
            row((y as usize + 1).min(self.rows - 1)),
            y.fract(),
        )
    }
}

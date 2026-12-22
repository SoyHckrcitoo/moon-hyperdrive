//! UI nativa Win32 para los instaladores Moon (sin consola, sin .bat).
#![allow(non_snake_case, dead_code)]
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr::null_mut;

pub type Hwnd = *mut core::ffi::c_void;
type Hdc = *mut core::ffi::c_void;
type Hinstance = *mut core::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect { left: i32, top: i32, right: i32, bottom: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point { x: i32, y: i32 }
#[repr(C)]
struct Msg { hwnd: Hwnd, message: u32, wparam: usize, lparam: isize, time: u32, pt: Point, lprivate: u32 }
#[repr(C)]
struct WndClassW {
    style: u32, lpfn_wnd_proc: Option<extern "system" fn(Hwnd, u32, usize, isize) -> isize>,
    cb_cls_extra: i32, cb_wnd_extra: i32, h_instance: Hinstance, h_icon: *mut core::ffi::c_void,
    h_cursor: *mut core::ffi::c_void, hbr_background: *mut core::ffi::c_void,
    lpsz_menu_name: *const u16, lpsz_class_name: *const u16,
}
#[repr(C)]
struct PaintStruct { hdc: Hdc, f_erase: i32, rc_paint: Rect, f_restore: i32, f_inc_update: i32, rgb_reserved: [u8; 32] }
#[repr(C)]
struct TrackMouseEvent { cb_size: u32, dw_flags: u32, hwnd_track: Hwnd, dw_hover_time: u32 }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const WndClassW) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: *mut core::ffi::c_void, inst: Hinstance, param: *mut core::ffi::c_void) -> Hwnd;
    fn DefWindowProcW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
    fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
    fn UpdateWindow(h: Hwnd) -> i32;
    fn GetMessageW(m: *mut Msg, h: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn BeginPaint(h: Hwnd, ps: *mut PaintStruct) -> Hdc;
    fn EndPaint(h: Hwnd, ps: *const PaintStruct) -> i32;
    fn InvalidateRect(h: Hwnd, r: *const Rect, erase: i32) -> i32;
    fn GetClientRect(h: Hwnd, r: *mut Rect) -> i32;
    fn DrawTextW(hdc: Hdc, text: *const u16, len: i32, r: *mut Rect, fmt: u32) -> i32;
    fn LoadCursorW(inst: Hinstance, name: *const u16) -> *mut core::ffi::c_void;
    fn LoadIconW(inst: Hinstance, name: *const u16) -> *mut core::ffi::c_void;
    fn SetCursor(c: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn TrackMouseEvent(e: *mut TrackMouseEvent) -> i32;
    fn SetWindowLongPtrW(h: Hwnd, idx: i32, v: isize) -> isize;
    fn GetWindowLongPtrW(h: Hwnd, idx: i32) -> isize;
    fn MessageBoxW(h: Hwnd, text: *const u16, caption: *const u16, kind: u32) -> i32;
    fn GetSystemMetrics(idx: i32) -> i32;
    fn AdjustWindowRectEx(r: *mut Rect, style: u32, menu: i32, ex: u32) -> i32;
    fn FillRect(hdc: Hdc, r: *const Rect, brush: *mut core::ffi::c_void) -> i32;
    fn SetTimer(h: Hwnd, id: usize, ms: u32, f: usize) -> usize;
    fn GetDpiForWindow(h: Hwnd) -> u32;
    fn GetDpiForSystem() -> u32;
    fn SystemParametersInfoW(a: u32, b: u32, c: *mut core::ffi::c_void, d: u32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> *mut core::ffi::c_void;
    fn CreatePen(style: i32, width: i32, color: u32) -> *mut core::ffi::c_void;
    fn SelectObject(hdc: Hdc, obj: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
    fn DeleteObject(obj: *mut core::ffi::c_void) -> i32;
    fn RoundRect(hdc: Hdc, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn Ellipse(hdc: Hdc, l: i32, t: i32, r: i32, b: i32) -> i32;
    fn Rectangle(hdc: Hdc, l: i32, t: i32, r: i32, b: i32) -> i32;
    fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> *mut core::ffi::c_void;
    fn CreateRectRgn(l: i32, t: i32, r: i32, b: i32) -> *mut core::ffi::c_void;
    fn SelectClipRgn(hdc: Hdc, rgn: *mut core::ffi::c_void) -> i32;
    fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    fn SetTextColor(hdc: Hdc, color: u32) -> u32;
    fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out_prec: u32, clip_prec: u32, quality: u32, pitch_family: u32, face: *const u16) -> *mut core::ffi::c_void;
    fn GetStockObject(idx: i32) -> *mut core::ffi::c_void;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn CreateCompatibleBitmap(hdc: Hdc, w: i32, h: i32) -> *mut core::ffi::c_void;
    fn BitBlt(dst: Hdc, x: i32, y: i32, w: i32, h: i32, src: Hdc, sx: i32, sy: i32, rop: u32) -> i32;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn Polygon(hdc: Hdc, pts: *const Point, n: i32) -> i32;
    fn Polyline(hdc: Hdc, pts: *const Point, n: i32) -> i32;
    fn MoveToEx(hdc: Hdc, x: i32, y: i32, old: *mut Point) -> i32;
    fn LineTo(hdc: Hdc, x: i32, y: i32) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    pub fn Sleep(ms: u32);
    fn GetSystemTime(st: *mut SystemTime);
    fn GetTickCount64() -> u64;
}
#[repr(C)]
struct SystemTime { year: u16, month: u16, dow: u16, day: u16, hour: u16, min: u16, sec: u16, ms: u16 }

pub fn wide(s: &str) -> Vec<u16> { OsStr::new(s).encode_wide().chain(Some(0)).collect() }
fn rgb(r: u8, g: u8, b: u8) -> u32 { (r as u32) | ((g as u32) << 8) | ((b as u32) << 16) }
fn lerp(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> u32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    rgb(f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

#[derive(Clone, Copy, PartialEq)]
pub enum BtnKind { Primary, Secondary, Danger, Ghost }
pub struct Button { pub id: usize, pub label: String, pub kind: BtnKind, pub rect: Rect }
pub struct Theme {
    pub bg_top: (u8, u8, u8), pub bg_bottom: (u8, u8, u8),
    pub accent_a: (u8, u8, u8), pub accent_b: (u8, u8, u8),
    pub card: (u8, u8, u8), pub variant: u8, // 0 coches, 1 blox
}
pub struct App {
    pub title: String, pub subtitle: String, pub features: Vec<String>,
    pub buttons: Vec<Button>, pub theme: Theme, pub footer: String,
    pub status: String, pub progress: i32, pub busy: bool,
    pub on_click: fn(&mut App, usize, Hwnd),
    pub selector_label: String, pub options: Vec<String>, pub option_data: Vec<String>,
    pub selected: usize, pub options_top: i32, pub info_line: String, pub data: String,
    hover: Option<usize>, pressed: Option<usize>, hwnd: Hwnd,
    pub base_w: i32, pub base_h: i32, start_ms: u64, hover_anim: [f32; 16], shown_progress: f32,
    scroll: i32, drag_scroll: Option<i32>, dpi: f32,
}
impl App {
    pub fn new(title: &str, subtitle: &str, features: Vec<String>, theme: Theme, footer: &str, on_click: fn(&mut App, usize, Hwnd)) -> Self {
        App { title: title.into(), subtitle: subtitle.into(), features, buttons: vec![], theme,
              footer: footer.into(), status: String::new(), progress: -1, busy: false,
              on_click, selector_label: String::new(), options: vec![], option_data: vec![],
              selected: 0, options_top: 0, info_line: String::new(), data: String::new(),
              hover: None, pressed: None, hwnd: null_mut(), base_w: 780, base_h: 800, start_ms: 0, hover_anim: [0.0; 16], shown_progress: 0.0, scroll: 0, drag_scroll: None, dpi: 1.0 }
    }
    pub fn add_button(&mut self, id: usize, label: &str, kind: BtnKind, x: i32, y: i32, w: i32, h: i32) {
        self.buttons.push(Button { id, label: label.into(), kind, rect: Rect { left: x, top: y, right: x + w, bottom: y + h } });
    }
    /// Actualiza estado + progreso y repinta al instante (sin consola).
    pub fn step(&mut self, status: &str, progress: i32) {
        self.status = status.into(); self.progress = progress;
        unsafe { InvalidateRect(self.hwnd, std::ptr::null(), 1); UpdateWindow(self.hwnd); Sleep(90); }
    }
    pub fn done(&mut self, status: &str) { self.busy = false; self.step(status, 100); }
    pub fn fail(&mut self, status: &str) { self.busy = false; self.progress = -1; self.step(status, -1); }
}

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_SETCURSOR: u32 = 0x0020;
const WM_TIMER: u32 = 0x0113;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_SIZE: u32 = 0x0005;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_KEYDOWN: u32 = 0x0100;
const GWLP_USERDATA: i32 = -21;

fn font(px: i32, weight: i32) -> *mut core::ffi::c_void {
    unsafe { CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr()) }
}
fn text(hdc: Hdc, s: &str, mut r: Rect, px: i32, weight: i32, color: u32, fmt: u32) {
    unsafe {
        let f = font(px, weight);
        let old = SelectObject(hdc, f);
        SetBkMode(hdc, 1); SetTextColor(hdc, color);
        let w = wide(s);
        DrawTextW(hdc, w.as_ptr(), -1, &mut r, fmt | 0x0800); // DT_NOPREFIX
        SelectObject(hdc, old); DeleteObject(f);
    }
}
fn fill_round(hdc: Hdc, r: Rect, rad: i32, color: u32, border: Option<u32>) {
    unsafe {
        let brush = CreateSolidBrush(color);
        let pen = match border { Some(c) => CreatePen(0, 1, c), None => CreatePen(5, 0, 0) };
        let ob = SelectObject(hdc, brush); let op = SelectObject(hdc, pen);
        RoundRect(hdc, r.left, r.top, r.right, r.bottom, rad * 2, rad * 2);
        SelectObject(hdc, ob); SelectObject(hdc, op);
        DeleteObject(brush); DeleteObject(pen);
    }
}
fn gradient_round(hdc: Hdc, r: Rect, rad: i32, a: (u8, u8, u8), b: (u8, u8, u8)) {
    unsafe {
        let rgn = CreateRoundRectRgn(r.left, r.top, r.right, r.bottom, rad * 2, rad * 2);
        SelectClipRgn(hdc, rgn);
        let h = (r.bottom - r.top).max(1);
        for i in 0..h {
            let brush = CreateSolidBrush(lerp(a, b, i as f32 / h as f32));
            let ob = SelectObject(hdc, brush);
            let pen = CreatePen(5, 0, 0); let op = SelectObject(hdc, pen);
            Rectangle(hdc, r.left, r.top + i, r.right, r.top + i + 1);
            SelectObject(hdc, ob); SelectObject(hdc, op);
            DeleteObject(brush); DeleteObject(pen);
        }
        SelectClipRgn(hdc, null_mut()); DeleteObject(rgn);
    }
}
fn circle(hdc: Hdc, cx: i32, cy: i32, rad: i32, color: u32) {
    unsafe {
        let brush = CreateSolidBrush(color); let pen = CreatePen(5, 0, 0);
        let ob = SelectObject(hdc, brush); let op = SelectObject(hdc, pen);
        Ellipse(hdc, cx - rad, cy - rad, cx + rad, cy + rad);
        SelectObject(hdc, ob); SelectObject(hdc, op);
        DeleteObject(brush); DeleteObject(pen);
    }
}


fn fill_rect(hdc: Hdc, r: Rect, color: u32) {
    unsafe { let b = CreateSolidBrush(color); FillRect(hdc, &r, b); DeleteObject(b); }
}
fn line(hdc: Hdc, x1: i32, y1: i32, x2: i32, y2: i32, color: u32, width: i32) {
    unsafe { let pen = CreatePen(0, width, color); let op = SelectObject(hdc, pen);
        MoveToEx(hdc, x1, y1, null_mut()); LineTo(hdc, x2, y2);
        SelectObject(hdc, op); DeleteObject(pen); }
}
fn poly(hdc: Hdc, pts: &[(i32,i32)], fill: Option<u32>, border: Option<u32>, width: i32) {
    unsafe { let v: Vec<Point> = pts.iter().map(|&(x,y)| Point{x,y}).collect();
        let brush = CreateSolidBrush(fill.unwrap_or(0)); let pen = match border { Some(c)=>CreatePen(0,width,c), None=>CreatePen(5,0,0) };
        let ob = SelectObject(hdc, if fill.is_some() { brush } else { GetStockObject(5) }); let op = SelectObject(hdc, pen);
        Polygon(hdc, v.as_ptr(), v.len() as i32);
        SelectObject(hdc, ob); SelectObject(hdc, op); DeleteObject(brush); DeleteObject(pen); }
}
fn blend(c: (u8,u8,u8), bg: (u8,u8,u8), t: f32) -> u32 { lerp(bg, c, t.clamp(0.0,1.0)) }
fn ease(t: f32) -> f32 { let t=t.clamp(0.0,1.0); 1.0-(1.0-t).powi(3) }
// Animación estilo Apple: entrada suave escalonada (fade + subida) con
// easing largo tipo cubic-bezier(.22,1,.36,1), sin adornos.
fn apple_ease(t: f32) -> f32 { let t=t.clamp(0.0,1.0); 1.0-(1.0-t).powi(4) }
fn entrance(app: &App, delay_ms: u64) -> (f32, i32) {
    let now = unsafe { GetTickCount64() };
    let el = now.saturating_sub(app.start_ms) as f32;
    let t = apple_ease(((el - delay_ms as f32) / 700.0).clamp(0.0, 1.0));
    (t, ((1.0 - t) * 18.0).round() as i32)
}
fn fade(c: (u8,u8,u8), a: f32) -> u32 { blend(c, (0,0,0), a) }
fn shift(r: Rect, dy: i32) -> Rect { Rect{top:r.top+dy, bottom:r.bottom+dy, ..r} }


// Layout a prueba de pantallas bajas: cabecera fija arriba, botón principal
// + estado + pie fijos abajo, y todo lo demás (lista, selector, botones
// secundarios) en una zona central con scroll. Nada se corta ni se solapa
// aunque haya 8 destinos o 6 botones y la ventana sea pequeña.
pub struct Layout { s: f32, x: i32, w: i32, header_h: i32, viewport_top: i32, viewport_bottom: i32,
    features_top: i32, feature_row: i32, feature_cols: usize,
    selector_top: i32, options: Vec<Rect>, info_y: i32, buttons: Vec<Rect>,
    primary: Rect, status_top: i32, content_h: i32, max_scroll: i32, scroll: i32, thumb: Option<Rect> }
fn layout(app: &App, w: i32, h: i32) -> Layout {
    // Escala por ancho (legible siempre); el alto lo resuelve el scroll.
    let s = (w as f32 / app.base_w as f32).clamp(0.72, 1.15);
    let sc = |v: f32| (v * s).round() as i32;
    let margin = ((w as f32 * 0.055) as i32).clamp(16, 56);
    let cw = (w - margin * 2).min(1040);
    let x = (w - cw) / 2;
    // Cabecera: título + subtítulo (líneas según ancho) + regla.
    let chars_per_line = ((cw as f32 / (sc(14.0) as f32 * 0.52)) as i32).max(20);
    let sub_lines = app.subtitle.split(char::from(10)).map(|l| ((l.chars().count() as i32 + chars_per_line - 1) / chars_per_line).max(1)).sum::<i32>();
    let header_h = sc(30.0) + sc(38.0) + sub_lines * sc(19.0) + sc(18.0);
    // Barra inferior fija: estado (2 líneas) + botón principal + progreso + pie.
    let bottom_h = sc(40.0) + sc(52.0) + sc(10.0) + sc(30.0);
    let viewport_top = header_h;
    let viewport_bottom = (h - bottom_h).max(viewport_top + sc(90.0));
    let status_top = viewport_bottom + sc(6.0);
    let primary = Rect{left:x, top:status_top + sc(40.0), right:x+cw, bottom:status_top + sc(40.0) + sc(52.0)};
    // Contenido desplazable (coordenadas de contenido, 0 = inicio).
    let features_top = sc(10.0);
    let cols = if cw > 700 { 2 } else { 1 };
    let rows = (app.features.len() + cols - 1) / cols.max(1);
    let feature_row = sc(32.0);
    let selector_top = features_top + rows as i32 * feature_row + sc(40.0);
    let oh = sc(40.0); let gap = sc(6.0);
    let mut options = vec![];
    for i in 0..app.options.len() { let top = selector_top + i as i32 * (oh + gap);
        options.push(Rect{left:x, top, right:x+cw, bottom:top+oh}); }
    let info_y = selector_top + app.options.len() as i32 * (oh + gap) + sc(8.0);
    let mut by = info_y + sc(34.0);
    let mut buttons = vec![];
    for (i, btn) in app.buttons.iter().enumerate() {
        if i == 0 { buttons.push(primary); continue; } // el principal va fijo abajo
        let bh = sc(match btn.kind { BtnKind::Ghost => 34.0, _ => 44.0 });
        let (bx, bw) = if btn.kind == BtnKind::Ghost { (x + cw/2 - sc(150.0).min(cw/2), sc(300.0).min(cw)) } else { (x, cw) };
        buttons.push(Rect{left:bx, top:by, right:bx+bw, bottom:by+bh});
        by += bh + sc(10.0);
    }
    let content_h = by + sc(14.0);
    let viewport_h = (viewport_bottom - viewport_top).max(1);
    let max_scroll = (content_h - viewport_h).max(0);
    let scroll = app.scroll.clamp(0, max_scroll);
    let thumb = if max_scroll > 0 {
        let track_h = viewport_h - sc(16.0);
        let th = ((track_h as f32 * viewport_h as f32 / content_h as f32) as i32).max(sc(36.0)).min(track_h);
        let ty = viewport_top + sc(8.0) + ((track_h - th) as f32 * scroll as f32 / max_scroll as f32) as i32;
        Some(Rect{left:w - sc(12.0), top:ty, right:w - sc(6.0), bottom:ty + th})
    } else { None };
    Layout { s, x, w: cw, header_h, viewport_top, viewport_bottom, features_top, feature_row,
        feature_cols: cols, selector_top, options, info_y, buttons, primary, status_top,
        content_h, max_scroll, scroll, thumb }
}




// Diseño sobrio OLED con animaciones estilo Apple y scroll central:
// cabecera y botón principal siempre visibles, nada cortado.
fn paint(app: &App, hwnd: Hwnd) {
    unsafe {
        let mut ps: PaintStruct = std::mem::zeroed();
        let screen = BeginPaint(hwnd, &mut ps);
        let mut client = Rect::default(); GetClientRect(hwnd, &mut client);
        let (w, h) = (client.right.max(1), client.bottom.max(1));
        let mem = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old_bmp = SelectObject(mem, bmp);
        let hdc = mem;
        fill_rect(hdc, client, rgb(0,0,0));
        let lay = layout(app, w, h);
        let s = lay.s; let sc = |v: f32| (v*s).round() as i32;
        let (x, cw) = (lay.x, lay.w);
        let a = app.theme.accent_a;
        let ac = rgb(a.0,a.1,a.2);
        let line_c = rgb(38,38,38);
        let dy = lay.viewport_top - lay.scroll; // contenido -> pantalla

        // Cabecera fija.
        let (a0, d0) = entrance(app, 0);
        let (a1, d1) = entrance(app, 90);
        text(hdc, &app.title, shift(Rect{left:x,top:sc(26.0),right:x+cw,bottom:sc(64.0)}, d0), sc(28.0).max(20), 700, fade((237,237,237), a0), 0x0020|0x8000);
        text(hdc, &app.subtitle, shift(Rect{left:x,top:sc(68.0),right:x+cw,bottom:lay.header_h-sc(14.0)}, d1), sc(14.0).max(11), 400, fade((150,150,150), a1), 0x0010);
        let (a_line, _) = entrance(app, 160);
        let lw = (cw as f32 * a_line) as i32;
        if lw > 0 { line(hdc, x, lay.header_h-sc(8.0), x+lw, lay.header_h-sc(8.0), line_c, 1); }

        // Zona central con scroll, recortada para que nunca pise la barra inferior.
        let clip = CreateRectRgn(0, lay.viewport_top, w, lay.viewport_bottom);
        SelectClipRgn(hdc, clip);
        for (i, f) in app.features.iter().enumerate() {
            let col = i % lay.feature_cols; let row = i / lay.feature_cols;
            let fw = cw / lay.feature_cols as i32;
            let fx = x + col as i32 * fw; let fy = lay.features_top + row as i32 * lay.feature_row + dy;
            if fy + lay.feature_row < lay.viewport_top || fy > lay.viewport_bottom { continue; }
            let (fa, fd) = entrance(app, 220 + i as u64 * 70);
            text(hdc, "—", shift(Rect{left:fx,top:fy,right:fx+sc(20.0),bottom:fy+sc(22.0)}, fd), sc(13.0).max(10), 400, fade((150,150,150), fa), 0);
            text(hdc, f, shift(Rect{left:fx+sc(22.0),top:fy,right:fx+fw-sc(12.0),bottom:fy+lay.feature_row}, fd), sc(13.5).max(11), 400, fade((205,205,205), fa), 0x0010);
        }
        let (sa, sd) = entrance(app, 520);
        text(hdc, &app.selector_label, shift(Rect{left:x,top:lay.selector_top-sc(30.0)+dy,right:x+cw,bottom:lay.selector_top-sc(8.0)+dy}, sd), sc(14.0).max(12), 700, fade((237,237,237), sa), 0x0020|0x8000);
        for (i, opt) in app.options.iter().enumerate() {
            let (oa, od) = entrance(app, 580 + i as u64 * 70);
            let r = shift(shift(lay.options[i], dy), od);
            if r.bottom < lay.viewport_top || r.top > lay.viewport_bottom { continue; }
            let hov = app.hover_anim.get(8+i).copied().unwrap_or(0.0);
            let sel = app.selected == i;
            let bg = blend((24,24,24),(0,0,0), (if sel {1.0} else {hov}) * oa);
            fill_round(hdc, r, sc(6.0), bg, Some(fade(if sel {(90,90,90)} else {(38,38,38)}, oa)));
            circle(hdc, r.left+sc(20.0), (r.top+r.bottom)/2, sc(7.0), rgb(0,0,0));
            unsafe { let pen = CreatePen(0,1, if sel {ac} else {rgb(90,90,90)}); let op = SelectObject(hdc, pen);
                let br = GetStockObject(5); let ob = SelectObject(hdc, br);
                Ellipse(hdc, r.left+sc(13.0), (r.top+r.bottom)/2-sc(7.0), r.left+sc(27.0), (r.top+r.bottom)/2+sc(7.0));
                SelectObject(hdc, op); SelectObject(hdc, ob); DeleteObject(pen); }
            if sel { let rr = (sc(3.0) as f32 * (0.6 + 0.4*oa)).round() as i32; circle(hdc, r.left+sc(20.0), (r.top+r.bottom)/2, rr.max(1), fade(a, oa)); }
            text(hdc, opt, Rect{left:r.left+sc(38.0),top:r.top,right:r.right-sc(10.0),bottom:r.bottom}, sc(13.5).max(11), if sel {600} else {400}, fade((237,237,237), oa), 0x0004|0x0020|0x8000);
        }
        if !app.info_line.is_empty() {
            let (ia, idy) = entrance(app, 900);
            text(hdc, &app.info_line, shift(Rect{left:x,top:lay.info_y+dy,right:x+cw,bottom:lay.info_y+sc(24.0)+dy}, idy), sc(12.0).max(10), 400, fade((150,150,150), ia), 0x0020|0x8000);
        }
        // Botones secundarios (con scroll).
        for (i, btn) in app.buttons.iter().enumerate().skip(1) {
            let hov = app.hover_anim.get(i).copied().unwrap_or(0.0);
            let (ba, bd) = entrance(app, 980 + i as u64 * 80);
            let mut r = shift(shift(lay.buttons[i], dy), bd);
            if r.bottom < lay.viewport_top || r.top > lay.viewport_bottom { continue; }
            let grow = (hov * sc(2.0) as f32).round() as i32;
            r.left -= grow; r.right += grow; r.top -= grow/2; r.bottom += grow/2;
            if app.pressed == Some(btn.id) { r.top += 1; r.bottom += 1; }
            match btn.kind {
                BtnKind::Primary | BtnKind::Secondary => {
                    fill_round(hdc, r, sc(6.0), blend((24,24,24),(0,0,0),hov*ba), Some(fade((56,56,56), ba)));
                    text(hdc, &btn.label, r, sc(14.0).max(11), 400, fade((237,237,237), ba), 0x0001|0x0004|0x0020|0x8000);
                }
                BtnKind::Danger => {
                    fill_round(hdc, r, sc(6.0), blend((36,14,14),(0,0,0),hov*ba), Some(fade((90,40,40), ba)));
                    text(hdc, &btn.label, r, sc(14.0).max(11), 400, fade((240,170,170), ba), 0x0001|0x0004|0x0020|0x8000);
                }
                BtnKind::Ghost => {
                    text(hdc, &btn.label, r, sc(13.5).max(11), 400, blend((255,255,255),(150,150,150),hov), 0x0001|0x0004|0x0020|0x8000);
                }
            }
        }
        SelectClipRgn(hdc, null_mut()); DeleteObject(clip);

        // Barra de scroll fina (solo si hace falta).
        if let Some(t) = lay.thumb {
            fill_round(hdc, Rect{left:t.left,top:lay.viewport_top+sc(8.0),right:t.right,bottom:lay.viewport_bottom-sc(8.0)}, sc(3.0), rgb(26,26,26), None);
            fill_round(hdc, t, sc(3.0), rgb(110,110,110), None);
        }

        // Barra inferior fija: estado, botón principal, progreso y pie.
        fill_rect(hdc, Rect{left:0,top:lay.viewport_bottom,right:w,bottom:h}, rgb(0,0,0));
        line(hdc, x, lay.viewport_bottom, x+cw, lay.viewport_bottom, line_c, 1);
        if !app.status.is_empty() {
            text(hdc, &app.status, Rect{left:x,top:lay.status_top,right:x+cw,bottom:lay.primary.top-sc(4.0)}, sc(13.0).max(11), 400, rgb(190,220,195), 0x0001|0x0010|0x8000);
        }
        if let Some(btn) = app.buttons.first() {
            let hov = app.hover_anim.get(0).copied().unwrap_or(0.0);
            let (ba, _) = entrance(app, 980);
            let mut r = lay.primary;
            let grow = (hov * sc(2.0) as f32).round() as i32;
            r.left -= grow; r.right += grow; r.top -= grow/2; r.bottom += grow/2;
            if app.pressed == Some(btn.id) { r.top += 1; r.bottom += 1; }
            fill_round(hdc, r, sc(6.0), fade((255,255,255), ba * (0.85 + 0.15*hov)), None);
            text(hdc, &btn.label, r, sc(15.0).max(12), 700, rgb(0,0,0), 0x0001|0x0004|0x0020|0x8000);
        }
        if app.progress >= 0 {
            let bar = Rect{left:x,top:lay.primary.bottom+sc(8.0),right:x+cw,bottom:lay.primary.bottom+sc(12.0)};
            fill_rect(hdc, bar, rgb(30,30,30));
            let fw = ((bar.right-bar.left) as f32 * app.shown_progress.clamp(0.0,100.0)/100.0) as i32;
            if fw > 0 { fill_rect(hdc, Rect{right:bar.left+fw,..bar}, ac); }
        }
        text(hdc, &app.footer, Rect{left:x,top:h-sc(28.0),right:x+cw,bottom:h-sc(6.0)}, sc(11.5).max(9), 400, rgb(120,120,120), 0x0001|0x0020|0x8000);
        BitBlt(screen, 0, 0, w, h, mem, 0, 0, 0x00CC0020);
        SelectObject(mem, old_bmp); DeleteObject(bmp); DeleteDC(mem);
        EndPaint(hwnd, &ps);
    }
}
fn light(c: (u8, u8, u8)) -> (u8, u8, u8) {
    let f = |x: u8| (x as u16 + 34).min(255) as u8; (f(c.0), f(c.1), f(c.2))
}

fn hit(app: &App, hwnd: Hwnd, x: i32, y: i32) -> Option<usize> {
    unsafe { let mut c = Rect::default(); GetClientRect(hwnd, &mut c);
        let lay = layout(app, c.right, c.bottom);
        if let Some(btn) = app.buttons.first() {
            let r = lay.primary;
            if x >= r.left && x < r.right && y >= r.top && y < r.bottom { return Some(btn.id); }
        }
        if y < lay.viewport_top || y >= lay.viewport_bottom { return None; }
        let cy = y - lay.viewport_top + lay.scroll;
        for (i, r) in lay.buttons.iter().enumerate().skip(1) {
            if x >= r.left && x < r.right && cy >= r.top && cy < r.bottom { return Some(app.buttons[i].id); } }
        for (i, r) in lay.options.iter().enumerate() {
            if x >= r.left && x < r.right && cy >= r.top && cy < r.bottom { return Some(1000 + i); } }
        None }
}
fn clamp_scroll(app: &mut App, hwnd: Hwnd) {
    unsafe { let mut c = Rect::default(); GetClientRect(hwnd, &mut c);
        app.scroll = app.scroll.clamp(0, layout(app, c.right, c.bottom).max_scroll); }
}

extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
        if ptr.is_null() { return DefWindowProcW(hwnd, msg, wparam, lparam); }
        let app = &mut *ptr;
        match msg {
            WM_PAINT => { paint(app, hwnd); 0 }
            WM_SIZE => { InvalidateRect(hwnd, std::ptr::null(), 0); 0 }
            WM_GETMINMAXINFO => { // mínimo usable en pantallas pequeñas
                let info = lparam as *mut [i32; 10];
                (*info)[6] = (520.0 * app.dpi) as i32; (*info)[7] = (560.0 * app.dpi) as i32; 0 }
            WM_MOUSEWHEEL => {
                let delta = ((wparam >> 16) & 0xFFFF) as i16 as i32;
                app.scroll -= delta / 120 * 56;
                clamp_scroll(app, hwnd);
                InvalidateRect(hwnd, std::ptr::null(), 0); 0 }
            WM_KEYDOWN => {
                let page = { let mut c = Rect::default(); GetClientRect(hwnd, &mut c);
                    let l = layout(app, c.right, c.bottom); (l.viewport_bottom - l.viewport_top - 40).max(80) };
                match wparam as u32 {
                    0x26 => app.scroll -= 48,          // flecha arriba
                    0x28 => app.scroll += 48,          // flecha abajo
                    0x21 => app.scroll -= page,        // RePág
                    0x22 => app.scroll += page,        // AvPág
                    0x24 => app.scroll = 0,            // Inicio
                    0x23 => app.scroll = i32::MAX / 2, // Fin
                    _ => return DefWindowProcW(hwnd, msg, wparam, lparam),
                }
                clamp_scroll(app, hwnd);
                InvalidateRect(hwnd, std::ptr::null(), 0); 0 }
            WM_TIMER => {
                let mut dirty = true; // animaciones suaves a ~30 fps
                for i in 0..16 {
                    let target = match app.hover { Some(id) if id < 1000 && app.buttons.get(i).map(|b| b.id) == Some(id) => 1.0,
                        Some(id) if id >= 1000 && i == 8 + (id - 1000) => 1.0, _ => 0.0 };
                    app.hover_anim[i] += (target - app.hover_anim[i]) * 0.16;
                }
                let goal = app.progress.max(0) as f32;
                app.shown_progress += (goal - app.shown_progress) * 0.10;
                if (goal - app.shown_progress).abs() < 0.4 { app.shown_progress = goal; }
                if dirty { InvalidateRect(hwnd, std::ptr::null(), 0); }
                0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            WM_MOUSEMOVE => {
                let (x, y) = ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32);
                if let Some(grab) = app.drag_scroll {
                    let mut c = Rect::default(); GetClientRect(hwnd, &mut c);
                    let l = layout(app, c.right, c.bottom);
                    if let Some(t) = l.thumb {
                        let track = (l.viewport_bottom - l.viewport_top - 16).max(1);
                        let span = (track - (t.bottom - t.top)).max(1);
                        app.scroll = ((y - grab - l.viewport_top - 8) as f32 / span as f32 * l.max_scroll as f32) as i32;
                        clamp_scroll(app, hwnd);
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                    }
                    return 0;
                }
                let hov = if app.busy { None } else { hit(app, hwnd, x, y) };
                if hov != app.hover {
                    app.hover = hov;
                    let mut tme = TrackMouseEvent { cb_size: std::mem::size_of::<TrackMouseEvent>() as u32, dw_flags: 2, hwnd_track: hwnd, dw_hover_time: 0 };
                    TrackMouseEvent(&mut tme);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                0
            }
            WM_MOUSELEAVE => { app.hover = None; app.pressed = None; app.drag_scroll = None; InvalidateRect(hwnd, std::ptr::null(), 0); 0 }
            WM_SETCURSOR => {
                if app.hover.is_some() { SetCursor(LoadCursorW(null_mut(), 32649 as *const u16)); return 1; }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_LBUTTONDOWN => {
                let (x, y) = ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32);
                // ¿Barra de scroll? Arrastrarla o saltar a ese punto.
                let mut c = Rect::default(); GetClientRect(hwnd, &mut c);
                let l = layout(app, c.right, c.bottom);
                if let Some(t) = l.thumb {
                    if x >= t.left - 6 && y >= l.viewport_top && y < l.viewport_bottom {
                        if y >= t.top && y < t.bottom { app.drag_scroll = Some(y - t.top); }
                        else {
                            app.scroll += if y < t.top { -(l.viewport_bottom - l.viewport_top - 40) } else { l.viewport_bottom - l.viewport_top - 40 };
                            clamp_scroll(app, hwnd);
                        }
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                        return 0;
                    }
                }
                if !app.busy { app.pressed = hit(app, hwnd, x, y); InvalidateRect(hwnd, std::ptr::null(), 0); }
                0
            }
            WM_LBUTTONUP => {
                if app.drag_scroll.take().is_some() { InvalidateRect(hwnd, std::ptr::null(), 0); return 0; }
                let (x, y) = ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32);
                let clicked = if app.busy { None } else { hit(app, hwnd, x, y) };
                let was = app.pressed.take();
                InvalidateRect(hwnd, std::ptr::null(), 0);
                if let (Some(id), Some(p)) = (clicked, was) {
                    if id == p { if id >= 1000 { app.selected = id - 1000; } let cb = app.on_click; cb(app, id, hwnd); InvalidateRect(hwnd, std::ptr::null(), 1); }
                }
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

pub fn run(mut app: App, window_title: &str, width: i32, height: i32) {
    app.base_w = width; app.base_h = height;
    unsafe {
        let inst = GetModuleHandleW(std::ptr::null());
        let class = wide("MoonInstallerWindow");
        let wc = WndClassW {
            style: 0x0003, lpfn_wnd_proc: Some(wnd_proc), cb_cls_extra: 0, cb_wnd_extra: 0,
            h_instance: inst, h_icon: LoadIconW(inst, 1 as *const u16),
            h_cursor: LoadCursorW(null_mut(), 32512 as *const u16),
            hbr_background: null_mut(), lpsz_menu_name: std::ptr::null(), lpsz_class_name: class.as_ptr(),
        };
        RegisterClassW(&wc);
        let style: u32 = 0x00CF0000; // redimensionable + maximizar
        app.dpi = (GetDpiForSystem() as f32 / 96.0).clamp(1.0, 2.5);
        let mut r = Rect { left: 0, top: 0, right: (width as f32 * app.dpi) as i32, bottom: (height as f32 * app.dpi) as i32 };
        AdjustWindowRectEx(&mut r, style, 0, 0);
        // Encaja en el área útil (sin barra de tareas) en cualquier pantalla/DPI
        let mut work = Rect::default();
        SystemParametersInfoW(0x0030, 0, &mut work as *mut Rect as *mut core::ffi::c_void, 0); // SPI_GETWORKAREA
        if work.right <= work.left { work = Rect{left:0,top:0,right:GetSystemMetrics(0),bottom:GetSystemMetrics(1)}; }
        // Nunca más grande que el área útil (sin barra de tareas): ancho y
        // alto se recortan por separado y el scroll absorbe lo que falte.
        let avail_w = ((work.right - work.left) as f32 * 0.96) as i32;
        let avail_h = ((work.bottom - work.top) as f32 * 0.96) as i32;
        let ww = (r.right - r.left).min(avail_w);
        let hh = (r.bottom - r.top).min(avail_h);
        let x = work.left + ((work.right - work.left) - ww) / 2;
        let y = work.top + ((work.bottom - work.top) - hh) / 2;
        let hwnd = CreateWindowExW(0, class.as_ptr(), wide(window_title).as_ptr(), style, x, y, ww, hh, null_mut(), null_mut(), inst, null_mut());
        app.hwnd = hwnd; app.start_ms = GetTickCount64(); SetTimer(hwnd, 1, 16, 0);
        let boxed = Box::into_raw(Box::new(app));
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, boxed as isize);
        ShowWindow(hwnd, 5); UpdateWindow(hwnd);
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg); DispatchMessageW(&msg);
        }
        drop(Box::from_raw(boxed));
    }
}

pub fn confirm(hwnd: Hwnd, text: &str, caption: &str) -> bool {
    unsafe { MessageBoxW(hwnd, wide(text).as_ptr(), wide(caption).as_ptr(), 0x00000004 | 0x00000030) == 6 }
}
pub fn now_iso() -> String {
    unsafe {
        let mut st: SystemTime = std::mem::zeroed(); GetSystemTime(&mut st);
        format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.000Z", st.year, st.month, st.day, st.hour, st.min, st.sec)
    }
}

// ---------- Carpetas conocidas y utilidades ----------
#[repr(C)]
struct Guid { d1: u32, d2: u16, d3: u16, d4: [u8; 8] }
#[link(name = "shell32")]
extern "system" {
    fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: *mut core::ffi::c_void, out: *mut *mut u16) -> i32;
    fn ShellExecuteW(hwnd: Hwnd, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> *mut core::ffi::c_void;
}
#[link(name = "ole32")]
extern "system" { fn CoTaskMemFree(p: *mut core::ffi::c_void); }

fn known_folder(g: Guid) -> Option<PathBuf> {
    unsafe {
        let mut p: *mut u16 = null_mut();
        if SHGetKnownFolderPath(&g, 0, null_mut(), &mut p) != 0 || p.is_null() { return None; }
        let mut len = 0; while *p.add(len) != 0 { len += 1; }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
        CoTaskMemFree(p as *mut core::ffi::c_void);
        Some(PathBuf::from(s))
    }
}
pub fn roaming() -> PathBuf { known_folder(Guid{d1:0x3EB685DB,d2:0x65F9,d3:0x4CF6,d4:[0xA9,0x1C,0x33,0xEF,0x62,0xB5,0x5F,0x95]}).unwrap_or_else(|| PathBuf::from(std::env::var("APPDATA").unwrap_or_default())) }
pub fn local_appdata() -> PathBuf { known_folder(Guid{d1:0xF1B32785,d2:0x6FBA,d3:0x4FCF,d4:[0x9D,0x55,0x7B,0x8E,0x7F,0x15,0x70,0x91]}).unwrap_or_else(|| PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default())) }
pub fn desktop() -> PathBuf { known_folder(Guid{d1:0xB4BFCC3A,d2:0xDB2C,d3:0x424C,d4:[0xB3,0x37,0x7F,0xE9,0x9A,0x87,0xC6,0x41]}).unwrap_or_else(|| PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Desktop")) }
pub fn start_menu_programs() -> PathBuf { known_folder(Guid{d1:0xA77F5D77,d2:0x2E2B,d3:0x44C3,d4:[0xA6,0xA2,0xAB,0xA6,0x01,0x05,0x4A,0x51]}).unwrap_or_else(|| roaming().join("Microsoft\\Windows\\Start Menu\\Programs")) }

pub fn open_path(path: &std::path::Path) {
    unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(&path.to_string_lossy()).as_ptr(), std::ptr::null(), std::ptr::null(), 5); }
}
pub fn open_url(url: &str) {
    unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(url).as_ptr(), std::ptr::null(), std::ptr::null(), 5); }
}

/// Crea un acceso directo .lnk con COM (IShellLinkW), sin PowerShell ni cmd.
pub fn create_shortcut(link: &std::path::Path, target: &std::path::Path, description: &str) -> bool {
    #[repr(C)]
    struct ShellLinkVtbl {
        query_interface: usize, add_ref: usize, release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        get_path: usize, get_id_list: usize, set_id_list: usize, get_description: usize,
        set_description: unsafe extern "system" fn(*mut core::ffi::c_void, *const u16) -> i32,
        get_working_dir: usize,
        set_working_dir: unsafe extern "system" fn(*mut core::ffi::c_void, *const u16) -> i32,
        get_arguments: usize, set_arguments: usize, get_hotkey: usize, set_hotkey: usize,
        get_show_cmd: usize, set_show_cmd: usize, get_icon_location: usize, set_icon_location: usize,
        set_relative_path: usize, resolve: usize,
        set_path: unsafe extern "system" fn(*mut core::ffi::c_void, *const u16) -> i32,
    }
    #[repr(C)]
    struct PersistFileVtbl {
        query_interface: unsafe extern "system" fn(*mut core::ffi::c_void, *const Guid, *mut *mut core::ffi::c_void) -> i32,
        add_ref: usize, release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
        get_class_id: usize, is_dirty: usize, load: usize,
        save: unsafe extern "system" fn(*mut core::ffi::c_void, *const u16, i32) -> i32,
    }
    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *mut core::ffi::c_void, coinit: u32) -> i32;
        fn CoCreateInstance(clsid: *const Guid, outer: *mut core::ffi::c_void, ctx: u32, iid: *const Guid, out: *mut *mut core::ffi::c_void) -> i32;
        fn CoUninitialize();
    }
    unsafe {
        CoInitializeEx(null_mut(), 2);
        let clsid = Guid{d1:0x00021401,d2:0x0000,d3:0x0000,d4:[0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46]};
        let iid_link = Guid{d1:0x000214F9,d2:0x0000,d3:0x0000,d4:[0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46]};
        let iid_persist = Guid{d1:0x0000010B,d2:0x0000,d3:0x0000,d4:[0xC0,0x00,0x00,0x00,0x00,0x00,0x00,0x46]};
        let mut obj: *mut core::ffi::c_void = null_mut();
        if CoCreateInstance(&clsid, null_mut(), 1, &iid_link, &mut obj) != 0 || obj.is_null() { CoUninitialize(); return false; }
        let vtbl = *(obj as *const *const ShellLinkVtbl);
        ((*vtbl).set_path)(obj, wide(&target.to_string_lossy()).as_ptr());
        if let Some(dir) = target.parent() { ((*vtbl).set_working_dir)(obj, wide(&dir.to_string_lossy()).as_ptr()); }
        ((*vtbl).set_description)(obj, wide(description).as_ptr());
        let mut pf: *mut core::ffi::c_void = null_mut();
        // QueryInterface está en la vtable de IUnknown (primera entrada)
        let qi: unsafe extern "system" fn(*mut core::ffi::c_void, *const Guid, *mut *mut core::ffi::c_void) -> i32 =
            std::mem::transmute((*vtbl).query_interface);
        let mut ok = false;
        if qi(obj, &iid_persist, &mut pf) == 0 && !pf.is_null() {
            let pvtbl = *(pf as *const *const PersistFileVtbl);
            ok = ((*pvtbl).save)(pf, wide(&link.to_string_lossy()).as_ptr(), 1) == 0;
            ((*pvtbl).release)(pf);
        }
        ((*vtbl).release)(obj);
        CoUninitialize();
        ok
    }
}


// ---------- Selector de carpeta nativo ----------
#[repr(C)]
struct BrowseInfoW {
    hwnd_owner: Hwnd, pidl_root: *mut core::ffi::c_void, display_name: *mut u16,
    title: *const u16, flags: u32, callback: usize, lparam: isize, image: i32,
}
#[link(name = "shell32")]
extern "system" {
    fn SHBrowseForFolderW(bi: *mut BrowseInfoW) -> *mut core::ffi::c_void;
    fn SHGetPathFromIDListW(pidl: *mut core::ffi::c_void, path: *mut u16) -> i32;
}
pub fn pick_folder(hwnd: Hwnd, title: &str) -> Option<PathBuf> {
    unsafe {
        let mut display = [0u16; 260];
        let title_w = wide(title);
        let mut bi = BrowseInfoW {
            hwnd_owner: hwnd, pidl_root: null_mut(), display_name: display.as_mut_ptr(),
            title: title_w.as_ptr(), flags: 0x00000001 | 0x00000040, // RETURNONLYFSDIRS | NEWDIALOGSTYLE
            callback: 0, lparam: 0, image: 0,
        };
        let pidl = SHBrowseForFolderW(&mut bi);
        if pidl.is_null() { return None; }
        let mut buf = [0u16; 32768];
        let ok = SHGetPathFromIDListW(pidl, buf.as_mut_ptr());
        CoTaskMemFree(pidl);
        if ok == 0 { return None; }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
    }
}
pub fn documents() -> PathBuf {
    known_folder(Guid{d1:0xFDD39AD0,d2:0x238F,d3:0x46AF,d4:[0xAD,0xB4,0x6C,0x85,0x48,0x03,0x69,0xC7]})
        .unwrap_or_else(|| PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Documents"))
}
pub fn user_home() -> PathBuf { PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()) }

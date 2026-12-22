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
}
impl App {
    pub fn new(title: &str, subtitle: &str, features: Vec<String>, theme: Theme, footer: &str, on_click: fn(&mut App, usize, Hwnd)) -> Self {
        App { title: title.into(), subtitle: subtitle.into(), features, buttons: vec![], theme,
              footer: footer.into(), status: String::new(), progress: -1, busy: false,
              on_click, selector_label: String::new(), options: vec![], option_data: vec![],
              selected: 0, options_top: 0, info_line: String::new(), data: String::new(),
              hover: None, pressed: None, hwnd: null_mut(), base_w: 780, base_h: 800, start_ms: 0, hover_anim: [0.0; 16], shown_progress: 0.0 }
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

pub struct Layout { s: f32, x: i32, w: i32, features_top: i32, feature_row: i32, feature_cols: usize,
    selector_top: i32, options: Vec<Rect>, info_y: i32, buttons: Vec<Rect> }
fn layout(app: &App, w: i32, h: i32) -> Layout {
    let s = ((w as f32 / app.base_w as f32).min(h as f32 / app.base_h as f32)).clamp(0.62, 1.28);
    let sc = |v: f32| (v * s).round() as i32;
    let margin = ((w as f32 * 0.055) as i32).clamp(18, 64);
    let cw = (w - margin * 2).min(1040);
    let x = (w - cw) / 2;
    let features_top = sc(172.0);
    let cols = if cw > 700 { 2 } else { 1 };
    let rows = (app.features.len() + cols - 1) / cols.max(1);
    let feature_row = sc(36.0);
    let selector_top = features_top + rows as i32 * feature_row + sc(34.0);
    let oh = sc(40.0); let gap = sc(6.0);
    let mut options = vec![];
    for i in 0..app.options.len() { let top = selector_top + i as i32 * (oh + gap);
        options.push(Rect{left:x, top, right:x+cw, bottom:top+oh}); }
    let info_y = selector_top + app.options.len() as i32 * (oh + gap) + sc(4.0);
    let mut by = info_y + sc(30.0);
    let mut buttons = vec![];
    for (i, _) in app.buttons.iter().enumerate() {
        let bh = sc(if i == 0 { 56.0 } else if i == 1 { 47.0 } else { 36.0 });
        let (bx, bw) = if i >= 2 { (x + cw/2 - sc(150.0), sc(300.0)) } else { (x, cw) };
        buttons.push(Rect{left:bx, top:by, right:bx+bw, bottom:by+bh});
        by += bh + sc(10.0);
    }
    Layout { s, x, w: cw, features_top, feature_row, feature_cols: cols, selector_top, options, info_y, buttons }
}

fn graphic(app: &App, hdc: Hdc, x: i32, y: i32, w: i32, h: i32, t: f32, now: u64) {
    let a = app.theme.accent_a; let b = app.theme.accent_b;
    let ac = rgb(a.0,a.1,a.2); let bc = rgb(b.0,b.1,b.2);
    // luna pequeña, identidad Moon, sin ocupar la cabecera
    let mx = x + w - 34; let my = y + 30;
    circle(hdc, mx, my, 17, rgb(255,240,198)); circle(hdc, mx+8, my-6, 15, rgb(0,0,0));
    if app.theme.variant == 0 {
        // carretera en perspectiva + silueta baja de hiperdeportivo (dibujo propio)
        let horizon = y + h - 58;
        for i in 0..7 { let yy = horizon + i*i*2; let off = ((now/28) as i32 + i*17) % 46;
            line(hdc, x+8, yy, x+w-8, yy, blend(a,(0,0,0),0.16), 1); let _=off; }
        line(hdc, x+26, y+h, x+w/2-26, horizon, blend(a,(0,0,0),0.55), 2);
        line(hdc, x+w-10, y+h, x+w/2+42, horizon, blend(b,(0,0,0),0.55), 2);
        let lift = ((now as f32/420.0).sin()*2.0) as i32;
        let cy = y + h - 66 + lift;
        let car = [(x+14,cy+34),(x+34,cy+18),(x+82,cy+10),(x+118,cy-16),(x+168,cy-18),(x+206,cy+8),(x+w-18,cy+20),(x+w-12,cy+36),(x+w-52,cy+38),(x+58,cy+38)];
        poly(hdc, &car, Some(rgb(12,10,24)), Some(ac), 2);
        line(hdc, x+118, cy-14, x+132, cy+12, bc, 2); line(hdc, x+166, cy-16, x+178, cy+12, bc, 2);
        for wx in [x+58, x+w-58] { circle(hdc, wx, cy+38, 17, rgb(5,5,10)); circle(hdc, wx, cy+38, 17, rgb(5,5,10));
            // llanta: aro con radios girando
            for k in 0..3 { let ang = now as f32/180.0 + k as f32*2.094;
                line(hdc, wx, cy+38, wx+(ang.cos()*12.0) as i32, cy+38+(ang.sin()*12.0) as i32, ac, 2); } }
        for i in 0..4 { let yy = cy - 4 + i*13; let len = 34 + ((now/16 + i as u64*23) % 44) as i32;
            line(hdc, x+2, yy, x+2+len, yy, blend(b,(0,0,0),0.75), 2); }
    } else {
        // bloques isométricos + gráfica FPS viva
        let bob = ((now as f32/520.0).sin()*4.0) as i32;
        let cube = |cx: i32, cy: i32, s: i32, c: (u8,u8,u8)| {
            poly(hdc, &[(cx,cy-s),(cx+s,cy-s/2),(cx,cy),(cx-s,cy-s/2)], Some(blend(c,(0,0,0),0.55)), Some(rgb(c.0,c.1,c.2)), 1);
            poly(hdc, &[(cx-s,cy-s/2),(cx,cy),(cx,cy+s),(cx-s,cy+s/2)], Some(blend(c,(0,0,0),0.28)), Some(rgb(c.0,c.1,c.2)), 1);
            poly(hdc, &[(cx+s,cy-s/2),(cx,cy),(cx,cy+s),(cx+s,cy+s/2)], Some(blend(c,(0,0,0),0.40)), Some(rgb(c.0,c.1,c.2)), 1);
        };
        cube(x+62, y+76+bob, 42, a); cube(x+132, y+52-bob, 30, b); cube(x+178, y+92+bob/2, 24, a);
        let gy = y + h - 18;
        line(hdc, x+8, gy, x+w-8, gy, rgb(52,58,72), 1);
        let mut prev: Option<(i32,i32)> = None;
        for i in 0..28 { let px = x+10 + i*(w-20)/27;
            let v = ((now as f32/300.0 + i as f32*0.55).sin()*0.5+0.5)*34.0 + ((i*37)%13) as f32;
            let py = gy - 8 - (v*t) as i32;
            if let Some((qx,qy)) = prev { line(hdc, qx,qy,px,py, ac, 2); } prev = Some((px,py)); }
        text(hdc, "FPS", Rect{left:x+8,top:gy-58,right:x+70,bottom:gy-38}, 13, 800, bc, 0);
    }
}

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
        fill_rect(hdc, client, rgb(0,0,0)); // OLED puro
        let now = GetTickCount64();
        let intro = ease((now.saturating_sub(app.start_ms)) as f32 / 620.0);
        let lay = layout(app, w, h);
        let s = lay.s; let sc = |v: f32| (v*s).round() as i32;
        let (x, cw) = (lay.x, lay.w);
        let a = app.theme.accent_a; let b = app.theme.accent_b;
        let ac = rgb(a.0,a.1,a.2);
        // estrellas discretas titilando
        for i in 0..26u64 { let sx = ((i*173+61) % (w.max(2) as u64)) as i32; let sy = ((i*97+23) % 190) as i32;
            let tw = 0.25 + 0.55*((now/700 + i) % 2) as f32;
            circle(hdc, sx, sy, 1, blend((190,190,220),(0,0,0),tw*intro)); }
        let rise = ((1.0-intro)*16.0*s) as i32;
        // cabecera editorial: eyebrow, título, regla de acento animada
        text(hdc, "SOYHCKRCITOO  ·  INSTALADOR", Rect{left:x,top:sc(26.0)+rise,right:x+cw,bottom:sc(48.0)+rise}, sc(12.0).max(10), 700, blend(a,(0,0,0),0.85), 0);
        let title_w = if cw > 620 { cw - sc(300.0) } else { cw };
        text(hdc, &app.title, Rect{left:x,top:sc(48.0)+rise,right:x+title_w,bottom:sc(102.0)+rise}, sc(43.0).max(26), 800, rgb(255,255,255), 0x0020|0x8000);
        fill_rect(hdc, Rect{left:x,top:sc(106.0)+rise,right:x+((cw as f32*0.16*intro) as i32),bottom:sc(109.0)+rise}, ac);
        text(hdc, &app.subtitle, Rect{left:x,top:sc(116.0)+rise,right:x+title_w,bottom:sc(166.0)+rise}, sc(16.0).max(12), 400, rgb(198,196,214), 0x0010);
        if cw > 620 { graphic(app, hdc, x+cw-sc(282.0), sc(34.0)+rise, sc(282.0), sc(132.0), intro, now); }
        // características numeradas, sin tarjetas genéricas
        for (i, f) in app.features.iter().enumerate() {
            let col = i % lay.feature_cols; let row = i / lay.feature_cols;
            let fw = cw / lay.feature_cols as i32;
            let fx = x + col as i32 * fw; let fy = lay.features_top + row as i32 * lay.feature_row + ((1.0-ease(intro*1.4 - i as f32*0.08))*10.0*s) as i32;
            text(hdc, &format!("{:02}", i+1), Rect{left:fx,top:fy,right:fx+sc(34.0),bottom:fy+sc(24.0)}, sc(13.0).max(10), 800, ac, 0);
            text(hdc, f, Rect{left:fx+sc(38.0),top:fy,right:fx+fw-sc(14.0),bottom:fy+lay.feature_row}, sc(15.0).max(11), 400, rgb(232,230,240), 0x0010);
            line(hdc, fx, fy+lay.feature_row-sc(7.0), fx+fw-sc(18.0), fy+lay.feature_row-sc(7.0), rgb(34,34,46), 1);
        }
        // selector
        text(hdc, &app.selector_label, Rect{left:x,top:lay.selector_top-sc(30.0),right:x+cw,bottom:lay.selector_top-sc(6.0)}, sc(15.0).max(12), 700, rgb(255,255,255), 0x0020|0x8000);
        for (i, opt) in app.options.iter().enumerate() {
            let mut r = lay.options[i];
            let hov = app.hover_anim.get(8+i).copied().unwrap_or(0.0);
            r.left += (hov*4.0*s) as i32;
            let sel = app.selected == i;
            let bg = if sel { blend(a,(0,0,0),0.20) } else { blend((22,22,32),(0,0,0),0.35+hov*0.65) };
            fill_round(hdc, r, sc(10.0), bg, Some(if sel { ac } else { rgb(48,48,64) }));
            if sel { fill_rect(hdc, Rect{left:r.left,top:r.top+sc(8.0),right:r.left+sc(4.0),bottom:r.bottom-sc(8.0)}, ac); }
            circle(hdc, r.left+sc(24.0), (r.top+r.bottom)/2, sc(8.0), if sel { ac } else { rgb(38,38,52) });
            if sel { circle(hdc, r.left+sc(24.0), (r.top+r.bottom)/2, sc(3.0), rgb(255,255,255)); }
            text(hdc, opt, Rect{left:r.left+sc(44.0),top:r.top,right:r.right-sc(12.0),bottom:r.bottom}, sc(15.0).max(11), if sel {700} else {400}, rgb(240,238,248), 0x0004|0x0020|0x8000);
        }
        if !app.info_line.is_empty() {
            text(hdc, &app.info_line, Rect{left:x,top:lay.info_y,right:x+cw,bottom:lay.info_y+sc(24.0)}, sc(13.0).max(10), 400, rgb(158,156,178), 0x0020|0x8000);
        }
        // botones con elevación animada
        for (i, btn) in app.buttons.iter().enumerate() {
            let hov = app.hover_anim.get(i).copied().unwrap_or(0.0);
            let mut r = lay.buttons[i];
            r.top -= (hov*2.0*s) as i32; r.bottom -= (hov*2.0*s) as i32;
            if app.pressed == Some(btn.id) { r.top += 1; r.bottom += 1; }
            match btn.kind {
                BtnKind::Primary => {
                    // degradado horizontal por franjas anchas (no línea a línea)
                    let steps = 24; let bw = r.right-r.left;
                    for k in 0..steps { let c = lerp(a, b, k as f32/(steps-1) as f32);
                        let cc = if hov>0.0 { lerp(a, b, k as f32/(steps-1) as f32) } else { c };
                        fill_rect(hdc, Rect{left:r.left+bw*k/steps,top:r.top,right:r.left+bw*(k+1)/steps+1,bottom:r.bottom}, cc); }
                    // recorta esquinas con negro OLED
                    for (cx,cy) in [(r.left,r.top),(r.right,r.top),(r.left,r.bottom),(r.right,r.bottom)] { circle(hdc,cx,cy,sc(7.0),rgb(0,0,0)); }
                    let shine = ((now/14) % ((bw+220).max(1) as u64)) as i32 - 110;
                    line(hdc, r.left+shine, r.bottom, r.left+shine+sc(46.0), r.top, blend((255,255,255),a,0.35), sc(10.0).max(4));
                    for (cx,cy) in [(r.left,r.top),(r.right,r.top),(r.left,r.bottom),(r.right,r.bottom)] { circle(hdc,cx,cy,sc(7.0),rgb(0,0,0)); }
                    text(hdc, &btn.label, r, sc(19.0).max(14), 750, rgb(255,255,255), 0x0001|0x0004|0x0020|0x8000);
                }
                BtnKind::Secondary => { fill_round(hdc, r, sc(12.0), blend((26,26,40),(0,0,0),0.45+hov*0.55), Some(blend(a,(0,0,0),0.55+hov*0.45)));
                    text(hdc, &btn.label, r, sc(16.0).max(12), 600, rgb(238,236,248), 0x0001|0x0004|0x0020|0x8000); }
                BtnKind::Danger => { fill_round(hdc, r, sc(12.0), blend((72,18,30),(0,0,0),0.45+hov*0.55), Some(rgb(220,90,110)));
                    text(hdc, &btn.label, r, sc(16.0).max(12), 600, rgb(255,205,215), 0x0001|0x0004|0x0020|0x8000); }
                BtnKind::Ghost => { if hov>0.02 { fill_round(hdc, r, sc(12.0), blend(a,(0,0,0),0.16*hov), None); }
                    text(hdc, &btn.label, r, sc(15.0).max(12), 600, blend(a,(120,118,140),0.35+hov*0.65), 0x0001|0x0004|0x0020|0x8000); }
            }
        }
        // estado + progreso animado con brillo viajero
        let foot_h = sc(86.0);
        if !app.status.is_empty() {
            text(hdc, &app.status, Rect{left:x,top:h-foot_h,right:x+cw,bottom:h-sc(52.0)}, sc(15.0).max(11), 600, rgb(205,245,218), 0x0001|0x0010);
        }
        if app.progress >= 0 {
            let bar = Rect{left:x,top:h-sc(48.0),right:x+cw,bottom:h-sc(40.0)};
            fill_round(hdc, bar, sc(4.0), rgb(26,26,38), None);
            let fw = ((bar.right-bar.left) as f32 * app.shown_progress.clamp(0.0,100.0)/100.0) as i32;
            if fw > 8 { fill_round(hdc, Rect{right:bar.left+fw,..bar}, sc(4.0), ac, None);
                let pulse = bar.left + ((now/9) % (fw.max(1) as u64)) as i32;
                circle(hdc, pulse, (bar.top+bar.bottom)/2, sc(3.0), rgb(255,255,255)); }
        }
        text(hdc, &app.footer, Rect{left:x,top:h-sc(32.0),right:x+cw,bottom:h-sc(8.0)}, sc(12.0).max(9), 400, rgb(138,136,158), 0x0001|0x0020|0x8000);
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
        for (i, r) in lay.buttons.iter().enumerate() {
            if x >= r.left && x < r.right && y >= r.top && y < r.bottom { return Some(app.buttons[i].id); } }
        for (i, r) in lay.options.iter().enumerate() {
            if x >= r.left && x < r.right && y >= r.top && y < r.bottom { return Some(1000 + i); } }
        None }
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
                let info = lparam as *mut [i32; 10]; (*info)[6] = 520; (*info)[7] = 620; 0 }
            WM_TIMER => {
                let mut dirty = true; // animaciones suaves a ~30 fps
                for i in 0..16 {
                    let target = match app.hover { Some(id) if id < 1000 && app.buttons.get(i).map(|b| b.id) == Some(id) => 1.0,
                        Some(id) if id >= 1000 && i == 8 + (id - 1000) => 1.0, _ => 0.0 };
                    app.hover_anim[i] += (target - app.hover_anim[i]) * 0.28;
                }
                let goal = app.progress.max(0) as f32;
                app.shown_progress += (goal - app.shown_progress) * 0.18;
                if (goal - app.shown_progress).abs() < 0.4 { app.shown_progress = goal; }
                if dirty { InvalidateRect(hwnd, std::ptr::null(), 0); }
                0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            WM_MOUSEMOVE => {
                let (x, y) = ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32);
                let hov = if app.busy { None } else { hit(app, hwnd, x, y) };
                if hov != app.hover {
                    app.hover = hov;
                    let mut tme = TrackMouseEvent { cb_size: std::mem::size_of::<TrackMouseEvent>() as u32, dw_flags: 2, hwnd_track: hwnd, dw_hover_time: 0 };
                    TrackMouseEvent(&mut tme);
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                0
            }
            WM_MOUSELEAVE => { app.hover = None; app.pressed = None; InvalidateRect(hwnd, std::ptr::null(), 0); 0 }
            WM_SETCURSOR => {
                if app.hover.is_some() { SetCursor(LoadCursorW(null_mut(), 32649 as *const u16)); return 1; }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_LBUTTONDOWN => {
                let (x, y) = ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32);
                if !app.busy { app.pressed = hit(app, hwnd, x, y); InvalidateRect(hwnd, std::ptr::null(), 0); }
                0
            }
            WM_LBUTTONUP => {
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
        let mut r = Rect { left: 0, top: 0, right: width, bottom: height };
        AdjustWindowRectEx(&mut r, style, 0, 0);
        // Encaja en el área útil (sin barra de tareas) en cualquier pantalla/DPI
        let mut work = Rect::default();
        SystemParametersInfoW(0x0030, 0, &mut work as *mut Rect as *mut core::ffi::c_void, 0); // SPI_GETWORKAREA
        if work.right <= work.left { work = Rect{left:0,top:0,right:GetSystemMetrics(0),bottom:GetSystemMetrics(1)}; }
        let avail_w = ((work.right - work.left) as f32 * 0.94) as i32;
        let avail_h = ((work.bottom - work.top) as f32 * 0.94) as i32;
        let fit = ((avail_w as f32 / (r.right-r.left) as f32).min(avail_h as f32 / (r.bottom-r.top) as f32)).min(1.0);
        let ww = ((r.right - r.left) as f32 * fit) as i32;
        let hh = ((r.bottom - r.top) as f32 * fit) as i32;
        let x = work.left + ((work.right - work.left) - ww) / 2;
        let y = work.top + ((work.bottom - work.top) - hh) / 2;
        let hwnd = CreateWindowExW(0, class.as_ptr(), wide(window_title).as_ptr(), style, x, y, ww, hh, null_mut(), null_mut(), inst, null_mut());
        app.hwnd = hwnd; app.start_ms = GetTickCount64(); SetTimer(hwnd, 1, 33, 0);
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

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
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    pub fn Sleep(ms: u32);
    fn GetSystemTime(st: *mut SystemTime);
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
    pub card: (u8, u8, u8),
}
pub struct App {
    pub title: String, pub subtitle: String, pub features: Vec<String>,
    pub buttons: Vec<Button>, pub theme: Theme, pub footer: String,
    pub status: String, pub progress: i32, pub busy: bool,
    pub on_click: fn(&mut App, usize, Hwnd),
    pub selector_label: String, pub options: Vec<String>, pub option_data: Vec<String>,
    pub selected: usize, pub options_top: i32, pub info_line: String, pub data: String,
    hover: Option<usize>, pressed: Option<usize>, hwnd: Hwnd,
}
impl App {
    pub fn new(title: &str, subtitle: &str, features: Vec<String>, theme: Theme, footer: &str, on_click: fn(&mut App, usize, Hwnd)) -> Self {
        App { title: title.into(), subtitle: subtitle.into(), features, buttons: vec![], theme,
              footer: footer.into(), status: String::new(), progress: -1, busy: false,
              on_click, selector_label: String::new(), options: vec![], option_data: vec![],
              selected: 0, options_top: 0, info_line: String::new(), data: String::new(),
              hover: None, pressed: None, hwnd: null_mut() }
    }
    pub fn add_button(&mut self, id: usize, label: &str, kind: BtnKind, x: i32, y: i32, w: i32, h: i32) {
        self.buttons.push(Button { id, label: label.into(), kind, rect: Rect { left: x, top: y, right: x + w, bottom: y + h } });
    }
    /// Actualiza estado + progreso y repinta al instante (sin consola).
    pub fn step(&mut self, status: &str, progress: i32) {
        self.status = status.into(); self.progress = progress;
        unsafe { InvalidateRect(self.hwnd, std::ptr::null(), 1); UpdateWindow(self.hwnd); Sleep(170); }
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
fn paint(app: &App, hwnd: Hwnd) {
    unsafe {
        let mut ps: PaintStruct = std::mem::zeroed();
        let screen = BeginPaint(hwnd, &mut ps);
        let mut client = Rect::default(); GetClientRect(hwnd, &mut client);
        let (w, h) = (client.right, client.bottom);
        // Doble bufer: se pinta todo fuera de pantalla y se copia de golpe.
        // Asi no hay parpadeos ni textos viejos solapados.
        let mem = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old_bmp = SelectObject(mem, bmp);
        let hdc = mem;
        // Fondo OLED: negro puro.
        fill_rect(hdc, client, rgb(0, 0, 0));
        // Luna + estrellas (la sombra es negro puro, se funde con el fondo)
        circle(hdc, w - 118, 92, 46, rgb(255, 240, 198));
        circle(hdc, w - 92, 74, 40, rgb(0, 0, 0));
        for (x, y, r) in [(w-210,52,3),(w-180,130,2),(w-60,168,3),(w-250,96,2),(w-40,40,2),(64,44,2)] {
            circle(hdc, x, y, r, rgb(190, 180, 230));
        }
        // Franja de acento superior (solida, sin degradado por lineas)
        fill_rect(hdc, Rect{left:0,top:0,right:w,bottom:5}, rgb(app.theme.accent_a.0, app.theme.accent_a.1, app.theme.accent_a.2));
        text(hdc, &app.title, Rect{left:48,top:30,right:w-190,bottom:84}, 40, 800, rgb(255,255,255), 0x0000);
        text(hdc, &app.subtitle, Rect{left:50,top:88,right:w-190,bottom:138}, 17, 400, rgb(200,192,235), 0x0010);
        // Tarjeta de caracteristicas
        let card = Rect{left:48,top:146,right:w-48,bottom:146+app.features.len() as i32*30+22};
        fill_round(hdc, card, 16, rgb(app.theme.card.0, app.theme.card.1, app.theme.card.2), Some(rgb(70,58,120)));
        for (i, f) in app.features.iter().enumerate() {
            let y = card.top + 16 + i as i32 * 30;
            circle(hdc, card.left + 26, y + 10, 9, rgb(app.theme.accent_a.0, app.theme.accent_a.1, app.theme.accent_a.2));
            text(hdc, "✓", Rect{left:card.left+17,top:y-1,right:card.left+36,bottom:y+22}, 14, 800, rgb(255,255,255), 0x0001);
            text(hdc, f, Rect{left:card.left+48,top:y,right:card.right-16,bottom:y+24}, 16, 400, rgb(240,236,255), 0x0000);
        }
        // Selector de opciones (ruta / perfil / launcher)
        if !app.options.is_empty() {
            text(hdc, &app.selector_label, Rect{left:50,top:app.options_top-28,right:w-48,bottom:app.options_top-4}, 15, 700, rgb(255,255,255), 0x0000);
            for (i, opt) in app.options.iter().enumerate() {
                let top = app.options_top + i as i32 * 42;
                let r = Rect{left:48,top,right:w-48,bottom:top+36};
                let sel = app.selected == i;
                let hov = app.hover == Some(1000 + i) && !app.busy;
                let bg = if sel { rgb(26,20,48) } else if hov { rgb(18,18,28) } else { rgb(10,10,16) };
                let border = if sel { rgb(app.theme.accent_a.0, app.theme.accent_a.1, app.theme.accent_a.2) } else { rgb(52,52,72) };
                fill_round(hdc, r, 10, bg, Some(border));
                circle(hdc, r.left + 24, top + 18, 8, if sel { rgb(app.theme.accent_a.0, app.theme.accent_a.1, app.theme.accent_a.2) } else { rgb(40,40,56) });
                if sel { circle(hdc, r.left + 24, top + 18, 3, rgb(255,255,255)); }
                text(hdc, opt, Rect{left:r.left+44,top:top+7,right:r.right-14,bottom:top+31}, 15, if sel {700} else {400}, rgb(240,236,255), 0x0000 | 0x0020 | 0x8000);
            }
        }
        if !app.info_line.is_empty() {
            let y = app.options_top + app.options.len() as i32 * 42 + 4;
            text(hdc, &app.info_line, Rect{left:50,top:y,right:w-48,bottom:y+22}, 13, 400, rgb(160,152,200), 0x0000 | 0x0020 | 0x8000);
        }
        // Botones (solidos, siempre visibles sobre negro)
        for b in &app.buttons {
            let hover = app.hover == Some(b.id) && !app.busy;
            let press = app.pressed == Some(b.id);
            let mut r = b.rect; if press { r.top += 1; r.bottom += 1; }
            match b.kind {
                BtnKind::Primary => {
                    let c = if hover { light(app.theme.accent_a) } else { app.theme.accent_a };
                    fill_round(hdc, r, 14, rgb(c.0, c.1, c.2), None);
                    text(hdc, &b.label, r, 19, 700, rgb(255,255,255), 0x0001 | 0x0004 | 0x0020);
                }
                BtnKind::Secondary => {
                    fill_round(hdc, r, 14, if hover { rgb(30,26,52) } else { rgb(16,14,30) }, Some(rgb(110,92,200)));
                    text(hdc, &b.label, r, 16, 600, rgb(238,234,255), 0x0001 | 0x0004 | 0x0020);
                }
                BtnKind::Danger => {
                    fill_round(hdc, r, 14, if hover { rgb(64,16,28) } else { rgb(38,8,18) }, Some(rgb(220,90,110)));
                    text(hdc, &b.label, r, 16, 600, rgb(255,205,215), 0x0001 | 0x0004 | 0x0020);
                }
                BtnKind::Ghost => {
                    if hover { fill_round(hdc, r, 12, rgb(24,20,44), None); }
                    text(hdc, &b.label, r, 15, 600, rgb(185,172,235), 0x0001 | 0x0004 | 0x0020);
                }
            }
        }
        // Estado + progreso: zona limpia en negro antes de escribir
        fill_rect(hdc, Rect{left:0,top:h-92,right:w,bottom:h-36}, rgb(0,0,0));
        if !app.status.is_empty() {
            text(hdc, &app.status, Rect{left:48,top:h-90,right:w-48,bottom:h-58}, 15, 600, rgb(210,255,220), 0x0001 | 0x0010);
        }
        if app.progress >= 0 {
            let bar = Rect{left:48,top:h-52,right:w-48,bottom:h-42};
            fill_round(hdc, bar, 5, rgb(28,24,48), None);
            let fw = (bar.right - bar.left) * app.progress.min(100) / 100;
            if fw > 12 { fill_round(hdc, Rect{right:bar.left+fw,..bar}, 5, rgb(app.theme.accent_a.0, app.theme.accent_a.1, app.theme.accent_a.2), None); }
        }
        text(hdc, &app.footer, Rect{left:48,top:h-32,right:w-48,bottom:h-8}, 12, 400, rgb(150,142,190), 0x0001);
        BitBlt(screen, 0, 0, w, h, mem, 0, 0, 0x00CC0020);
        SelectObject(mem, old_bmp); DeleteObject(bmp); DeleteDC(mem);
        EndPaint(hwnd, &ps);
    }
}
fn light(c: (u8, u8, u8)) -> (u8, u8, u8) {
    let f = |x: u8| (x as u16 + 34).min(255) as u8; (f(c.0), f(c.1), f(c.2))
}
fn hit(app: &App, x: i32, y: i32) -> Option<usize> {
    if let Some(b) = app.buttons.iter().find(|b| x >= b.rect.left && x < b.rect.right && y >= b.rect.top && y < b.rect.bottom) {
        return Some(b.id);
    }
    for i in 0..app.options.len() {
        let top = app.options_top + i as i32 * 42;
        if x >= 48 && x < 10000 && y >= top && y < top + 36 { return Some(1000 + i); }
    }
    None
}

extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
        if ptr.is_null() { return DefWindowProcW(hwnd, msg, wparam, lparam); }
        let app = &mut *ptr;
        match msg {
            WM_PAINT => { paint(app, hwnd); 0 }
            WM_DESTROY => { PostQuitMessage(0); 0 }
            WM_MOUSEMOVE => {
                let (x, y) = ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32);
                let hov = if app.busy { None } else { hit(app, x, y) };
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
                if !app.busy { app.pressed = hit(app, x, y); InvalidateRect(hwnd, std::ptr::null(), 0); }
                0
            }
            WM_LBUTTONUP => {
                let (x, y) = ((lparam & 0xFFFF) as i16 as i32, ((lparam >> 16) & 0xFFFF) as i16 as i32);
                let clicked = if app.busy { None } else { hit(app, x, y) };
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
        let style: u32 = 0x00CF0000 & !0x00010000 & !0x00040000; // WS_OVERLAPPEDWINDOW sin maximizar ni redimensionar
        let mut r = Rect { left: 0, top: 0, right: width, bottom: height };
        AdjustWindowRectEx(&mut r, style, 0, 0);
        let (ww, hh) = (r.right - r.left, r.bottom - r.top);
        let x = (GetSystemMetrics(0) - ww) / 2;
        let y = (GetSystemMetrics(1) - hh) / 2;
        let hwnd = CreateWindowExW(0, class.as_ptr(), wide(window_title).as_ptr(), style, x, y, ww, hh, null_mut(), null_mut(), inst, null_mut());
        app.hwnd = hwnd;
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

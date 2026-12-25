//! Non-activating picking overlay: a static dimmed snapshot layer plus a small
//! magnifier loupe that follows the cursor while temporary low-level hooks are
//! installed.

use crate::capture::{CaptureError, VirtualScreen};
use crate::color::Rgb;
use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicIsize, Ordering};

pub const GRID_CELLS: i32 = 13;
pub const GRID_RADIUS: i32 = GRID_CELLS / 2;
pub const CELL_PX: i32 = 12;
pub const GRID_PX: i32 = GRID_CELLS * CELL_PX;
pub const PANEL_PAD: i32 = 10;
pub const GRID_LEFT: i32 = PANEL_PAD;
pub const GRID_TOP: i32 = PANEL_PAD;
pub const SWATCH_SIZE: i32 = 28;
pub const SWATCH_GAP: i32 = 8;
pub const SWATCH_TOP: i32 = GRID_TOP + GRID_PX + SWATCH_GAP;
pub const PANEL_W: i32 = 220;
pub const PANEL_H: i32 = SWATCH_TOP + SWATCH_SIZE + PANEL_PAD;
pub const TEXT_LEFT: i32 = PANEL_PAD + SWATCH_SIZE + SWATCH_GAP;
pub const LOUPE_GAP: i32 = 16;
pub const DIM_PERCENT: u32 = 55;
pub const FRAME_INTERVAL_MS: u32 = 16;
pub const TIMER_ID: usize = 1;
pub const CONFIRMATION_MS: u32 = 600;
pub const CONFIRM_TIMER_ID: usize = 2;

const _: () = {
    assert!(GRID_LEFT >= 0 && GRID_TOP >= 0);
    assert!(GRID_LEFT + GRID_PX <= PANEL_W - PANEL_PAD);
    assert!(SWATCH_TOP > GRID_TOP + GRID_PX);
    assert!(TEXT_LEFT > PANEL_PAD + SWATCH_SIZE);
    assert!(SWATCH_TOP + SWATCH_SIZE + PANEL_PAD == PANEL_H);
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickOutcome {
    Picked(Rgb),
    Cancelled,
}

#[derive(Debug)]
pub enum OverlayError {
    Capture(CaptureError),
    CaptureWorker,
    InvalidBounds,
    Stage { stage: &'static str, code: u32 },
}

impl fmt::Display for OverlayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OverlayError::Capture(error) => write!(f, "capture failed: {error}"),
            OverlayError::CaptureWorker => f.write_str("capture worker thread panicked"),
            OverlayError::InvalidBounds => f.write_str("virtual desktop has no usable bounds"),
            OverlayError::Stage { stage, code } => {
                write!(f, "overlay {stage} failed (error {code})")
            }
        }
    }
}

impl std::error::Error for OverlayError {}

impl From<CaptureError> for OverlayError {
    fn from(error: CaptureError) -> Self {
        OverlayError::Capture(error)
    }
}

fn stage(name: &'static str, code: u32) -> OverlayError {
    OverlayError::Stage {
        stage: name,
        code,
    }
}

/// Screen-space rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(left: i32, top: i32, width: i32, height: i32) -> Option<Self> {
        if width > 0 && height > 0 {
            Some(Self {
                left,
                top,
                width,
                height,
            })
        } else {
            None
        }
    }

    pub fn from_virtual(screen: VirtualScreen) -> Option<Self> {
        Self::new(screen.x, screen.y, screen.width, screen.height)
    }

    pub fn right(&self) -> i32 {
        self.left.saturating_add(self.width)
    }

    pub fn bottom(&self) -> i32 {
        self.top.saturating_add(self.height)
    }
}

/// Places the loupe near the cursor, flipping to the other side near the
/// right/bottom edges and clamping it inside the virtual desktop (including
/// negative multi-monitor origins).
pub fn clamp_loupe_position(
    cursor: (i32, i32),
    loupe_size: (i32, i32),
    bounds: Rect,
    gap: i32,
) -> (i32, i32) {
    let right = bounds.right();
    let bottom = bounds.bottom();
    let mut x = cursor.0.saturating_add(gap);
    let mut y = cursor.1.saturating_add(gap);
    if x.saturating_add(loupe_size.0) > right {
        x = cursor.0.saturating_sub(gap).saturating_sub(loupe_size.0);
    }
    if y.saturating_add(loupe_size.1) > bottom {
        y = cursor.1.saturating_sub(gap).saturating_sub(loupe_size.1);
    }
    let max_x = right.saturating_sub(loupe_size.0).max(bounds.left);
    let max_y = bottom.saturating_sub(loupe_size.1).max(bounds.top);
    (
        x.clamp(bounds.left, max_x),
        y.clamp(bounds.top, max_y),
    )
}

/// Screen point shown by grid cell `(grid_x, grid_y)` for a grid centered on
/// `cursor`.
pub fn grid_screen_point(cursor: (i32, i32), grid_x: i32, grid_y: i32, radius: i32) -> (i32, i32) {
    (
        cursor.0 + grid_x - radius,
        cursor.1 + grid_y - radius,
    )
}

/// Coalescable point encoding for cross-thread/hook message transfer.
pub fn pack_point(point: (i32, i32)) -> i64 {
    ((point.0 as i64) << 32) | (point.1 as u32 as i64)
}

pub fn unpack_point(packed: i64) -> (i32, i32) {
    ((packed >> 32) as i32, (packed as u32) as i32)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameAction {
    Idle,
    Render,
    Schedule(u32),
}

/// Throttling rule for loupe repaints: dirty frames render immediately when at
/// least one `FRAME_INTERVAL_MS` elapsed, otherwise schedule the remainder.
pub fn frame_action(elapsed_ms: u32, dirty: bool) -> FrameAction {
    if !dirty {
        FrameAction::Idle
    } else if elapsed_ms >= FRAME_INTERVAL_MS {
        FrameAction::Render
    } else {
        FrameAction::Schedule(FRAME_INTERVAL_MS - elapsed_ms)
    }
}

/// Pure bookkeeping for installed low-level hooks: each type can be installed
/// once, and draining returns every still-installed handle exactly once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HookTracker {
    mouse: Option<usize>,
    keyboard: Option<usize>,
}

impl HookTracker {
    pub fn add_mouse(&mut self, handle: usize) -> bool {
        if self.mouse.is_some() {
            return false;
        }
        self.mouse = Some(handle);
        true
    }

    pub fn add_keyboard(&mut self, handle: usize) -> bool {
        if self.keyboard.is_some() {
            return false;
        }
        self.keyboard = Some(handle);
        true
    }

    pub fn mouse(&self) -> Option<usize> {
        self.mouse
    }

    pub fn keyboard(&self) -> Option<usize> {
        self.keyboard
    }

    pub fn remove_mouse(&mut self) -> Option<usize> {
        self.mouse.take()
    }

    pub fn remove_keyboard(&mut self) -> Option<usize> {
        self.keyboard.take()
    }

    pub fn drain(&mut self) -> Vec<usize> {
        let mut handles = Vec::new();
        if let Some(handle) = self.mouse.take() {
            handles.push(handle);
        }
        if let Some(handle) = self.keyboard.take() {
            handles.push(handle);
        }
        handles
    }

    pub fn is_active(&self) -> bool {
        self.mouse.is_some() || self.keyboard.is_some()
    }
}

/// Darkens BGRA source bytes into a fully opaque BGRA destination buffer.
pub fn dim_bgra(source: &[u8], destination: &mut [u8], percent: u32) {
    let factor = percent.min(100);
    let len = source.len().min(destination.len());
    let mut index = 0usize;
    while index + 4 <= len {
        destination[index] = ((source[index] as u32 * factor) / 100) as u8;
        destination[index + 1] = ((source[index + 1] as u32 * factor) / 100) as u8;
        destination[index + 2] = ((source[index + 2] as u32 * factor) / 100) as u8;
        destination[index + 3] = 255;
        index += 4;
    }
}

/// Fills an axis-aligned rectangle in a top-down BGRA buffer, clipping to the
/// buffer bounds.
pub fn fill_bgra_rect(
    pixels: &mut [u8],
    stride: usize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Rgb,
) {
    if stride < 4 || width <= 0 || height <= 0 || pixels.len() < stride {
        return;
    }
    let rows = pixels.len() / stride;
    let cols = stride / 4;
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x.saturating_add(width)).max(0) as usize;
    let y1 = (y.saturating_add(height)).max(0) as usize;
    let x1 = x1.min(cols);
    let y1 = y1.min(rows);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let pixel = [color.b, color.g, color.r, 255];
    for row in y0..y1 {
        let row_start = row * stride;
        for col in x0..x1 {
            let offset = row_start + col * 4;
            if offset + 4 <= pixels.len() {
                pixels[offset..offset + 4].copy_from_slice(&pixel);
            }
        }
    }
}

fn draw_border(
    pixels: &mut [u8],
    stride: usize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Rgb,
) {
    fill_bgra_rect(pixels, stride, x, y, width, 1, color);
    fill_bgra_rect(pixels, stride, x, y + height - 1, width, 1, color);
    fill_bgra_rect(pixels, stride, x, y, 1, height, color);
    fill_bgra_rect(pixels, stride, x + width - 1, y, 1, height, color);
}

static ACTIVE_OVERLAY: AtomicIsize = AtomicIsize::new(0);
static PENDING_MOVE: AtomicI64 = AtomicI64::new(0);
static PICK_POINT: AtomicI64 = AtomicI64::new(0);
static MOVE_POSTED: AtomicBool = AtomicBool::new(false);

pub fn is_active() -> bool {
    ACTIVE_OVERLAY.load(Ordering::SeqCst) != 0
}

/// Asks the visible overlay to close as if cancelled (hotkey pressed again).
pub fn request_cancel() {
    #[cfg(windows)]
    {
        let active = ACTIVE_OVERLAY.load(Ordering::SeqCst);
        if active != 0 {
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                    windows::Win32::Foundation::HWND(active as *mut core::ffi::c_void),
                    WM_APP_OVERLAY_CANCEL,
                    windows::Win32::Foundation::WPARAM(0),
                    windows::Win32::Foundation::LPARAM(0),
                );
            }
        }
    }
}

#[cfg(windows)]
const WM_APP_OVERLAY_MOVE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x20;
#[cfg(windows)]
const WM_APP_OVERLAY_PICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x21;
#[cfg(windows)]
const WM_APP_OVERLAY_CANCEL: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x22;

#[cfg(windows)]
pub use platform::pick_once;

#[cfg(windows)]
mod platform {
    use super::{
        ACTIVE_OVERLAY, CELL_PX, CONFIRM_TIMER_ID, CONFIRMATION_MS, DIM_PERCENT, FrameAction,
        GRID_CELLS, GRID_LEFT, GRID_PX, GRID_RADIUS, GRID_TOP, HookTracker, LOUPE_GAP, MOVE_POSTED,
        OverlayError, PANEL_H, PANEL_W, PANEL_PAD, PENDING_MOVE, PICK_POINT, PickOutcome, Rect,
        SWATCH_SIZE, SWATCH_TOP, TEXT_LEFT, TIMER_ID, WM_APP_OVERLAY_CANCEL, WM_APP_OVERLAY_MOVE,
        WM_APP_OVERLAY_PICK, clamp_loupe_position, dim_bgra, draw_border, fill_bgra_rect,
        frame_action, grid_screen_point, pack_point, stage, unpack_point,
    };
    use crate::capture::Frame;
    use crate::color::Rgb;
    use crate::format::{ColorFormat, format_color};
    use std::ffi::c_void;
    use std::sync::atomic::Ordering;
    use std::time::Instant;
    use windows::Win32::Foundation::{
        COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DT_LEFT, DT_SINGLELINE, DT_VCENTER,
        DeleteDC, DeleteObject, DrawTextW, GetDC, HDC, HGDIOBJ, ReleaseDC, SelectObject,
        SetBkMode, SetTextColor, TRANSPARENT, CreateFontW, GdiFlush,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetCursorPos, GetMessageW, GetWindowLongPtrW, HHOOK, HMENU, IDC_CROSS, KBDLLHOOKSTRUCT,
        KillTimer, LoadCursorW, MA_NOACTIVATE, MSLLHOOKSTRUCT, MSG, PostMessageW, PostQuitMessage,
        RegisterClassExW, SW_SHOWNOACTIVATE, SetTimer, SetWindowLongPtrW, SetWindowsHookExW,
        ShowWindow, TranslateMessage, UnhookWindowsHookEx, UpdateLayeredWindow, ULW_ALPHA,
        WH_KEYBOARD_LL, WH_MOUSE_LL, WINDOW_EX_STYLE, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, GWLP_USERDATA, WM_ERASEBKGND, WM_KEYDOWN,
        WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NCCREATE, WM_RBUTTONDOWN, WM_SYSKEYDOWN,
        WM_TIMER,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::core::w;

    #[derive(Default)]
    struct HookGuard {
        tracker: HookTracker,
    }

    impl HookGuard {
        fn install(hinstance: HINSTANCE) -> Result<Self, OverlayError> {
            let mouse = unsafe {
                SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), hinstance, 0)
            }
            .map_err(|error| stage("mouse hook", error.code().0 as u32))?;
            let mut tracker = HookTracker::default();
            if !tracker.add_mouse(mouse.0 as usize) {
                unsafe {
                    let _ = UnhookWindowsHookEx(mouse);
                }
                return Err(stage("mouse hook", 0));
            }
            let mut guard = Self { tracker };
            match unsafe {
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), hinstance, 0)
            } {
                Ok(keyboard) => {
                    if !guard.tracker.add_keyboard(keyboard.0 as usize) {
                        unsafe {
                            let _ = UnhookWindowsHookEx(keyboard);
                        }
                        return Err(stage("keyboard hook", 0));
                    }
                    Ok(guard)
                }
                Err(error) => {
                    let _ = &mut guard;
                    Err(stage("keyboard hook", error.code().0 as u32))
                }
            }
        }
    }

    impl Drop for HookGuard {
        fn drop(&mut self) {
            for handle in self.tracker.drain() {
                unsafe {
                    let _ = UnhookWindowsHookEx(HHOOK(handle as *mut c_void));
                }
            }
        }
    }

    struct LayeredSurface {
        hdc: HDC,
        bitmap: windows::Win32::Graphics::Gdi::HBITMAP,
        old: HGDIOBJ,
        bits: *mut u8,
        width: i32,
        height: i32,
        len: usize,
    }

    impl LayeredSurface {
        fn create(width: i32, height: i32) -> Result<Self, OverlayError> {
            if width <= 0 || height <= 0 {
                return Err(OverlayError::InvalidBounds);
            }
            let hdc = unsafe { CreateCompatibleDC(HDC::default()) };
            if hdc.0.is_null() {
                return Err(stage("memory DC", 0));
            }
            let len = (width as usize)
                .checked_mul(height as usize)
                .and_then(|pixels| pixels.checked_mul(4))
                .ok_or(OverlayError::InvalidBounds)?;
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = match unsafe {
                CreateDIBSection(
                    HDC::default(),
                    &info,
                    DIB_RGB_COLORS,
                    &mut bits,
                    windows::Win32::Foundation::HANDLE::default(),
                    0,
                )
            } {
                Ok(bitmap) => bitmap,
                Err(error) => {
                    unsafe {
                        let _ = DeleteDC(hdc);
                    }
                    return Err(stage("create bitmap", error.code().0 as u32));
                }
            };
            if bits.is_null() {
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(bitmap.0));
                    let _ = DeleteDC(hdc);
                }
                return Err(stage("bitmap storage", 0));
            }
            let old = unsafe { SelectObject(hdc, bitmap) };
            Ok(Self {
                hdc,
                bitmap,
                old,
                bits: bits as *mut u8,
                width,
                height,
                len,
            })
        }

        fn pixels(&mut self) -> &mut [u8] {
            unsafe { std::slice::from_raw_parts_mut(self.bits, self.len) }
        }

        fn present(
            &self,
            hwnd: HWND,
            position: (i32, i32),
            size: (i32, i32),
        ) -> Result<(), OverlayError> {
            let screen_dc = unsafe { GetDC(HWND::default()) };
            if screen_dc.0.is_null() {
                return Err(stage("screen DC", 0));
            }
            let destination = POINT {
                x: position.0,
                y: position.1,
            };
            let source = POINT { x: 0, y: 0 };
            let dimensions = SIZE {
                cx: size.0,
                cy: size.1,
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let result = unsafe {
                UpdateLayeredWindow(
                    hwnd,
                    screen_dc,
                    Some(&destination),
                    Some(&dimensions),
                    self.hdc,
                    Some(&source),
                    COLORREF(0),
                    Some(&blend),
                    ULW_ALPHA,
                )
            };
            unsafe {
                ReleaseDC(HWND::default(), screen_dc);
            }
            result.map_err(|error| stage("present", error.code().0 as u32))
        }
    }

    impl Drop for LayeredSurface {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.hdc, self.old);
                let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
                let _ = DeleteDC(self.hdc);
            }
        }
    }

    struct LoupeSurface {
        surface: LayeredSurface,
        font: windows::Win32::Graphics::Gdi::HFONT,
    }

    impl LoupeSurface {
        fn new() -> Result<Self, OverlayError> {
            let surface = LayeredSurface::create(PANEL_W, PANEL_H)?;
            let font = unsafe {
                CreateFontW(
                    -14,
                    0,
                    0,
                    0,
                    600,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    w!("Segoe UI"),
                )
            };
            Ok(Self { surface, font })
        }

        fn render(
            &mut self,
            frame: &Frame,
            cursor: (i32, i32),
            color: Rgb,
            label: &str,
            status: Option<&str>,
        ) {
            let stride = PANEL_W as usize * 4;
            let background = Rgb::new(28, 28, 30);
            let grid_line = Rgb::new(16, 16, 18);
            let white = Rgb::new(255, 255, 255);
            let black = Rgb::new(0, 0, 0);
            let pixels = self.surface.pixels();
            fill_bgra_rect(pixels, stride, 0, 0, PANEL_W, PANEL_H, background);

            for grid_y in 0..GRID_CELLS {
                for grid_x in 0..GRID_CELLS {
                    let sample = grid_screen_point(cursor, grid_x, grid_y, GRID_RADIUS);
                    let cell = frame.sample_or_black(sample.0, sample.1);
                    let x = GRID_LEFT + grid_x * CELL_PX;
                    let y = GRID_TOP + grid_y * CELL_PX;
                    fill_bgra_rect(pixels, stride, x, y, CELL_PX, CELL_PX, cell);
                }
            }
            for index in 1..GRID_CELLS {
                let x = GRID_LEFT + index * CELL_PX;
                fill_bgra_rect(pixels, stride, x, GRID_TOP, 1, GRID_PX, grid_line);
                let y = GRID_TOP + index * CELL_PX;
                fill_bgra_rect(pixels, stride, GRID_LEFT, y, GRID_PX, 1, grid_line);
            }
            let center_x = GRID_LEFT + GRID_RADIUS * CELL_PX;
            let center_y = GRID_TOP + GRID_RADIUS * CELL_PX;
            draw_border(pixels, stride, center_x, center_y, CELL_PX, CELL_PX, white);
            draw_border(
                pixels,
                stride,
                center_x + 1,
                center_y + 1,
                CELL_PX - 2,
                CELL_PX - 2,
                black,
            );
            let cross_x = center_x + CELL_PX / 2;
            let cross_y = center_y + CELL_PX / 2;
            fill_bgra_rect(pixels, stride, center_x - 4, cross_y, 4, 1, white);
            fill_bgra_rect(pixels, stride, center_x + CELL_PX, cross_y, 4, 1, white);
            fill_bgra_rect(pixels, stride, cross_x, center_y - 4, 1, 4, white);
            fill_bgra_rect(pixels, stride, cross_x, center_y + CELL_PX, 1, 4, white);

            fill_bgra_rect(
                pixels,
                stride,
                PANEL_PAD,
                SWATCH_TOP,
                SWATCH_SIZE,
                SWATCH_SIZE,
                color,
            );
            draw_border(
                pixels,
                stride,
                PANEL_PAD,
                SWATCH_TOP,
                SWATCH_SIZE,
                SWATCH_SIZE,
                white,
            );

            let hdc = self.surface.hdc;
            if !self.font.0.is_null() {
                unsafe {
                    let old_font = SelectObject(hdc, HGDIOBJ(self.font.0));
                    let _ = SetBkMode(hdc, TRANSPARENT);
                    let _ = SetTextColor(hdc, COLORREF(0x00FF_FFFF));
                    let mut text: Vec<u16> = label.encode_utf16().collect();
                    if let Some(status_text) = status {
                        let mut value_rect = RECT {
                            left: TEXT_LEFT,
                            top: SWATCH_TOP,
                            right: PANEL_W - PANEL_PAD,
                            bottom: SWATCH_TOP + 15,
                        };
                        let _ = DrawTextW(
                            hdc,
                            &mut text,
                            &mut value_rect,
                            DT_LEFT | DT_SINGLELINE,
                        );
                        let mut status_wide: Vec<u16> = status_text.encode_utf16().collect();
                        let mut status_rect = RECT {
                            left: TEXT_LEFT,
                            top: SWATCH_TOP + 14,
                            right: PANEL_W - PANEL_PAD,
                            bottom: SWATCH_TOP + SWATCH_SIZE,
                        };
                        let _ = DrawTextW(
                            hdc,
                            &mut status_wide,
                            &mut status_rect,
                            DT_LEFT | DT_SINGLELINE,
                        );
                    } else {
                        let mut rect = RECT {
                            left: TEXT_LEFT,
                            top: SWATCH_TOP,
                            right: PANEL_W - PANEL_PAD,
                            bottom: SWATCH_TOP + SWATCH_SIZE,
                        };
                        let _ = DrawTextW(
                            hdc,
                            &mut text,
                            &mut rect,
                            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                        );
                    }
                    SelectObject(hdc, old_font);
                    let _ = GdiFlush();
                }
            }

            let pixels = self.surface.pixels();
            for pixel in pixels.as_chunks_mut::<4>().0 {
                pixel[3] = 255;
            }
        }

        fn present(&self, hwnd: HWND, position: (i32, i32)) -> Result<(), OverlayError> {
            self.surface
                .present(hwnd, position, (PANEL_W, PANEL_H))
        }
    }

    impl Drop for LoupeSurface {
        fn drop(&mut self) {
            if !self.font.0.is_null() {
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(self.font.0));
                }
            }
        }
    }

    struct OverlayRuntime {
        frame: Frame,
        virtual_rect: Rect,
        dim_hwnd: HWND,
        loupe_hwnd: HWND,
        dim_surface: LayeredSurface,
        loupe_surface: LoupeSurface,
        hooks: Option<HookGuard>,
        pending_cursor: (i32, i32),
        rendered_cursor: (i32, i32),
        last_render: Instant,
        timer_active: bool,
        default_format: ColorFormat,
        confirmation_active: bool,
        done: bool,
        outcome: Option<PickOutcome>,
    }

    impl OverlayRuntime {
        fn stop_timer(&mut self) {
            if self.timer_active {
                unsafe {
                    let _ = KillTimer(self.dim_hwnd, TIMER_ID);
                }
                self.timer_active = false;
            }
        }

        fn stop_confirmation_timer(&mut self) {
            if !self.dim_hwnd.0.is_null() {
                unsafe {
                    let _ = KillTimer(self.dim_hwnd, CONFIRM_TIMER_ID);
                }
            }
        }

        fn tick(&mut self) {
            if self.confirmation_active {
                self.stop_timer();
                return;
            }
            let elapsed = self
                .last_render
                .elapsed()
                .as_millis()
                .min(u32::MAX as u128) as u32;
            let dirty = self.pending_cursor != self.rendered_cursor;
            match frame_action(elapsed, dirty) {
                FrameAction::Idle => self.stop_timer(),
                FrameAction::Render => {
                    self.stop_timer();
                    self.render_now();
                }
                FrameAction::Schedule(ms) => {
                    if !self.timer_active {
                        unsafe {
                            let _ = SetTimer(self.dim_hwnd, TIMER_ID, ms.max(1), None);
                        }
                        self.timer_active = true;
                    }
                }
            }
        }

        fn show_loupe(&mut self, cursor: (i32, i32), color: Rgb, status: Option<&str>) {
            let label = format_color(color, self.default_format);
            self.loupe_surface
                .render(&self.frame, cursor, color, &label, status);
            let position = clamp_loupe_position(
                cursor,
                (PANEL_W, PANEL_H),
                self.virtual_rect,
                LOUPE_GAP,
            );
            let _ = self.loupe_surface.present(self.loupe_hwnd, position);
            self.rendered_cursor = cursor;
            self.last_render = Instant::now();
        }

        fn render_now(&mut self) {
            let cursor = self.pending_cursor;
            let color = self.frame.sample_or_black(cursor.0, cursor.1);
            self.show_loupe(cursor, color, None);
        }

        fn cancel(&mut self) {
            if self.confirmation_active {
                self.stop_confirmation_timer();
                self.done = true;
            } else {
                self.outcome = Some(PickOutcome::Cancelled);
                self.done = true;
            }
        }

        fn finish_confirmation(&mut self) {
            self.stop_confirmation_timer();
            self.confirmation_active = false;
            self.done = true;
        }

        fn on_pick(&mut self, point: (i32, i32)) {
            let Some(color) = self.frame.sample(point.0, point.1) else {
                self.cancel();
                return;
            };
            let label = format_color(color, self.default_format);
            let copied = match crate::clipboard::write_text(&label) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("mrpicker: clipboard copy failed: {error}");
                    false
                }
            };
            self.stop_timer();
            self.pending_cursor = point;
            self.outcome = Some(PickOutcome::Picked(color));
            self.confirmation_active = true;
            let status = if copied { "Copied" } else { "Copy failed" };
            self.show_loupe(point, color, Some(status));
            let timer = unsafe {
                SetTimer(self.dim_hwnd, CONFIRM_TIMER_ID, CONFIRMATION_MS, None)
            };
            if timer == 0 {
                self.confirmation_active = false;
                self.done = true;
            }
        }

        fn shutdown(&mut self) {
            self.stop_timer();
            self.stop_confirmation_timer();
            self.hooks.take();
            ACTIVE_OVERLAY.store(0, Ordering::SeqCst);
            if !self.loupe_hwnd.0.is_null() {
                unsafe {
                    let _ = DestroyWindow(self.loupe_hwnd);
                }
                self.loupe_hwnd = HWND::default();
            }
            if !self.dim_hwnd.0.is_null() {
                unsafe {
                    let _ = DestroyWindow(self.dim_hwnd);
                }
                self.dim_hwnd = HWND::default();
            }
        }
    }

    unsafe fn runtime_from(hwnd: HWND) -> *mut OverlayRuntime {
        unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayRuntime }
    }

    unsafe extern "system" fn overlay_wndproc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_NCCREATE {
            let create = lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
            if !create.is_null() {
                let params = unsafe { (*create).lpCreateParams };
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, params as isize);
                }
            }
        }
        let pointer = unsafe { runtime_from(hwnd) };
        if !pointer.is_null() {
            let runtime = unsafe { &mut *pointer };
            match message {
                WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
                WM_ERASEBKGND => return LRESULT(1),
                WM_APP_OVERLAY_MOVE => {
                    MOVE_POSTED.store(false, Ordering::SeqCst);
                    if runtime.confirmation_active {
                        return LRESULT(0);
                    }
                    let point = unpack_point(PENDING_MOVE.load(Ordering::SeqCst));
                    runtime.pending_cursor = point;
                    runtime.tick();
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_PICK => {
                    if runtime.confirmation_active {
                        return LRESULT(0);
                    }
                    let point = unpack_point(PICK_POINT.load(Ordering::SeqCst));
                    runtime.on_pick(point);
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_CANCEL => {
                    runtime.cancel();
                    return LRESULT(0);
                }
                WM_TIMER if wparam.0 == TIMER_ID => {
                    runtime.timer_active = false;
                    runtime.tick();
                    return LRESULT(0);
                }
                WM_TIMER if wparam.0 == CONFIRM_TIMER_ID => {
                    runtime.finish_confirmation();
                    return LRESULT(0);
                }
                _ => {}
            }
        }
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    unsafe extern "system" fn mouse_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && lparam.0 != 0 {
            let message = wparam.0 as u32;
            let active = ACTIVE_OVERLAY.load(Ordering::SeqCst);
            if active != 0
                && matches!(message, WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_RBUTTONDOWN)
            {
                let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
                let target = HWND(active as *mut c_void);
                match message {
                    WM_MOUSEMOVE => {
                        PENDING_MOVE.store(pack_point((info.pt.x, info.pt.y)), Ordering::SeqCst);
                        if !MOVE_POSTED.swap(true, Ordering::SeqCst) {
                            unsafe {
                                let _ = PostMessageW(
                                    target,
                                    WM_APP_OVERLAY_MOVE,
                                    WPARAM(0),
                                    LPARAM(0),
                                );
                            }
                        }
                    }
                    WM_LBUTTONDOWN => {
                        PICK_POINT.store(pack_point((info.pt.x, info.pt.y)), Ordering::SeqCst);
                        unsafe {
                            let _ = PostMessageW(
                                target,
                                WM_APP_OVERLAY_PICK,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                        return LRESULT(1);
                    }
                    WM_RBUTTONDOWN => {
                        unsafe {
                            let _ = PostMessageW(
                                target,
                                WM_APP_OVERLAY_CANCEL,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                        return LRESULT(1);
                    }
                    _ => {}
                }
            }
        }
        unsafe { CallNextHookEx(HHOOK(std::ptr::null_mut()), code, wparam, lparam) }
    }

    unsafe extern "system" fn keyboard_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && lparam.0 != 0 {
            let message = wparam.0 as u32;
            if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
                let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
                if info.vkCode == VK_ESCAPE.0 as u32 {
                    let active = ACTIVE_OVERLAY.load(Ordering::SeqCst);
                    if active != 0 {
                        unsafe {
                            let _ = PostMessageW(
                                HWND(active as *mut c_void),
                                WM_APP_OVERLAY_CANCEL,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                        return LRESULT(1);
                    }
                }
            }
        }
        unsafe { CallNextHookEx(HHOOK(std::ptr::null_mut()), code, wparam, lparam) }
    }

    fn register_overlay_class(hinstance: HINSTANCE) {
        let cursor = unsafe { LoadCursorW(HINSTANCE::default(), IDC_CROSS) }.unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(overlay_wndproc),
            hInstance: hinstance,
            hCursor: cursor,
            lpszClassName: w!("MrPickerOverlayWindow"),
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassExW(&class);
        }
    }

    fn cursor_position() -> Result<(i32, i32), OverlayError> {
        let mut point = POINT::default();
        unsafe { GetCursorPos(&mut point) }.map_err(|error| stage("cursor", error.code().0 as u32))?;
        Ok((point.x, point.y))
    }

    fn overlay_ex_style() -> WINDOW_EX_STYLE {
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE
    }

    fn run_message_loop(runtime_ptr: *mut OverlayRuntime) {
        loop {
            if unsafe { (*runtime_ptr).done } {
                break;
            }
            let mut message = MSG::default();
            let result = unsafe { GetMessageW(&mut message, HWND::default(), 0, 0) };
            if result.0 == 0 {
                unsafe {
                    PostQuitMessage(0);
                    (*runtime_ptr).cancel();
                }
                break;
            }
            if result.0 < 0 {
                unsafe {
                    (*runtime_ptr).cancel();
                }
                break;
            }
            unsafe {
                let _ = TranslateMessage(&message);
                let _ = DispatchMessageW(&message);
            }
        }
    }

    /// Captures the desktop on a worker thread, shows the non-activating
    /// overlay, pumps input until a click/cancel, and always removes hooks.
    pub fn pick_once(default_format: ColorFormat) -> Result<PickOutcome, OverlayError> {
        let frame = std::thread::spawn(crate::capture::capture_virtual_screen)
            .join()
            .map_err(|_| OverlayError::CaptureWorker)?
            .map_err(OverlayError::Capture)?;
        let virtual_rect =
            Rect::from_virtual(frame.screen).ok_or(OverlayError::InvalidBounds)?;

        let hinstance: HINSTANCE = unsafe { GetModuleHandleW(None) }
            .map_err(|error| stage("module handle", error.code().0 as u32))?
            .into();
        register_overlay_class(hinstance);

        let mut dim_surface = LayeredSurface::create(virtual_rect.width, virtual_rect.height)?;
        dim_bgra(frame.bytes(), dim_surface.pixels(), DIM_PERCENT);
        let mut loupe_surface = LoupeSurface::new()?;
        let initial_cursor = cursor_position()?;
        let initial_color = frame.sample_or_black(initial_cursor.0, initial_cursor.1);
        let initial_label = format_color(initial_color, default_format);
        loupe_surface.render(
            &frame,
            initial_cursor,
            initial_color,
            &initial_label,
            None,
        );
        let initial_position = clamp_loupe_position(
            initial_cursor,
            (PANEL_W, PANEL_H),
            virtual_rect,
            LOUPE_GAP,
        );

        let runtime = Box::new(OverlayRuntime {
            frame,
            virtual_rect,
            dim_hwnd: HWND::default(),
            loupe_hwnd: HWND::default(),
            dim_surface,
            loupe_surface,
            hooks: None,
            pending_cursor: initial_cursor,
            rendered_cursor: initial_cursor,
            last_render: Instant::now(),
            timer_active: false,
            default_format,
            confirmation_active: false,
            done: false,
            outcome: None,
        });
        let runtime_ptr = Box::into_raw(runtime);

        let result = (|| -> Result<(), OverlayError> {
            let runtime = unsafe { &mut *runtime_ptr };
            let params = runtime_ptr as *const c_void;
            let dim = unsafe {
                CreateWindowExW(
                    overlay_ex_style(),
                    w!("MrPickerOverlayWindow"),
                    w!("mrpicker overlay"),
                    WS_POPUP,
                    virtual_rect.left,
                    virtual_rect.top,
                    virtual_rect.width,
                    virtual_rect.height,
                    HWND::default(),
                    HMENU::default(),
                    hinstance,
                    Some(params),
                )
            }
            .map_err(|error| stage("create dim window", error.code().0 as u32))?;
            runtime.dim_hwnd = dim;

            let loupe = unsafe {
                CreateWindowExW(
                    overlay_ex_style(),
                    w!("MrPickerOverlayWindow"),
                    w!("mrpicker loupe"),
                    WS_POPUP,
                    initial_position.0,
                    initial_position.1,
                    PANEL_W,
                    PANEL_H,
                    HWND::default(),
                    HMENU::default(),
                    hinstance,
                    Some(params),
                )
            }
            .map_err(|error| stage("create loupe window", error.code().0 as u32))?;
            runtime.loupe_hwnd = loupe;

            MOVE_POSTED.store(false, Ordering::SeqCst);
            ACTIVE_OVERLAY.store(runtime.dim_hwnd.0 as isize, Ordering::SeqCst);
            let hooks = HookGuard::install(hinstance)?;
            runtime.hooks = Some(hooks);

            runtime.dim_surface.present(
                runtime.dim_hwnd,
                (virtual_rect.left, virtual_rect.top),
                (virtual_rect.width, virtual_rect.height),
            )?;
            runtime
                .loupe_surface
                .present(runtime.loupe_hwnd, initial_position)?;

            unsafe {
                let _ = ShowWindow(runtime.dim_hwnd, SW_SHOWNOACTIVATE);
                let _ = ShowWindow(runtime.loupe_hwnd, SW_SHOWNOACTIVATE);
            }

            run_message_loop(runtime_ptr);
            Ok(())
        })();

        let runtime = unsafe { &mut *runtime_ptr };
        runtime.shutdown();
        let outcome = runtime.outcome.unwrap_or(PickOutcome::Cancelled);
        unsafe {
            drop(Box::from_raw(runtime_ptr));
        }
        result?;
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loupe_flips_and_clamps_around_cursor() {
        let bounds = Rect::new(0, 0, 1920, 1080).unwrap();
        assert_eq!(
            clamp_loupe_position((100, 100), (176, 212), bounds, 16),
            (116, 116)
        );
        assert_eq!(
            clamp_loupe_position((1900, 1070), (176, 212), bounds, 16),
            (1708, 842)
        );
        assert_eq!(
            clamp_loupe_position((1900, 100), (176, 212), bounds, 16),
            (1708, 116)
        );
        assert_eq!(
            clamp_loupe_position((100, 1070), (176, 212), bounds, 16),
            (116, 842)
        );
    }

    #[test]
    fn loupe_position_handles_negative_multi_monitor_origins() {
        let bounds = Rect::new(-1920, -200, 3840, 1280).unwrap();
        assert_eq!(
            clamp_loupe_position((-10, -10), (176, 212), bounds, 16),
            (6, 6)
        );
        assert_eq!(
            clamp_loupe_position((-1920, -200), (176, 212), bounds, 16),
            (-1904, -184)
        );
        assert_eq!(
            clamp_loupe_position((-1, 1079), (176, 212), bounds, 16),
            (15, 851)
        );
        assert_eq!(
            clamp_loupe_position((1919, 1079), (176, 212), bounds, 16),
            (1727, 851)
        );
    }

    #[test]
    fn loupe_clamps_inside_tiny_bounds() {
        let bounds = Rect::new(10, 20, 100, 100).unwrap();
        assert_eq!(
            clamp_loupe_position((50, 50), (176, 212), bounds, 16),
            (10, 20)
        );
    }

    #[test]
    fn grid_cells_map_around_cursor() {
        assert_eq!(grid_screen_point((100, 200), 0, 0, GRID_RADIUS), (94, 194));
        assert_eq!(
            grid_screen_point((100, 200), GRID_RADIUS, GRID_RADIUS, GRID_RADIUS),
            (100, 200)
        );
        assert_eq!(grid_screen_point((100, 200), 12, 12, GRID_RADIUS), (106, 206));
    }

    #[test]
    fn frame_throttle_never_exceeds_60fps_and_renders_final_position() {
        assert_eq!(frame_action(100, false), FrameAction::Idle);
        assert_eq!(frame_action(0, true), FrameAction::Schedule(16));
        assert_eq!(frame_action(15, true), FrameAction::Schedule(1));
        assert_eq!(frame_action(16, true), FrameAction::Render);
        assert_eq!(frame_action(200, true), FrameAction::Render);
    }

    #[test]
    fn point_packing_roundtrips_negative_coordinates() {
        for point in [(0, 0), (-1920, -200), (1919, 1079), (-1, -1)] {
            assert_eq!(unpack_point(pack_point(point)), point);
        }
        assert_eq!(pack_point((1, 2)), (1i64 << 32) | 2);
    }

    #[test]
    fn hook_tracker_prevents_double_install_and_drains_once() {
        let mut tracker = HookTracker::default();
        assert!(!tracker.is_active());
        assert!(tracker.add_mouse(11));
        assert!(!tracker.add_mouse(22));
        assert_eq!(tracker.mouse(), Some(11));
        assert!(tracker.is_active());
        assert!(tracker.add_keyboard(33));
        assert!(!tracker.add_keyboard(44));
        assert_eq!(tracker.keyboard(), Some(33));
        assert_eq!(tracker.drain(), vec![11, 33]);
        assert!(!tracker.is_active());
        assert_eq!(tracker.drain(), Vec::<usize>::new());
        assert_eq!(tracker.remove_mouse(), None);
        assert_eq!(tracker.remove_keyboard(), None);
    }

    #[test]
    fn hook_tracker_removes_mouse_and_keyboard_independently() {
        let mut tracker = HookTracker::default();
        assert!(tracker.add_mouse(5));
        assert!(tracker.add_keyboard(6));
        assert_eq!(tracker.remove_mouse(), Some(5));
        assert_eq!(tracker.mouse(), None);
        assert_eq!(tracker.keyboard(), Some(6));
        assert!(tracker.is_active());
        assert_eq!(tracker.remove_keyboard(), Some(6));
        assert!(!tracker.is_active());
    }

    #[test]
    fn dim_bgra_darkens_three_channels_and_sets_alpha() {
        let source = [200u8, 100, 50, 0];
        let mut destination = [0u8; 4];
        dim_bgra(&source, &mut destination, 55);
        assert_eq!(destination, [110, 55, 27, 255]);
        dim_bgra(&source, &mut destination, 200);
        assert_eq!(destination, [200, 100, 50, 255]);
    }

    #[test]
    fn fill_bgra_rect_writes_bgra_and_clips() {
        let stride = 4 * 4;
        let mut pixels = vec![0u8; stride * 3];
        fill_bgra_rect(&mut pixels, stride, 1, 1, 2, 2, Rgb::new(10, 20, 30));
        assert_eq!(&pixels[(stride + 4)..(stride + 8)], &[30, 20, 10, 255]);
        assert_eq!(&pixels[(2 * stride + 8)..(2 * stride + 12)], &[30, 20, 10, 255]);
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);

        // Clipping at the right/bottom edges must not panic or overflow.
        fill_bgra_rect(&mut pixels, stride, 3, 2, 10, 10, Rgb::new(1, 2, 3));
        assert_eq!(&pixels[(2 * stride + 12)..(2 * stride + 16)], &[3, 2, 1, 255]);
        fill_bgra_rect(&mut pixels, stride, -5, -5, 2, 2, Rgb::new(9, 9, 9));
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
    }
}

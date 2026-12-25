//! Virtual-desktop capture (GDI BitBlt into a top-down 32-bit DIB) and pure
//! screen-coordinate sampling.

use crate::color::Rgb;
use std::fmt;

/// Physical-pixel rectangle of the whole virtual desktop (negative origins
/// allowed on multi-monitor layouts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtualScreen {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl VirtualScreen {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Option<Self> {
        if width > 0 && height > 0 {
            Some(Self {
                x,
                y,
                width,
                height,
            })
        } else {
            None
        }
    }

    pub fn right(&self) -> i32 {
        self.x.saturating_add(self.width)
    }

    pub fn bottom(&self) -> i32 {
        self.y.saturating_add(self.height)
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }

    fn expected_len(&self) -> Option<usize> {
        let w = usize::try_from(self.width).ok()?;
        let h = usize::try_from(self.height).ok()?;
        w.checked_mul(h)?.checked_mul(4)
    }

    /// Byte offset (BGRA, 4 bytes per pixel) of screen coordinate `(x, y)` in
    /// a top-down buffer covering this virtual screen.
    pub fn bgra_offset(&self, x: i32, y: i32) -> Option<usize> {
        if !self.contains(x, y) {
            return None;
        }
        let col = usize::try_from(x.checked_sub(self.x)?).ok()?;
        let row = usize::try_from(y.checked_sub(self.y)?).ok()?;
        let width = usize::try_from(self.width).ok()?;
        row.checked_mul(width)?.checked_add(col)?.checked_mul(4)
    }
}

/// A captured frame in top-down BGRA byte order (as produced by GDI).
#[derive(Debug, Clone)]
pub struct Frame {
    pub screen: VirtualScreen,
    bytes: Vec<u8>,
}

impl Frame {
    pub fn from_bgra(screen: VirtualScreen, bytes: Vec<u8>) -> Option<Self> {
        let expected = screen.expected_len()?;
        if bytes.len() != expected {
            return None;
        }
        Some(Self { screen, bytes })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Samples the pixel at physical screen coordinate `(x, y)`.
    pub fn sample(&self, x: i32, y: i32) -> Option<Rgb> {
        let offset = self.screen.bgra_offset(x, y)?;
        let pixel = self.bytes.get(offset..offset.checked_add(4)?)?;
        Some(Rgb::new(pixel[2], pixel[1], pixel[0]))
    }

    pub fn sample_or_black(&self, x: i32, y: i32) -> Rgb {
        self.sample(x, y).unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureError {
    InvalidVirtualScreen,
    ScreenDc,
    MemoryDc,
    DibSection(u32),
    BitBlt(u32),
    NullBits,
}

impl fmt::Display for CaptureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CaptureError::InvalidVirtualScreen => f.write_str("virtual screen has no area"),
            CaptureError::ScreenDc => f.write_str("could not obtain the screen device context"),
            CaptureError::MemoryDc => f.write_str("could not create a memory device context"),
            CaptureError::DibSection(code) => {
                write!(f, "could not create the capture bitmap (error {code})")
            }
            CaptureError::BitBlt(code) => write!(f, "BitBlt of the virtual desktop failed (error {code})"),
            CaptureError::NullBits => f.write_str("capture bitmap has no pixel storage"),
        }
    }
}

impl std::error::Error for CaptureError {}

pub fn virtual_screen_from_metrics(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<VirtualScreen, CaptureError> {
    VirtualScreen::new(x, y, width, height).ok_or(CaptureError::InvalidVirtualScreen)
}

#[cfg(windows)]
fn capture_virtual_screen_impl() -> Result<Frame, CaptureError> {
    use windows::Win32::Foundation::{HANDLE, HWND};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleDC,
        CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HDC, HGDIOBJ, ReleaseDC,
        ROP_CODE, SRCCOPY, SelectObject,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
        SM_YVIRTUALSCREEN,
    };

    let metrics = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    };
    let screen = virtual_screen_from_metrics(metrics.0, metrics.1, metrics.2, metrics.3)?;

    struct ScreenDc {
        hwnd: HWND,
        hdc: HDC,
    }
    impl Drop for ScreenDc {
        fn drop(&mut self) {
            unsafe {
                ReleaseDC(self.hwnd, self.hdc);
            }
        }
    }
    struct MemDc(HDC);
    impl Drop for MemDc {
        fn drop(&mut self) {
            unsafe {
                let _ = DeleteDC(self.0);
            }
        }
    }
    struct Dib {
        hdc: HDC,
        bitmap: HGDIOBJ,
        old: HGDIOBJ,
    }
    impl Drop for Dib {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.hdc, self.old);
                let _ = DeleteObject(self.bitmap);
            }
        }
    }

    let screen_hdc = unsafe { GetDC(HWND::default()) };
    if screen_hdc.0.is_null() {
        return Err(CaptureError::ScreenDc);
    }
    let screen_dc = ScreenDc {
        hwnd: HWND::default(),
        hdc: screen_hdc,
    };

    let mem_hdc = unsafe { CreateCompatibleDC(screen_dc.hdc) };
    if mem_hdc.0.is_null() {
        return Err(CaptureError::MemoryDc);
    }
    let mem_dc = MemDc(mem_hdc);

    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: screen.width,
            biHeight: -screen.height, // top-down rows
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
    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let bitmap = unsafe {
        CreateDIBSection(
            mem_dc.0,
            &info,
            DIB_RGB_COLORS,
            &mut bits,
            HANDLE::default(),
            0,
        )
    }
    .map_err(|error| CaptureError::DibSection(error.code().0 as u32))?;

    let old = unsafe { SelectObject(mem_dc.0, bitmap) };
    let _dib = Dib {
        hdc: mem_dc.0,
        bitmap: HGDIOBJ(bitmap.0),
        old,
    };

    let rop = ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0);
    unsafe {
        BitBlt(
            mem_dc.0,
            0,
            0,
            screen.width,
            screen.height,
            screen_dc.hdc,
            screen.x,
            screen.y,
            rop,
        )
    }
    .map_err(|error| CaptureError::BitBlt(error.code().0 as u32))?;

    if bits.is_null() {
        return Err(CaptureError::NullBits);
    }
    let len = screen
        .expected_len()
        .ok_or(CaptureError::InvalidVirtualScreen)?;
    let mut bytes = vec![0u8; len];
    unsafe {
        std::ptr::copy_nonoverlapping(bits as *const u8, bytes.as_mut_ptr(), len);
    }
    Frame::from_bgra(screen, bytes).ok_or(CaptureError::InvalidVirtualScreen)
}

/// Captures the full virtual desktop once. Intended to run on a worker thread
/// so the hotkey path stays responsive.
pub fn capture_virtual_screen() -> Result<Frame, CaptureError> {
    #[cfg(windows)]
    {
        capture_virtual_screen_impl()
    }
    #[cfg(not(windows))]
    {
        Err(CaptureError::InvalidVirtualScreen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bgra(r: u8, g: u8, b: u8) -> [u8; 4] {
        [b, g, r, 0]
    }

    #[test]
    fn metrics_require_positive_size_and_allow_negative_origin() {
        assert_eq!(
            virtual_screen_from_metrics(-1920, -200, 3840, 1280).unwrap(),
            VirtualScreen {
                x: -1920,
                y: -200,
                width: 3840,
                height: 1280,
            }
        );
        assert_eq!(
            virtual_screen_from_metrics(0, 0, 0, 10),
            Err(CaptureError::InvalidVirtualScreen)
        );
        assert_eq!(
            virtual_screen_from_metrics(0, 0, 10, -1),
            Err(CaptureError::InvalidVirtualScreen)
        );
    }

    #[test]
    fn synthetic_3x2_buffer_samples_with_negative_origin_mapping() {
        let screen = VirtualScreen::new(-2, -1, 3, 2).unwrap();
        let mut bytes = Vec::new();
        // Row y = -1: (-2,-1)=red, (-1,-1)=green, (0,-1)=blue
        // Row y =  0: (-2, 0)=white, (-1,0)=black, (0,0)=(1,2,3)
        for pixel in [
            bgra(255, 0, 0),
            bgra(0, 255, 0),
            bgra(0, 0, 255),
            bgra(255, 255, 255),
            bgra(0, 0, 0),
            bgra(1, 2, 3),
        ] {
            bytes.extend_from_slice(&pixel);
        }
        let frame = Frame::from_bgra(screen, bytes).unwrap();

        assert_eq!(frame.sample(-2, -1), Some(Rgb::new(255, 0, 0)));
        assert_eq!(frame.sample(-1, -1), Some(Rgb::new(0, 255, 0)));
        assert_eq!(frame.sample(0, -1), Some(Rgb::new(0, 0, 255)));
        assert_eq!(frame.sample(-2, 0), Some(Rgb::new(255, 255, 255)));
        assert_eq!(frame.sample(-1, 0), Some(Rgb::new(0, 0, 0)));
        assert_eq!(frame.sample(0, 0), Some(Rgb::new(1, 2, 3)));

        assert_eq!(frame.sample(-3, -1), None);
        assert_eq!(frame.sample(1, 0), None);
        assert_eq!(frame.sample(0, 1), None);
        assert_eq!(screen.bgra_offset(-2, -1), Some(0));
        assert_eq!(screen.bgra_offset(0, 0), Some(20));
        assert_eq!(screen.bgra_offset(0, 1), None);
    }

    #[test]
    fn frame_rejects_wrong_sized_buffers_without_panicking() {
        let screen = VirtualScreen::new(0, 0, 3, 2).unwrap();
        assert!(Frame::from_bgra(screen, vec![0; 23]).is_none());
        assert!(Frame::from_bgra(screen, vec![0; 25]).is_none());
        assert!(Frame::from_bgra(screen, vec![0; 24]).is_some());
    }
}

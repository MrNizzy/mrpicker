//! Clipboard writing of `CF_UNICODETEXT` with a bounded `OpenClipboard`
//! retry loop.

use std::fmt;

pub const MAX_OPEN_ATTEMPTS: u32 = 5;
pub const RETRY_DELAY_MS: u32 = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryDecision {
    Retry(u32),
    GiveUp,
}

/// Pure retry decision after failed attempt `attempt` (0-based).
pub fn retry_decision(attempt: u32) -> RetryDecision {
    if attempt < MAX_OPEN_ATTEMPTS.saturating_sub(1) {
        RetryDecision::Retry(RETRY_DELAY_MS)
    } else {
        RetryDecision::GiveUp
    }
}

pub fn total_retry_wait_ms() -> u32 {
    (MAX_OPEN_ATTEMPTS.saturating_sub(1)) * RETRY_DELAY_MS
}

/// Runs `try_open` up to `MAX_OPEN_ATTEMPTS` times, waiting according to
/// `retry_decision` between attempts. Returns `true` as soon as it succeeds.
pub fn open_with_retry<F, S>(mut try_open: F, mut wait: S) -> bool
where
    F: FnMut() -> bool,
    S: FnMut(u32),
{
    for attempt in 0..MAX_OPEN_ATTEMPTS {
        if try_open() {
            return true;
        }
        if let RetryDecision::Retry(ms) = retry_decision(attempt) {
            wait(ms);
        }
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardError {
    OpenFailed { attempts: u32, code: u32 },
    EmptyFailed(u32),
    AllocateFailed(u32),
    LockFailed,
    SetFailed(u32),
    ReadFailed(u32),
    Unsupported,
}

impl fmt::Display for ClipboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClipboardError::OpenFailed { attempts, code } => write!(
                f,
                "clipboard is busy after {attempts} attempts (error {code})"
            ),
            ClipboardError::EmptyFailed(code) => {
                write!(f, "could not clear the clipboard (error {code})")
            }
            ClipboardError::AllocateFailed(code) => {
                write!(f, "could not allocate clipboard memory (error {code})")
            }
            ClipboardError::LockFailed => f.write_str("could not lock clipboard memory"),
            ClipboardError::SetFailed(code) => {
                write!(f, "could not set clipboard text (error {code})")
            }
            ClipboardError::ReadFailed(code) => {
                write!(f, "could not read the clipboard (error {code})")
            }
            ClipboardError::Unsupported => f.write_str("clipboard is only supported on Windows"),
        }
    }
}

impl std::error::Error for ClipboardError {}

#[cfg(not(windows))]
pub fn write_text(text: &str) -> Result<(), ClipboardError> {
    let _ = text;
    Err(ClipboardError::Unsupported)
}

#[cfg(windows)]
mod platform {
    use super::{
        ClipboardError, MAX_OPEN_ATTEMPTS, open_with_retry,
    };
    use std::time::Duration;
    use windows::Win32::Foundation::{HANDLE, HGLOBAL, GlobalFree, HWND};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
    };
    use windows::Win32::System::Memory::{
        GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
    };

    // Win32 standard clipboard format `CF_UNICODETEXT`.
    const CF_UNICODETEXT: u32 = 13;

    fn open_clipboard() -> Result<(), ClipboardError> {
        let mut last_code = 0u32;
        let opened = open_with_retry(
            || match unsafe { OpenClipboard(HWND::default()) } {
                Ok(()) => true,
                Err(error) => {
                    last_code = error.code().0 as u32;
                    false
                }
            },
            |ms| std::thread::sleep(Duration::from_millis(u64::from(ms))),
        );
        if opened {
            Ok(())
        } else {
            Err(ClipboardError::OpenFailed {
                attempts: MAX_OPEN_ATTEMPTS,
                code: last_code,
            })
        }
    }

    struct ClipboardGuard;

    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }

    /// Owns a `GlobalAlloc` handle and its lock state; frees the handle on
    /// drop unless ownership was transferred to the clipboard.
    struct GlobalMemory {
        handle: HGLOBAL,
        locked: bool,
        owned: bool,
    }

    impl GlobalMemory {
        fn allocate(bytes: usize) -> Result<Self, ClipboardError> {
            let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes) }
                .map_err(|error| ClipboardError::AllocateFailed(error.code().0 as u32))?;
            Ok(Self {
                handle,
                locked: false,
                owned: true,
            })
        }

        fn lock(&mut self) -> Result<*mut u16, ClipboardError> {
            let pointer = unsafe { GlobalLock(self.handle) } as *mut u16;
            if pointer.is_null() {
                return Err(ClipboardError::LockFailed);
            }
            self.locked = true;
            Ok(pointer)
        }

        fn unlock(&mut self) {
            if self.locked {
                unsafe {
                    let _ = GlobalUnlock(self.handle);
                }
                self.locked = false;
            }
        }

        fn transfer(&mut self) {
            self.owned = false;
        }
    }

    impl Drop for GlobalMemory {
        fn drop(&mut self) {
            self.unlock();
            if self.owned {
                unsafe {
                    let _ = GlobalFree(self.handle);
                }
            }
        }
    }

    pub fn write_text(text: &str) -> Result<(), ClipboardError> {
        open_clipboard()?;
        let _clipboard = ClipboardGuard;
        unsafe { EmptyClipboard() }
            .map_err(|error| ClipboardError::EmptyFailed(error.code().0 as u32))?;

        let mut wide: Vec<u16> = text.encode_utf16().collect();
        wide.push(0);
        let bytes = wide.len() * std::mem::size_of::<u16>();
        let mut memory = GlobalMemory::allocate(bytes)?;
        {
            let pointer = memory.lock()?;
            unsafe {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), pointer, wide.len());
            }
            memory.unlock();
        }
        match unsafe { SetClipboardData(CF_UNICODETEXT, HANDLE(memory.handle.0)) } {
            Ok(_) => {
                memory.transfer();
                Ok(())
            }
            Err(error) => Err(ClipboardError::SetFailed(error.code().0 as u32)),
        }
    }

    pub fn read_text() -> Result<String, ClipboardError> {
        open_clipboard()?;
        let _clipboard = ClipboardGuard;
        let handle = unsafe { GetClipboardData(CF_UNICODETEXT) }
            .map_err(|error| ClipboardError::ReadFailed(error.code().0 as u32))?;
        let hglobal = HGLOBAL(handle.0);
        let bytes = unsafe { GlobalSize(hglobal) };
        if bytes < 2 {
            return Ok(String::new());
        }
        let pointer = unsafe { GlobalLock(hglobal) } as *const u16;
        if pointer.is_null() {
            return Err(ClipboardError::LockFailed);
        }
        let units = bytes / std::mem::size_of::<u16>();
        let slice = unsafe { std::slice::from_raw_parts(pointer, units) };
        let len = slice
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(units);
        let text = String::from_utf16_lossy(&slice[..len]);
        unsafe {
            let _ = GlobalUnlock(hglobal);
        }
        Ok(text)
    }
}

#[cfg(windows)]
pub use platform::write_text;

#[cfg(not(windows))]
pub fn read_text() -> Result<String, ClipboardError> {
    Err(ClipboardError::Unsupported)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_decision_stops_at_last_attempt() {
        assert_eq!(retry_decision(0), RetryDecision::Retry(25));
        assert_eq!(retry_decision(1), RetryDecision::Retry(25));
        assert_eq!(retry_decision(2), RetryDecision::Retry(25));
        assert_eq!(retry_decision(3), RetryDecision::Retry(25));
        assert_eq!(retry_decision(4), RetryDecision::GiveUp);
        assert_eq!(retry_decision(99), RetryDecision::GiveUp);
    }

    #[test]
    fn retry_budget_stays_under_200ms() {
        assert_eq!(total_retry_wait_ms(), 100);
        assert!(total_retry_wait_ms() < 200);
        assert_eq!(MAX_OPEN_ATTEMPTS, 5);
    }

    #[test]
    fn open_with_retry_stops_on_first_success() {
        let mut calls = 0;
        let mut waits = Vec::new();
        let opened = open_with_retry(
            || {
                calls += 1;
                calls == 3
            },
            |ms| waits.push(ms),
        );
        assert!(opened);
        assert_eq!(calls, 3);
        assert_eq!(waits, vec![25, 25]);
    }

    #[test]
    fn open_with_retry_gives_up_after_five_attempts() {
        let mut calls = 0;
        let mut waits = Vec::new();
        let opened = open_with_retry(
            || {
                calls += 1;
                false
            },
            |ms| waits.push(ms),
        );
        assert!(!opened);
        assert_eq!(calls, 5);
        assert_eq!(waits, vec![25, 25, 25, 25]);
    }

    #[test]
    fn open_with_retry_succeeds_immediately_without_waiting() {
        let mut waits = Vec::new();
        let opened = open_with_retry(|| true, |ms| waits.push(ms));
        assert!(opened);
        assert!(waits.is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn clipboard_roundtrips_text_when_available() {
        use std::sync::mpsc;
        use std::time::Duration;

        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = write_text("#112233").and_then(|()| platform::read_text());
            let _ = sender.send(result);
        });
        match receiver.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(text)) => assert_eq!(text, "#112233"),
            Ok(Err(ClipboardError::OpenFailed { .. })) | Err(_) => {
                eprintln!("skipping clipboard smoke test: clipboard unavailable");
            }
            Ok(Err(error)) => panic!("clipboard roundtrip failed: {error}"),
        }
    }
}

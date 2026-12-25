//! Single-instance IPC: remote command encoding, reply rules and Win32 transport.

use crate::args::{OpenReply, Remote, pack_version, reply_to_open};

pub const REMOTE_REPLY_KEEP_RUNNING: isize = 0;
pub const REMOTE_REPLY_TAKEOVER: isize = 1;

pub const REMOTE_COMMAND_OPEN: u32 = 1;
pub const REMOTE_COMMAND_PICK: u32 = 2;
pub const REMOTE_COMMAND_SETTINGS: u32 = 3;
pub const REMOTE_COMMAND_QUIT: u32 = 4;
pub const REMOTE_COMMAND_UNINSTALL: u32 = 5;
pub const REMOTE_COMMAND_RESIDENT: u32 = 6;

pub const REMOTE_TIMEOUT_MS: u32 = 2000;
pub const SHUTDOWN_WAIT_MS: u64 = 3000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteAction {
    Exit { handover: bool },
    Pick,
    Settings,
    Stay,
}

impl RemoteAction {
    pub fn reply_code(self) -> isize {
        match self {
            RemoteAction::Exit { handover: true } => REMOTE_REPLY_TAKEOVER,
            _ => REMOTE_REPLY_KEEP_RUNNING,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenSenderAction {
    TakeOver,
    StayDone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendOutcome {
    Replied(isize),
    NoInstance,
    Failed(u32),
}

pub fn encode_remote_command(command: Remote) -> u32 {
    match command {
        Remote::Open => REMOTE_COMMAND_OPEN,
        Remote::Pick => REMOTE_COMMAND_PICK,
        Remote::Settings => REMOTE_COMMAND_SETTINGS,
        Remote::Resident => REMOTE_COMMAND_RESIDENT,
        Remote::Quit => REMOTE_COMMAND_QUIT,
        Remote::Uninstall => REMOTE_COMMAND_UNINSTALL,
    }
}

pub fn decode_remote_command(code: u32) -> Option<Remote> {
    match code {
        REMOTE_COMMAND_OPEN => Some(Remote::Open),
        REMOTE_COMMAND_PICK => Some(Remote::Pick),
        REMOTE_COMMAND_SETTINGS => Some(Remote::Settings),
        REMOTE_COMMAND_RESIDENT => Some(Remote::Resident),
        REMOTE_COMMAND_QUIT => Some(Remote::Quit),
        REMOTE_COMMAND_UNINSTALL => Some(Remote::Uninstall),
        _ => None,
    }
}

pub fn resolve_remote(
    command: Remote,
    running_version: u32,
    sender_version: u32,
) -> RemoteAction {
    match command {
        Remote::Open => {
            if reply_to_open(running_version, sender_version) == OpenReply::Quit {
                RemoteAction::Exit { handover: true }
            } else {
                // A second Open brings the running instance's settings window forward.
                RemoteAction::Settings
            }
        }
        Remote::Pick => RemoteAction::Pick,
        Remote::Settings => RemoteAction::Settings,
        Remote::Resident => {
            if reply_to_open(running_version, sender_version) == OpenReply::Quit {
                RemoteAction::Exit { handover: true }
            } else {
                RemoteAction::Stay
            }
        }
        Remote::Quit | Remote::Uninstall => RemoteAction::Exit { handover: false },
    }
}

pub fn follow_open_reply(reply: isize) -> OpenSenderAction {
    if reply == REMOTE_REPLY_TAKEOVER {
        OpenSenderAction::TakeOver
    } else {
        OpenSenderAction::StayDone
    }
}

pub fn current_packed_version() -> u32 {
    pack_version(env!("CARGO_PKG_VERSION"))
}

pub fn multi_instance_enabled() -> bool {
    std::env::var("MRPICKER_MULTI_INSTANCE")
        .map(|value| value == "1")
        .unwrap_or(false)
}

#[cfg(windows)]
pub use platform::{send_remote, wait_for_host_gone};

#[cfg(windows)]
mod platform {
    use super::{
        REMOTE_TIMEOUT_MS, Remote, SendOutcome, encode_remote_command,
    };
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{GetLastError, HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, FindWindowExW, FindWindowW, GetWindowThreadProcessId,
        HWND_MESSAGE, SMTO_ABORTIFHUNG, SMTO_BLOCK, SendMessageTimeoutW,
    };
    use windows::core::PCWSTR;

    fn find_host_window() -> Option<HWND> {
        let class_wide = crate::host::host_class_wide();
        let class = PCWSTR(class_wide.as_ptr());
        unsafe {
            if let Ok(hwnd) = FindWindowW(class, PCWSTR::null()) {
                return Some(hwnd);
            }
            FindWindowExW(
                HWND_MESSAGE,
                HWND::default(),
                class,
                PCWSTR::null(),
            )
            .ok()
        }
    }

    pub fn host_running() -> bool {
        find_host_window().is_some()
    }

    pub fn send_remote(command: Remote, sender_version: u32) -> SendOutcome {
        let Some(hwnd) = find_host_window() else {
            return SendOutcome::NoInstance;
        };
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
        }
        if pid != 0 {
            let _ = unsafe { AllowSetForegroundWindow(pid) };
        }
        let mut result: usize = 0;
        let delivered = unsafe {
            SendMessageTimeoutW(
                hwnd,
                crate::host::WM_APP_REMOTE,
                WPARAM(encode_remote_command(command) as usize),
                LPARAM(sender_version as isize),
                SMTO_ABORTIFHUNG | SMTO_BLOCK,
                REMOTE_TIMEOUT_MS,
                Some(&mut result),
            )
        };
        if delivered.0 == 0 {
            let code = unsafe { GetLastError().0 };
            SendOutcome::Failed(code)
        } else {
            SendOutcome::Replied(result as isize)
        }
    }

    pub fn wait_for_host_gone(timeout_ms: u64) -> bool {
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            if !host_running() {
                return true;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

#[cfg(not(windows))]
pub use fallback::{send_remote, wait_for_host_gone};

#[cfg(not(windows))]
mod fallback {
    use super::{Remote, SendOutcome};

    pub fn host_running() -> bool {
        false
    }

    pub fn send_remote(_command: Remote, _sender_version: u32) -> SendOutcome {
        SendOutcome::NoInstance
    }

    pub fn wait_for_host_gone(_timeout_ms: u64) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_command_codes_roundtrip_and_unknowns_are_rejected() {
        for command in [
            Remote::Open,
            Remote::Pick,
            Remote::Settings,
            Remote::Resident,
            Remote::Quit,
            Remote::Uninstall,
        ] {
            let code = encode_remote_command(command);
            assert_eq!(decode_remote_command(code), Some(command), "{command:?}");
        }
        assert_eq!(decode_remote_command(0), None);
        assert_eq!(decode_remote_command(99), None);
    }

    #[test]
    fn remote_resolution_reuses_open_reply_and_handover_rules() {
        let older = pack_version("1.2.3");
        let newer = pack_version("1.2.4");

        assert_eq!(
            resolve_remote(Remote::Open, older, newer),
            RemoteAction::Exit { handover: true }
        );
        assert_eq!(resolve_remote(Remote::Open, newer, older), RemoteAction::Settings);
        assert_eq!(resolve_remote(Remote::Open, older, older), RemoteAction::Settings);
        assert_eq!(resolve_remote(Remote::Pick, older, older), RemoteAction::Pick);
        assert_eq!(
            resolve_remote(Remote::Settings, older, newer),
            RemoteAction::Settings
        );
        assert_eq!(
            resolve_remote(Remote::Quit, older, newer),
            RemoteAction::Exit { handover: false }
        );
        assert_eq!(
            resolve_remote(Remote::Uninstall, older, newer),
            RemoteAction::Exit { handover: false }
        );
    }

    #[test]
    fn reply_codes_tell_an_open_sender_when_to_take_over() {
        let older = pack_version("1.2.3");
        let newer = pack_version("1.2.4");

        let takeover = resolve_remote(Remote::Open, older, newer);
        let stay = resolve_remote(Remote::Open, newer, older);
        let same = resolve_remote(Remote::Open, older, older);

        assert_eq!(takeover.reply_code(), REMOTE_REPLY_TAKEOVER);
        assert_eq!(stay.reply_code(), REMOTE_REPLY_KEEP_RUNNING);
        assert_eq!(same.reply_code(), REMOTE_REPLY_KEEP_RUNNING);

        assert_eq!(follow_open_reply(takeover.reply_code()), OpenSenderAction::TakeOver);
        assert_eq!(follow_open_reply(stay.reply_code()), OpenSenderAction::StayDone);
        assert_eq!(follow_open_reply(same.reply_code()), OpenSenderAction::StayDone);
        assert_eq!(follow_open_reply(42), OpenSenderAction::StayDone);

        // Cross-check the receiver decision against the shared args rule.
        assert_eq!(
            reply_to_open(older, newer) == OpenReply::Quit,
            matches!(takeover, RemoteAction::Exit { handover: true })
        );
    }

    #[test]
    fn resident_handover_asks_older_to_quit_and_never_evicts_newer() {
        let older = pack_version("1.2.3");
        let newer = pack_version("1.2.4");

        let takeover = resolve_remote(Remote::Resident, older, newer);
        assert_eq!(takeover, RemoteAction::Exit { handover: true });
        assert_eq!(takeover.reply_code(), REMOTE_REPLY_TAKEOVER);
        assert_eq!(follow_open_reply(takeover.reply_code()), OpenSenderAction::TakeOver);

        let stay = resolve_remote(Remote::Resident, newer, older);
        assert_eq!(stay, RemoteAction::Stay);
        assert_eq!(stay.reply_code(), REMOTE_REPLY_KEEP_RUNNING);
        assert_eq!(follow_open_reply(stay.reply_code()), OpenSenderAction::StayDone);

        let same = resolve_remote(Remote::Resident, older, older);
        assert_eq!(same, RemoteAction::Stay);
        assert_eq!(follow_open_reply(same.reply_code()), OpenSenderAction::StayDone);
    }
}

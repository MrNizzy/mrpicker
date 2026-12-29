//! Modeless settings window: a calm, custom-drawn card layout that follows
//! rustyfiles' look palette and keeps every setting keyboard-accessible.

use crate::color::Rgb;
use crate::format::{ColorFormat, format_samples};
use crate::history::HISTORY_LIMIT;
use crate::i18n::{self, Lang, LanguageChoice};

pub const CLIENT_W: i32 = 560;
pub const CLIENT_H: i32 = 700;

pub const FOCUS_RECORDER: usize = 0;
pub const FOCUS_FORMAT_HEX: usize = 1;
pub const FOCUS_FORMAT_RGB: usize = 2;
pub const FOCUS_FORMAT_HSL: usize = 3;
pub const FOCUS_AUTOSTART: usize = 4;
pub const FOCUS_LANG_SYSTEM: usize = 5;
pub const FOCUS_LANG_ENGLISH: usize = 6;
pub const FOCUS_LANG_SPANISH: usize = 7;
pub const FOCUS_LANG_KOREAN: usize = 8;
pub const FOCUS_CLEAR_HISTORY: usize = 9;
pub const CONTROL_COUNT: usize = 10;

pub const HISTORY_COLUMNS: usize = 5;
pub const HISTORY_ROWS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiRect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

impl UiRect {
    pub const fn new(left: i32, top: i32, width: i32, height: i32) -> Self {
        Self {
            left,
            top,
            width,
            height,
        }
    }

    pub const fn right(&self) -> i32 {
        self.left + self.width
    }

    pub const fn bottom(&self) -> i32 {
        self.top + self.height
    }

    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right() && y >= self.top && y < self.bottom()
    }
}

pub fn header_logo_rect() -> UiRect {
    UiRect::new(28, 5, 44, 44)
}

pub fn header_icon_rect() -> UiRect {
    UiRect::new(34, 11, 32, 32)
}

pub fn header_title_rect() -> UiRect {
    UiRect::new(84, 12, 440, 30)
}

pub fn header_subtitle_rect() -> UiRect {
    UiRect::new(84, 42, 440, 18)
}

pub fn header_accent_rect() -> UiRect {
    UiRect::new(28, 72, 44, 3)
}

pub fn header_line_rect() -> UiRect {
    UiRect::new(78, 73, 454, 1)
}

pub fn hotkey_card_rect() -> UiRect {
    UiRect::new(28, 84, 504, 98)
}

pub fn hotkey_title_rect() -> UiRect {
    UiRect::new(44, 94, 472, 16)
}

pub fn recorder_rect() -> UiRect {
    UiRect::new(44, 116, 472, 34)
}

pub fn hotkey_message_rect() -> UiRect {
    UiRect::new(44, 156, 472, 17)
}

pub fn format_card_rect() -> UiRect {
    UiRect::new(28, 192, 504, 148)
}

pub fn format_title_rect() -> UiRect {
    UiRect::new(44, 202, 472, 16)
}

pub fn format_row_rect(index: usize) -> UiRect {
    UiRect::new(44, 226 + index as i32 * 36, 324, 30)
}

pub fn format_indicator_rect(index: usize) -> UiRect {
    let row = format_row_rect(index);
    UiRect::new(row.left + 12, row.top + 8, 14, 14)
}

pub fn format_name_rect(index: usize) -> UiRect {
    let row = format_row_rect(index);
    UiRect::new(row.left + 34, row.top, 54, row.height)
}

pub fn format_sample_rect(index: usize) -> UiRect {
    let row = format_row_rect(index);
    UiRect::new(row.left + 94, row.top, row.width - 104, row.height)
}

pub fn format_preview_rect() -> UiRect {
    UiRect::new(384, 226, 132, 102)
}

pub fn behaviour_card_rect() -> UiRect {
    UiRect::new(28, 350, 246, 80)
}

pub fn behaviour_title_rect() -> UiRect {
    UiRect::new(44, 360, 214, 16)
}

pub fn toggle_rect() -> UiRect {
    UiRect::new(44, 388, 38, 22)
}

pub fn autostart_label_rect() -> UiRect {
    UiRect::new(90, 388, 168, 22)
}

pub fn autostart_hit_rect() -> UiRect {
    UiRect::new(44, 382, 214, 34)
}

pub fn language_card_rect() -> UiRect {
    UiRect::new(286, 350, 246, 80)
}

pub fn language_title_rect() -> UiRect {
    UiRect::new(302, 360, 214, 16)
}

pub fn language_segment_rect(index: usize) -> UiRect {
    UiRect::new(302 + index as i32 * 54, 384, 52, 30)
}

pub fn history_card_rect() -> UiRect {
    UiRect::new(28, 440, 504, 164)
}

pub fn history_title_rect() -> UiRect {
    UiRect::new(44, 450, 240, 18)
}

pub fn clear_history_rect() -> UiRect {
    UiRect::new(440, 446, 76, 26)
}

pub fn history_grid_rect() -> UiRect {
    UiRect::new(44, 476, 472, 119)
}

pub fn history_tile_rect(index: usize) -> UiRect {
    let column = (index % HISTORY_COLUMNS) as i32;
    let row = (index / HISTORY_COLUMNS) as i32;
    UiRect::new(44 + column * 96, 476 + row * 31, 88, 26)
}

pub fn history_tile_swatch_rect(index: usize) -> UiRect {
    let tile = history_tile_rect(index);
    UiRect::new(tile.left + 7, tile.top + 6, 14, 14)
}

pub fn history_tile_label_rect(index: usize) -> UiRect {
    let tile = history_tile_rect(index);
    UiRect::new(tile.left + 27, tile.top, tile.width - 32, tile.height)
}

pub fn footer_line_rect() -> UiRect {
    UiRect::new(28, 612, 504, 1)
}

pub fn about_line_rect() -> UiRect {
    UiRect::new(28, 620, 504, 18)
}

pub fn about_desc_rect() -> UiRect {
    UiRect::new(28, 638, 504, 16)
}

pub fn status_line_rect() -> UiRect {
    UiRect::new(28, 660, 504, 18)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HitTarget {
    #[default]
    None,
    Control(usize),
    HistoryTile(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlAction {
    StartRecording,
    SetFormat(ColorFormat),
    ToggleAutostart,
    SetLanguage(LanguageChoice),
    ClearHistory,
    CopyHistory,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavAction {
    MoveFocus(usize),
    ChooseFormat { focus: usize, format: ColorFormat },
    ChooseLanguage { focus: usize, choice: LanguageChoice },
}

pub fn format_control_index(format: ColorFormat) -> usize {
    FOCUS_FORMAT_HEX
        + match format {
            ColorFormat::Hex => 0,
            ColorFormat::Rgb => 1,
            ColorFormat::Hsl => 2,
        }
}

pub fn format_for_control(index: usize) -> Option<ColorFormat> {
    match index {
        FOCUS_FORMAT_HEX => Some(ColorFormat::Hex),
        FOCUS_FORMAT_RGB => Some(ColorFormat::Rgb),
        FOCUS_FORMAT_HSL => Some(ColorFormat::Hsl),
        _ => None,
    }
}

pub fn language_control_index(choice: LanguageChoice) -> usize {
    FOCUS_LANG_SYSTEM
        + match choice {
            LanguageChoice::System => 0,
            LanguageChoice::English => 1,
            LanguageChoice::Spanish => 2,
            LanguageChoice::Korean => 3,
        }
}

pub fn language_for_control(index: usize) -> Option<LanguageChoice> {
    match index {
        FOCUS_LANG_SYSTEM => Some(LanguageChoice::System),
        FOCUS_LANG_ENGLISH => Some(LanguageChoice::English),
        FOCUS_LANG_SPANISH => Some(LanguageChoice::Spanish),
        FOCUS_LANG_KOREAN => Some(LanguageChoice::Korean),
        _ => None,
    }
}

pub fn hit_test(x: i32, y: i32, history_len: usize) -> HitTarget {
    if recorder_rect().contains(x, y) {
        return HitTarget::Control(FOCUS_RECORDER);
    }
    for index in 0..3 {
        if format_row_rect(index).contains(x, y) {
            return HitTarget::Control(FOCUS_FORMAT_HEX + index);
        }
    }
    if autostart_hit_rect().contains(x, y) {
        return HitTarget::Control(FOCUS_AUTOSTART);
    }
    for index in 0..4 {
        if language_segment_rect(index).contains(x, y) {
            return HitTarget::Control(FOCUS_LANG_SYSTEM + index);
        }
    }
    if clear_history_rect().contains(x, y) {
        return HitTarget::Control(FOCUS_CLEAR_HISTORY);
    }
    let visible = history_len.min(HISTORY_LIMIT);
    for index in 0..visible {
        if history_tile_rect(index).contains(x, y) {
            return HitTarget::HistoryTile(index);
        }
    }
    HitTarget::None
}

pub fn control_action(target: HitTarget) -> ControlAction {
    match target {
        HitTarget::Control(FOCUS_RECORDER) => ControlAction::StartRecording,
        HitTarget::Control(FOCUS_FORMAT_HEX) => ControlAction::SetFormat(ColorFormat::Hex),
        HitTarget::Control(FOCUS_FORMAT_RGB) => ControlAction::SetFormat(ColorFormat::Rgb),
        HitTarget::Control(FOCUS_FORMAT_HSL) => ControlAction::SetFormat(ColorFormat::Hsl),
        HitTarget::Control(FOCUS_AUTOSTART) => ControlAction::ToggleAutostart,
        HitTarget::Control(FOCUS_LANG_SYSTEM) => {
            ControlAction::SetLanguage(LanguageChoice::System)
        }
        HitTarget::Control(FOCUS_LANG_ENGLISH) => {
            ControlAction::SetLanguage(LanguageChoice::English)
        }
        HitTarget::Control(FOCUS_LANG_SPANISH) => {
            ControlAction::SetLanguage(LanguageChoice::Spanish)
        }
        HitTarget::Control(FOCUS_LANG_KOREAN) => {
            ControlAction::SetLanguage(LanguageChoice::Korean)
        }
        HitTarget::Control(FOCUS_CLEAR_HISTORY) => ControlAction::ClearHistory,
        HitTarget::HistoryTile(_) => ControlAction::CopyHistory,
        _ => ControlAction::None,
    }
}

pub fn tab_focus(current: usize, reverse: bool) -> usize {
    let current = current % CONTROL_COUNT;
    if reverse {
        (current + CONTROL_COUNT - 1) % CONTROL_COUNT
    } else {
        (current + 1) % CONTROL_COUNT
    }
}

pub fn arrow_action(current: usize, arrow: Arrow) -> NavAction {
    let backwards = matches!(arrow, Arrow::Left | Arrow::Up);
    if let Some(format) = format_for_control(current) {
        let index = format_control_index(format) - FOCUS_FORMAT_HEX;
        let next = if backwards {
            (index + 2) % 3
        } else {
            (index + 1) % 3
        };
        return NavAction::ChooseFormat {
            focus: FOCUS_FORMAT_HEX + next,
            format: ColorFormat::ALL[next],
        };
    }
    if let Some(choice) = language_for_control(current) {
        let index = language_control_index(choice) - FOCUS_LANG_SYSTEM;
        let next = if backwards {
            (index + 3) % 4
        } else {
            (index + 1) % 4
        };
        let choices = [
            LanguageChoice::System,
            LanguageChoice::English,
            LanguageChoice::Spanish,
            LanguageChoice::Korean,
        ];
        return NavAction::ChooseLanguage {
            focus: FOCUS_LANG_SYSTEM + next,
            choice: choices[next],
        };
    }
    NavAction::MoveFocus(tab_focus(current, backwards))
}

pub fn recorder_label(recording: bool, lang: Lang, chord: &str) -> String {
    if recording {
        i18n::tr(lang, i18n::HOTKEY_RECORDING).to_string()
    } else {
        chord.to_string()
    }
}

pub fn format_choice_labels(lang: Lang, sample: Rgb) -> [(String, String); 3] {
    let samples = format_samples(sample);
    [
        (
            i18n::tr(lang, i18n::FORMAT_HEX).to_string(),
            samples[0].1.clone(),
        ),
        (
            i18n::tr(lang, i18n::FORMAT_RGB).to_string(),
            samples[1].1.clone(),
        ),
        (
            i18n::tr(lang, i18n::FORMAT_HSL).to_string(),
            samples[2].1.clone(),
        ),
    ]
}

#[cfg(windows)]
pub use platform::{SettingsWindow, destroy, refresh_history_if_open, show};

#[cfg(windows)]
mod platform {
    use super::*;
    use crate::appicon::AppIcon;
    use crate::config;
    use crate::format::ColorFormat;
    use crate::history;
    use crate::host::HostState;
    use crate::hotkey::{
        HOTKEY_ID, Hotkey, HotkeyErrorKind, HotkeyRegistration, build_chord, is_modifier_vk,
        modifier_bits, parse_hotkey_or_default,
    };
    use crate::look::{self, ResolvedLook, SettingsPalette, contrast_text};
    use crate::raster::Canvas;
    use crate::i18n::{
        ABOUT_DESCRIPTION, ABOUT_VERSION_FORMAT, AUTOSTART_ERROR, AUTOSTART_LABEL,
        BEHAVIOUR_SECTION, FORMAT_SECTION, HEADER_SUBTITLE_FORMAT, HISTORY_CLEAR, HISTORY_CLEARED,
        HISTORY_COPIED_FORMAT, HISTORY_COPY_FAILED, HISTORY_EMPTY, HISTORY_SAVE_FAILED,
        HISTORY_SECTION, HOTKEY_CANCELLED, HOTKEY_ERROR_CONFLICT, HOTKEY_ERROR_FAILED,
        HOTKEY_ERROR_MISSING_MODIFIER, HOTKEY_ERROR_MODIFIER_ONLY, HOTKEY_ERROR_RESTORE,
        HOTKEY_ERROR_RESERVED_KEY, HOTKEY_ERROR_UNSUPPORTED_KEY, HOTKEY_HINT, HOTKEY_SECTION,
        LANGUAGE_ENGLISH, LANGUAGE_KOREAN, LANGUAGE_SECTION, LANGUAGE_SPANISH, LANGUAGE_SYSTEM, STATUS_SAVED,
        STATUS_SAVE_FAILED,
    };
    use std::ffi::c_void;
    use windows::Win32::Foundation::{
        COLORREF, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
        CreateFontW, DIB_RGB_COLORS, DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
        DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, HDC, HFONT, HGDIOBJ,
        InvalidateRect, SRCCOPY, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY, VK_CONTROL,
        VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, SetFocus,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AdjustWindowRectEx, CREATESTRUCTW, CreateWindowExW, DI_NORMAL, DefWindowProcW,
        DestroyWindow, DrawIconEx, GetClientRect, GetWindowLongPtrW, GWLP_USERDATA, HICON,
        ICON_BIG, ICON_SMALL, IDC_ARROW, LoadCursorW, SW_HIDE, SW_SHOWNORMAL, SendMessageW,
        SetForegroundWindow, SetWindowLongPtrW, ShowWindow, WM_CHAR, WM_CLOSE, WM_COMMAND,
        WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_KEYUP, WM_KILLFOCUS, WM_LBUTTONDOWN,
        WM_LBUTTONUP, WM_MOUSEMOVE, WM_NCCREATE, WM_NCDESTROY, WM_PAINT, WM_SETFOCUS, WM_SETICON,
        WM_SYSCHAR, WM_SYSKEYDOWN, WM_SYSKEYUP, WNDCLASSEXW, WINDOW_EX_STYLE, WS_CAPTION,
        WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
    };
    use windows::core::PCWSTR;

    const SETTINGS_CLASS: &str = "MrPickerSettings";
    const SETTINGS_TITLE: &str = "mrpicker";
    const SAMPLE_COLOR: Rgb = Rgb::new(58, 123, 213);

    const VK_TAB: u32 = 0x09;
    const VK_RETURN: u32 = 0x0D;
    const VK_ESCAPE_RECORDER: u32 = crate::hotkey::VK_ESCAPE;
    const VK_SPACE: u32 = 0x20;
    const VK_LEFT: u32 = 0x25;
    const VK_UP: u32 = 0x26;
    const VK_RIGHT: u32 = 0x27;
    const VK_DOWN: u32 = 0x28;
    const WM_MOUSELEAVE: u32 = 0x02A3;

    pub struct SettingsWindow {
        hwnd: HWND,
        ctx: Box<SettingsContext>,
        ctx_ptr: *mut SettingsContext,
    }

    impl SettingsWindow {
        fn new(hwnd: HWND, ctx: Box<SettingsContext>, ctx_ptr: *mut SettingsContext) -> Self {
            Self {
                hwnd,
                ctx,
                ctx_ptr,
            }
        }
    }

    fn set_window_icons(hwnd: HWND, small: Option<&AppIcon>, big: Option<&AppIcon>) {
        unsafe {
            if let Some(icon) = small {
                let _ = SendMessageW(
                    hwnd,
                    WM_SETICON,
                    WPARAM(ICON_SMALL as usize),
                    LPARAM(icon.handle().0 as isize),
                );
            }
            if let Some(icon) = big {
                let _ = SendMessageW(
                    hwnd,
                    WM_SETICON,
                    WPARAM(ICON_BIG as usize),
                    LPARAM(icon.handle().0 as isize),
                );
            }
        }
    }

    struct SettingsContext {
        host_state: *mut HostState,
        host_hwnd: HWND,
        lang: Lang,
        palette: SettingsPalette,
        fonts: Fonts,
        small_icon: Option<AppIcon>,
        big_icon: Option<AppIcon>,
        window_hwnd: HWND,
        recording: bool,
        hotkey_message: String,
        hotkey_msg_error: bool,
        status_text: String,
        status_is_error: bool,
        focus: usize,
        has_focus: bool,
        hover: HitTarget,
        pressed: HitTarget,
        tracking_mouse: bool,
        autostart_on: bool,
    }

    impl SettingsContext {
        fn new(
            host_hwnd: HWND,
            host_state: *mut HostState,
            small_icon: Option<AppIcon>,
            big_icon: Option<AppIcon>,
        ) -> Self {
            let host = unsafe { &*host_state };
            let palette = look::resolve_settings_palette(
                host.look.theme,
                look::system_uses_dark_theme(),
                host.look.accent.as_deref(),
            );
            let fonts = Fonts::new(&host.look);
            let autostart_on = crate::autostart::is_on();
            let lang = host.lang;
            let hotkey_message = i18n::tr(lang, HOTKEY_HINT).to_string();
            Self {
                host_state,
                host_hwnd,
                lang,
                palette,
                fonts,
                small_icon,
                big_icon,
                window_hwnd: HWND::default(),
                recording: false,
                hotkey_message,
                hotkey_msg_error: false,
                status_text: String::new(),
                status_is_error: false,
                focus: FOCUS_RECORDER,
                has_focus: false,
                hover: HitTarget::None,
                pressed: HitTarget::None,
                tracking_mouse: false,
                autostart_on,
            }
        }

        fn host(&self) -> &HostState {
            unsafe { &*self.host_state }
        }

        fn host_mut(&mut self) -> &mut HostState {
            unsafe { &mut *self.host_state }
        }

        fn repaint(&self) {
            if !self.window_hwnd.0.is_null() {
                unsafe {
                    let _ = InvalidateRect(self.window_hwnd, None, false);
                }
            }
        }
    }

    struct Fonts {
        title: HFONT,
        subtitle: HFONT,
        section: HFONT,
        body: HFONT,
        body_strong: HFONT,
        small: HFONT,
        small_strong: HFONT,
        control: HFONT,
    }

    impl Fonts {
        fn new(look: &ResolvedLook) -> Self {
            let face = look
                .font
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("Segoe UI");
            let scale = look
                .text_percent
                .unwrap_or(100.0)
                .clamp(80.0, 140.0)
                / 100.0;
            let face_wide = wide(face);
            let make = |pixels: f32, weight: i32| -> HFONT {
                let height = -((pixels * scale).round() as i32).max(9);
                unsafe {
                    CreateFontW(
                        height,
                        0,
                        0,
                        0,
                        weight,
                        0,
                        0,
                        0,
                        1,
                        0,
                        0,
                        5,
                        0,
                        PCWSTR(face_wide.as_ptr()),
                    )
                }
            };
            Self {
                title: make(22.0, 600),
                subtitle: make(12.0, 400),
                section: make(12.0, 600),
                body: make(13.0, 400),
                body_strong: make(13.0, 600),
                small: make(12.0, 400),
                small_strong: make(12.0, 600),
                control: make(14.0, 600),
            }
        }
    }

    impl Drop for Fonts {
        fn drop(&mut self) {
            for font in [
                self.title,
                self.subtitle,
                self.section,
                self.body,
                self.body_strong,
                self.small,
                self.small_strong,
                self.control,
            ] {
                if !font.0.is_null() {
                    unsafe {
                        let _ = DeleteObject(HGDIOBJ(font.0));
                    }
                }
            }
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn colorref(rgb: Rgb) -> COLORREF {
        COLORREF(u32::from(rgb.r) | (u32::from(rgb.g) << 8) | (u32::from(rgb.b) << 16))
    }

    fn lparam_xy(lparam: LPARAM) -> (i32, i32) {
        let x = (lparam.0 & 0xFFFF) as i16 as i32;
        let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
        (x, y)
    }

    fn set_status(ctx: &mut SettingsContext, text: impl Into<String>, is_error: bool) {
        ctx.status_text = text.into();
        ctx.status_is_error = is_error;
        ctx.repaint();
    }

    fn set_hotkey_message(ctx: &mut SettingsContext, text: impl Into<String>, is_error: bool) {
        ctx.hotkey_message = text.into();
        ctx.hotkey_msg_error = is_error;
        ctx.repaint();
    }

    fn current_hotkey_text(ctx: &SettingsContext) -> String {
        parse_hotkey_or_default(&ctx.host().config.hotkey).format()
    }

    fn latest_sample_color(ctx: &SettingsContext) -> Rgb {
        ctx.host()
            .history
            .latest_color()
            .unwrap_or(SAMPLE_COLOR)
    }

    fn sync_autostart_snapshot(ctx: &mut SettingsContext) {
        let on = crate::autostart::is_on();
        if ctx.host().config.autostart != on {
            ctx.host_mut().config.autostart = on;
        }
        ctx.autostart_on = on;
    }

    fn refresh_from_state(ctx: &mut SettingsContext) {
        ctx.lang = ctx.host().lang;
        let lang = ctx.lang;
        ctx.hotkey_message = i18n::tr(lang, HOTKEY_HINT).to_string();
        ctx.hotkey_msg_error = false;
        sync_autostart_snapshot(ctx);
        ctx.repaint();
    }

    fn start_recording(ctx: &mut SettingsContext) {
        if ctx.recording {
            return;
        }
        ctx.recording = true;
        ctx.focus = FOCUS_RECORDER;
        ctx.hotkey_message.clear();
        ctx.hotkey_msg_error = false;
        ctx.repaint();
    }

    fn finish_recording(ctx: &mut SettingsContext) {
        ctx.recording = false;
        ctx.repaint();
    }

    fn cancel_recording(ctx: &mut SettingsContext, cancelled_by_user: bool) {
        ctx.recording = false;
        let lang = ctx.lang;
        let message = if cancelled_by_user {
            i18n::tr(lang, HOTKEY_CANCELLED)
        } else {
            i18n::tr(lang, HOTKEY_HINT)
        };
        set_hotkey_message(ctx, message, false);
    }

    fn restore_hotkey(host: &mut HostState, hwnd: HWND, old_hotkey: Hotkey) -> bool {
        match HotkeyRegistration::register(hwnd, HOTKEY_ID, old_hotkey) {
            Ok(registration) => {
                host.hotkey = Some(registration);
                true
            }
            Err(_) => {
                host.hotkey = None;
                false
            }
        }
    }

    fn apply_hotkey(ctx: &mut SettingsContext, candidate: Hotkey) -> bool {
        let host_hwnd = ctx.host_hwnd;
        let old_hotkey = parse_hotkey_or_default(&ctx.host().config.hotkey);
        let old_config = ctx.host().config.clone();
        let had_registration = ctx.host().hotkey.is_some();

        if let Some(registration) = ctx.host_mut().hotkey.take() {
            drop(registration);
        }
        match HotkeyRegistration::register(host_hwnd, HOTKEY_ID, candidate) {
            Ok(registration) => {
                let mut candidate_config = old_config;
                candidate_config.hotkey = candidate.format();
                match config::save(&candidate_config) {
                    Ok(()) => {
                        let host = ctx.host_mut();
                        host.config = candidate_config;
                        host.hotkey = Some(registration);
                        let lang = ctx.lang;
                        set_hotkey_message(ctx, i18n::tr(lang, HOTKEY_HINT), false);
                        set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
                        true
                    }
                    Err(error) => {
                        drop(registration);
                        let restored = if had_registration {
                            restore_hotkey(ctx.host_mut(), host_hwnd, old_hotkey)
                        } else {
                            ctx.host_mut().hotkey = None;
                            true
                        };
                        let lang = ctx.lang;
                        let message = if restored {
                            i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string())
                        } else {
                            i18n::tr(lang, HOTKEY_ERROR_RESTORE).to_string()
                        };
                        set_status(ctx, message, true);
                        false
                    }
                }
            }
            Err(error) => {
                let restored = if had_registration {
                    restore_hotkey(ctx.host_mut(), host_hwnd, old_hotkey)
                } else {
                    ctx.host_mut().hotkey = None;
                    true
                };
                let lang = ctx.lang;
                let message = if !restored {
                    i18n::tr(lang, HOTKEY_ERROR_RESTORE).to_string()
                } else {
                    match error.kind {
                        HotkeyErrorKind::Conflict => {
                            i18n::tr(lang, HOTKEY_ERROR_CONFLICT).to_string()
                        }
                        HotkeyErrorKind::Other => i18n::tr_fmt(
                            lang,
                            HOTKEY_ERROR_FAILED,
                            &error.code.to_string(),
                        ),
                    }
                };
                set_hotkey_message(ctx, message, true);
                false
            }
        }
    }

    fn key_down(vk: VIRTUAL_KEY) -> bool {
        let state = unsafe { GetKeyState(vk.0 as i32) };
        (state as u16 & 0x8000) != 0
    }

    fn chord_error_text(lang: Lang, error: crate::hotkey::ChordError) -> &'static str {
        use crate::hotkey::ChordError;
        match error {
            ChordError::ModifierOnly => i18n::tr(lang, HOTKEY_ERROR_MODIFIER_ONLY),
            ChordError::MissingModifier => i18n::tr(lang, HOTKEY_ERROR_MISSING_MODIFIER),
            ChordError::UnsupportedKey => i18n::tr(lang, HOTKEY_ERROR_UNSUPPORTED_KEY),
            ChordError::ReservedKey => i18n::tr(lang, HOTKEY_ERROR_RESERVED_KEY),
        }
    }

    fn handle_recorder_key(ctx: &mut SettingsContext, vk: u32) -> bool {
        if vk == VK_ESCAPE_RECORDER {
            cancel_recording(ctx, true);
            return true;
        }
        if is_modifier_vk(vk) {
            return false;
        }
        let modifiers = modifier_bits(
            key_down(VK_CONTROL),
            key_down(VK_MENU),
            key_down(VK_SHIFT),
            key_down(VK_LWIN) || key_down(VK_RWIN),
        );
        match build_chord(modifiers, vk) {
            Ok(candidate) => {
                if apply_hotkey(ctx, candidate) {
                    finish_recording(ctx);
                }
                true
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = chord_error_text(lang, error);
                set_hotkey_message(ctx, message, true);
                true
            }
        }
    }

    fn apply_format(ctx: &mut SettingsContext, format: ColorFormat) {
        if ctx.host().config.default_format == format {
            ctx.repaint();
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.default_format = format;
        match config::save(&candidate) {
            Ok(()) => {
                ctx.host_mut().config = candidate;
                let lang = ctx.lang;
                set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn apply_language(ctx: &mut SettingsContext, choice: LanguageChoice) {
        if i18n::language_choice(ctx.host().config.language.as_deref()) == choice {
            ctx.repaint();
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.language = i18n::language_config_value(choice).map(str::to_string);
        match config::save(&candidate) {
            Ok(()) => {
                let new_lang = {
                    let host = ctx.host_mut();
                    host.config = candidate;
                    let lang = i18n::resolve_lang(
                        host.config.language.as_deref(),
                        host.look.language.as_deref(),
                        look::windows_display_language().as_deref(),
                    );
                    host.lang = lang;
                    lang
                };
                ctx.lang = new_lang;
                ctx.hotkey_message = i18n::tr(new_lang, HOTKEY_HINT).to_string();
                ctx.hotkey_msg_error = false;
                set_status(ctx, i18n::tr(new_lang, STATUS_SAVED), false);
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn apply_autostart(ctx: &mut SettingsContext, desired: bool) {
        let previous = crate::autostart::is_on();
        if desired == previous {
            sync_autostart_snapshot(ctx);
            ctx.repaint();
            return;
        }
        if let Err(error) = crate::autostart::set(desired) {
            sync_autostart_snapshot(ctx);
            let lang = ctx.lang;
            let message = i18n::tr_fmt(lang, AUTOSTART_ERROR, &error.to_string());
            set_status(ctx, message, true);
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.autostart = desired;
        match config::save(&candidate) {
            Ok(()) => {
                ctx.host_mut().config = candidate;
                sync_autostart_snapshot(ctx);
                let lang = ctx.lang;
                set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
            }
            Err(error) => {
                let _ = crate::autostart::set(previous);
                sync_autostart_snapshot(ctx);
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn clear_history(ctx: &mut SettingsContext) {
        ctx.host_mut().history.clear();
        let save_result = {
            let host = ctx.host();
            history::save(&host.history)
        };
        ctx.hover = HitTarget::None;
        let lang = ctx.lang;
        match save_result {
            Ok(()) => {
                set_status(ctx, i18n::tr(lang, HISTORY_CLEARED), false);
            }
            Err(error) => {
                eprintln!("mrpicker: could not save history: {error}");
                let message = i18n::tr_fmt(lang, HISTORY_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn copy_history_at(ctx: &mut SettingsContext, index: usize) {
        let Some(hex) = ctx.host().history.entries().get(index).cloned() else {
            return;
        };
        let lang = ctx.lang;
        match crate::clipboard::write_text(&hex) {
            Ok(()) => {
                let message = i18n::tr_fmt(lang, HISTORY_COPIED_FORMAT, &hex);
                set_status(ctx, message, false);
            }
            Err(error) => {
                eprintln!("mrpicker: could not copy {hex}: {error}");
                set_status(ctx, i18n::tr(lang, HISTORY_COPY_FAILED), true);
            }
        }
    }

    fn perform_action(ctx: &mut SettingsContext, action: ControlAction) {
        match action {
            ControlAction::StartRecording => start_recording(ctx),
            ControlAction::SetFormat(format) => apply_format(ctx, format),
            ControlAction::ToggleAutostart => {
                let desired = !ctx.autostart_on;
                apply_autostart(ctx, desired);
            }
            ControlAction::SetLanguage(choice) => apply_language(ctx, choice),
            ControlAction::ClearHistory => clear_history(ctx),
            ControlAction::CopyHistory | ControlAction::None => {}
        }
    }

    fn activate_target(ctx: &mut SettingsContext, target: HitTarget) {
        match target {
            HitTarget::Control(_) => {
                let action = control_action(target);
                perform_action(ctx, action);
            }
            HitTarget::HistoryTile(index) => copy_history_at(ctx, index),
            HitTarget::None => {}
        }
    }

    fn activate_focus(ctx: &mut SettingsContext) {
        let action = control_action(HitTarget::Control(ctx.focus));
        perform_action(ctx, action);
    }

    struct TextOp {
        font: HFONT,
        text: String,
        rect: UiRect,
        color: Rgb,
        flags: DRAW_TEXT_FORMAT,
    }

    struct IconOp {
        icon: HICON,
        rect: UiRect,
    }

    struct Scene {
        canvas: Canvas,
        texts: Vec<TextOp>,
        icons: Vec<IconOp>,
    }

    impl Scene {
        fn new(width: i32, height: i32, background: Rgb) -> Self {
            Self {
                canvas: Canvas::new(width, height, background),
                texts: Vec::new(),
                icons: Vec::new(),
            }
        }

        fn fill_rect(&mut self, rect: UiRect, color: Rgb) {
            self.canvas
                .fill_rect(rect.left, rect.top, rect.width, rect.height, color);
        }

        fn fill_round_rect(
            &mut self,
            rect: UiRect,
            radius: i32,
            fill: Rgb,
            border: Option<(Rgb, i32)>,
        ) {
            self.canvas.fill_round_rect(
                rect.left,
                rect.top,
                rect.width,
                rect.height,
                radius,
                fill,
                border,
            );
        }

        fn fill_ellipse(&mut self, rect: UiRect, fill: Rgb, border: Option<(Rgb, i32)>) {
            self.canvas
                .fill_ellipse(rect.left, rect.top, rect.width, rect.height, fill, border);
        }

        fn text(
            &mut self,
            font: HFONT,
            text: &str,
            rect: UiRect,
            color: Rgb,
            flags: DRAW_TEXT_FORMAT,
        ) {
            if text.is_empty() || font.0.is_null() {
                return;
            }
            self.texts.push(TextOp {
                font,
                text: text.to_string(),
                rect,
                color,
                flags,
            });
        }

        fn icon(&mut self, icon: HICON, rect: UiRect) {
            self.icons.push(IconOp { icon, rect });
        }

        fn paint_overlay(&self, hdc: HDC) {
            for item in &self.icons {
                unsafe {
                    let _ = DrawIconEx(
                        hdc,
                        item.rect.left,
                        item.rect.top,
                        item.icon,
                        item.rect.width,
                        item.rect.height,
                        0,
                        None,
                        DI_NORMAL,
                    );
                }
            }
            for item in &self.texts {
                draw_text(
                    hdc, item.font, &item.text, item.rect, item.color, item.flags,
                );
            }
        }
    }

    fn draw_text(
        hdc: HDC,
        font: HFONT,
        text: &str,
        rect: UiRect,
        color: Rgb,
        flags: DRAW_TEXT_FORMAT,
    ) {
        if text.is_empty() || font.0.is_null() {
            return;
        }
        let mut wide_text: Vec<u16> = text.encode_utf16().collect();
        let mut bounds = RECT {
            left: rect.left,
            top: rect.top,
            right: rect.right(),
            bottom: rect.bottom(),
        };
        unsafe {
            let old_font = SelectObject(hdc, HGDIOBJ(font.0));
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, colorref(color));
            let _ = DrawTextW(hdc, &mut wide_text, &mut bounds, flags);
            SelectObject(hdc, old_font);
        }
    }

    fn draw_card(scene: &mut Scene, palette: &SettingsPalette, rect: UiRect) {
        scene.fill_round_rect(
            rect,
            14,
            palette.card_bg,
            Some((palette.card_border, 1)),
        );
    }

    fn paint_header(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        if let Some(icon) = ctx.big_icon.as_ref() {
            scene.icon(icon.handle(), header_icon_rect());
        }
        scene.text(
            ctx.fonts.title,
            "mrpicker",
            header_title_rect(),
            palette.text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        let subtitle = i18n::tr_fmt(
            ctx.lang,
            HEADER_SUBTITLE_FORMAT,
            env!("CARGO_PKG_VERSION"),
        );
        scene.text(
            ctx.fonts.subtitle,
            &subtitle,
            header_subtitle_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.fill_round_rect(header_accent_rect(), 1, palette.accent, None);
        scene.fill_rect(header_line_rect(), palette.card_border);
    }

    fn paint_hotkey_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let card = hotkey_card_rect();
        draw_card(scene, palette, card);
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, HOTKEY_SECTION),
            hotkey_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let recorder = recorder_rect();
        let focused = ctx.has_focus && ctx.focus == FOCUS_RECORDER;
        let hovered = ctx.hover == HitTarget::Control(FOCUS_RECORDER);
        let pressed = ctx.pressed == HitTarget::Control(FOCUS_RECORDER);
        let fill = if ctx.recording {
            palette.accent_soft
        } else if pressed {
            palette.pressed_bg
        } else if hovered {
            palette.hover_bg
        } else {
            palette.control_bg
        };
        let border_color = if ctx.recording || focused || hovered {
            palette.accent
        } else {
            palette.border
        };
        let border_width = if ctx.recording || focused { 2 } else { 1 };
        scene.fill_round_rect(
            recorder,
            10,
            fill,
            Some((border_color, border_width)),
        );
        let chord = current_hotkey_text(ctx);
        let label = recorder_label(ctx.recording, ctx.lang, &chord);
        let text_color = if ctx.recording {
            palette.accent
        } else {
            palette.control_text
        };
        let text_rect = UiRect::new(
            recorder.left + 16,
            recorder.top,
            recorder.width - 32,
            recorder.height,
        );
        scene.text(
            ctx.fonts.control,
            &label,
            text_rect,
            text_color,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        if !ctx.hotkey_message.is_empty() {
            let color = if ctx.hotkey_msg_error {
                palette.error
            } else {
                palette.muted_text
            };
            scene.text(
                ctx.fonts.small,
                &ctx.hotkey_message,
                hotkey_message_rect(),
                color,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_format_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let card = format_card_rect();
        draw_card(scene, palette, card);
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, FORMAT_SECTION),
            format_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let sample = latest_sample_color(ctx);
        let labels = format_choice_labels(ctx.lang, sample);
        let selected = ctx.host().config.default_format;
        for (index, (name, value)) in labels.iter().enumerate() {
            let row = format_row_rect(index);
            let format = ColorFormat::ALL[index];
            let is_selected = format == selected;
            let control_index = FOCUS_FORMAT_HEX + index;
            let focused = ctx.has_focus && ctx.focus == control_index;
            let hovered = ctx.hover == HitTarget::Control(control_index);
            let pressed = ctx.pressed == HitTarget::Control(control_index);
            let fill = if is_selected {
                palette.accent_soft
            } else if pressed {
                palette.pressed_bg
            } else if hovered {
                palette.hover_bg
            } else {
                palette.control_bg
            };
            let border_color = if is_selected || focused || hovered {
                palette.accent
            } else {
                palette.border
            };
            let border_width = if focused { 2 } else { 1 };
            scene.fill_round_rect(row, 9, fill, Some((border_color, border_width)));

            let indicator = format_indicator_rect(index);
            let indicator_border = if is_selected {
                palette.accent
            } else {
                palette.border
            };
            let indicator_width = if is_selected { 2 } else { 1 };
            scene.fill_ellipse(
                indicator,
                fill,
                Some((indicator_border, indicator_width)),
            );
            if is_selected {
                let dot = UiRect::new(indicator.left + 4, indicator.top + 4, 6, 6);
                scene.fill_ellipse(dot, palette.accent, Some((palette.accent, 1)));
            }

            scene.text(
                ctx.fonts.small_strong,
                name,
                format_name_rect(index),
                palette.text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            scene.text(
                ctx.fonts.small,
                value,
                format_sample_rect(index),
                if is_selected {
                    palette.text
                } else {
                    palette.muted_text
                },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        let preview = format_preview_rect();
        scene.fill_round_rect(preview, 12, sample, Some((palette.border, 1)));
        let hex = sample.to_hex();
        scene.text(
            ctx.fonts.small_strong,
            &hex,
            preview,
            contrast_text(sample),
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
    }

    fn paint_behaviour_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        draw_card(scene, palette, behaviour_card_rect());
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, BEHAVIOUR_SECTION),
            behaviour_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let focused = ctx.has_focus && ctx.focus == FOCUS_AUTOSTART;
        let hovered = ctx.hover == HitTarget::Control(FOCUS_AUTOSTART);
        let pressed = ctx.pressed == HitTarget::Control(FOCUS_AUTOSTART);
        let track = toggle_rect();
        let track_fill = if ctx.autostart_on {
            palette.accent
        } else if pressed {
            palette.pressed_bg
        } else if hovered {
            palette.hover_bg
        } else {
            palette.control_bg
        };
        let track_border = if ctx.autostart_on || focused || hovered {
            palette.accent
        } else {
            palette.border
        };
        let track_width = if focused { 2 } else { 1 };
        scene.fill_round_rect(
            track,
            11,
            track_fill,
            Some((track_border, track_width)),
        );
        let knob_x = if ctx.autostart_on {
            track.right() - 3 - 16
        } else {
            track.left + 3
        };
        let knob = UiRect::new(knob_x, track.top + 3, 16, 16);
        let knob_fill = if ctx.autostart_on {
            palette.accent_text
        } else {
            palette.muted_text
        };
        scene.fill_ellipse(knob, knob_fill, Some((knob_fill, 1)));
        scene.text(
            ctx.fonts.body_strong,
            i18n::tr(ctx.lang, AUTOSTART_LABEL),
            autostart_label_rect(),
            palette.text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    }

    fn paint_language_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        draw_card(scene, palette, language_card_rect());
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, LANGUAGE_SECTION),
            language_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let selected = i18n::language_choice(ctx.host().config.language.as_deref());
        let choices = [
            (LanguageChoice::System, LANGUAGE_SYSTEM),
            (LanguageChoice::English, LANGUAGE_ENGLISH),
            (LanguageChoice::Spanish, LANGUAGE_SPANISH),
            (LanguageChoice::Korean, LANGUAGE_KOREAN),
        ];
        for (index, (choice, key)) in choices.into_iter().enumerate() {
            let segment = language_segment_rect(index);
            let is_selected = choice == selected;
            let control_index = FOCUS_LANG_SYSTEM + index;
            let focused = ctx.has_focus && ctx.focus == control_index;
            let hovered = ctx.hover == HitTarget::Control(control_index);
            let pressed = ctx.pressed == HitTarget::Control(control_index);
            let fill = if is_selected {
                palette.accent
            } else if pressed {
                palette.pressed_bg
            } else if hovered {
                palette.hover_bg
            } else {
                palette.control_bg
            };
            let border_color = if is_selected || focused || hovered {
                palette.accent
            } else {
                palette.border
            };
            let border_width = if focused { 2 } else { 1 };
            scene.fill_round_rect(segment, 9, fill, Some((border_color, border_width)));
            scene.text(
                ctx.fonts.small_strong,
                i18n::tr(ctx.lang, key),
                segment,
                if is_selected {
                    palette.accent_text
                } else {
                    palette.control_text
                },
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_history_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        draw_card(scene, palette, history_card_rect());
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, HISTORY_SECTION),
            history_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let clear = clear_history_rect();
        let focused = ctx.has_focus && ctx.focus == FOCUS_CLEAR_HISTORY;
        let hovered = ctx.hover == HitTarget::Control(FOCUS_CLEAR_HISTORY);
        let pressed = ctx.pressed == HitTarget::Control(FOCUS_CLEAR_HISTORY);
        let fill = if pressed {
            palette.pressed_bg
        } else if hovered {
            palette.hover_bg
        } else {
            palette.control_bg
        };
        let border_color = if focused || hovered {
            palette.accent
        } else {
            palette.border
        };
        let border_width = if focused { 2 } else { 1 };
        scene.fill_round_rect(
            clear,
            13,
            fill,
            Some((border_color, border_width)),
        );
        scene.text(
            ctx.fonts.small_strong,
            i18n::tr(ctx.lang, HISTORY_CLEAR),
            clear,
            palette.control_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        let entries = ctx.host().history.entries();
        if entries.is_empty() {
            let empty = history_grid_rect();
            scene.fill_round_rect(
                empty,
                10,
                palette.control_bg,
                Some((palette.border, 1)),
            );
            scene.text(
                ctx.fonts.body,
                i18n::tr(ctx.lang, HISTORY_EMPTY),
                empty,
                palette.muted_text,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            return;
        }

        for (index, hex) in entries.iter().enumerate().take(HISTORY_LIMIT) {
            let Some(rgb) = crate::color::parse_hex(hex) else {
                continue;
            };
            let tile = history_tile_rect(index);
            let hovered = ctx.hover == HitTarget::HistoryTile(index);
            let pressed = ctx.pressed == HitTarget::HistoryTile(index);
            let fill = if pressed {
                palette.pressed_bg
            } else if hovered {
                palette.hover_bg
            } else {
                palette.control_bg
            };
            let border_color = if hovered || pressed {
                palette.accent
            } else {
                palette.border
            };
            scene.fill_round_rect(tile, 7, fill, Some((border_color, 1)));

            let swatch = history_tile_swatch_rect(index);
            scene.fill_round_rect(swatch, 4, rgb, Some((palette.border, 1)));
            scene.text(
                ctx.fonts.small,
                hex,
                history_tile_label_rect(index),
                palette.text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_footer(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        scene.fill_rect(footer_line_rect(), palette.card_border);
        let about = i18n::tr_fmt(
            ctx.lang,
            ABOUT_VERSION_FORMAT,
            env!("CARGO_PKG_VERSION"),
        );
        scene.text(
            ctx.fonts.small_strong,
            &about,
            about_line_rect(),
            palette.text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.text(
            ctx.fonts.small,
            i18n::tr(ctx.lang, ABOUT_DESCRIPTION),
            about_desc_rect(),
            palette.muted_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        if !ctx.status_text.is_empty() {
            let color = if ctx.status_is_error {
                palette.error
            } else {
                palette.accent
            };
            scene.text(
                ctx.fonts.small_strong,
                &ctx.status_text,
                status_line_rect(),
                color,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_scene(ctx: &SettingsContext, width: i32, height: i32) -> Scene {
        let mut scene = Scene::new(width.max(0), height.max(0), ctx.palette.window_bg);
        paint_header(ctx, &mut scene);
        paint_hotkey_card(ctx, &mut scene);
        paint_format_card(ctx, &mut scene);
        paint_behaviour_card(ctx, &mut scene);
        paint_language_card(ctx, &mut scene);
        paint_history_card(ctx, &mut scene);
        paint_footer(ctx, &mut scene);
        scene
    }

    fn paint_window(ctx: &SettingsContext, hwnd: HWND) {
        unsafe {
            let mut paint = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
            let hdc = windows::Win32::Graphics::Gdi::BeginPaint(hwnd, &mut paint);
            if hdc.0.is_null() {
                return;
            }
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let width = client.right - client.left;
            let height = client.bottom - client.top;
            if width > 0 && height > 0 {
                let scene = paint_scene(ctx, width, height);
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: width,
                        // Negative height selects a top-down DIB.
                        biHeight: -height,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        biSizeImage: (width * height * 4) as u32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut c_void = std::ptr::null_mut();
                if let Ok(bitmap) = CreateDIBSection(
                    HDC::default(),
                    &info,
                    DIB_RGB_COLORS,
                    &mut bits,
                    HANDLE::default(),
                    0,
                ) {
                    if !bits.is_null() {
                        std::ptr::copy_nonoverlapping(
                            scene.canvas.pixels().as_ptr(),
                            bits as *mut u8,
                            scene.canvas.pixels().len(),
                        );
                    }
                    let mem_dc = CreateCompatibleDC(hdc);
                    if !mem_dc.0.is_null() {
                        let old = SelectObject(mem_dc, HGDIOBJ(bitmap.0));
                        scene.paint_overlay(mem_dc);
                        let _ = BitBlt(hdc, 0, 0, width, height, mem_dc, 0, 0, SRCCOPY);
                        SelectObject(mem_dc, old);
                        let _ = DeleteDC(mem_dc);
                    }
                    let _ = DeleteObject(HGDIOBJ(bitmap.0));
                }
            }
            let _ = windows::Win32::Graphics::Gdi::EndPaint(hwnd, &paint);
        }
    }

    unsafe extern "system" fn settings_wndproc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_NCCREATE {
            let create = lparam.0 as *const CREATESTRUCTW;
            if !create.is_null() {
                let params = unsafe { (*create).lpCreateParams } as *mut SettingsContext;
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, params as isize);
                }
            }
        }
        let ctx_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut SettingsContext;
        if !ctx_ptr.is_null() {
            let ctx = unsafe { &mut *ctx_ptr };
            match message {
                WM_CREATE => {
                    ctx.window_hwnd = hwnd;
                    set_window_icons(hwnd, ctx.small_icon.as_ref(), ctx.big_icon.as_ref());
                    refresh_from_state(ctx);
                    return LRESULT(0);
                }
                WM_PAINT => {
                    paint_window(ctx, hwnd);
                    return LRESULT(0);
                }
                WM_ERASEBKGND => return LRESULT(1),
                WM_SETFOCUS => {
                    ctx.has_focus = true;
                    ctx.repaint();
                    return LRESULT(0);
                }
                WM_KILLFOCUS => {
                    ctx.has_focus = false;
                    if ctx.recording {
                        cancel_recording(ctx, false);
                    } else {
                        ctx.repaint();
                    }
                    return LRESULT(0);
                }
                WM_MOUSEMOVE => {
                    let (x, y) = lparam_xy(lparam);
                    let len = ctx.host().history.len();
                    let target = hit_test(x, y, len);
                    if ctx.hover != target {
                        ctx.hover = target;
                        ctx.repaint();
                    }
                    if !ctx.tracking_mouse {
                        let mut track = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        let _ = unsafe { TrackMouseEvent(&mut track) };
                        ctx.tracking_mouse = true;
                    }
                    return LRESULT(0);
                }
                WM_MOUSELEAVE => {
                    ctx.tracking_mouse = false;
                    if ctx.hover != HitTarget::None {
                        ctx.hover = HitTarget::None;
                        ctx.repaint();
                    }
                    return LRESULT(0);
                }
                WM_LBUTTONDOWN => {
                    let (x, y) = lparam_xy(lparam);
                    let len = ctx.host().history.len();
                    let target = hit_test(x, y, len);
                    let _ = unsafe { SetFocus(hwnd) };
                    if ctx.recording && target != HitTarget::Control(FOCUS_RECORDER) {
                        cancel_recording(ctx, false);
                    }
                    ctx.pressed = target;
                    if target != HitTarget::None {
                        activate_target(ctx, target);
                    }
                    ctx.repaint();
                    return LRESULT(0);
                }
                WM_LBUTTONUP => {
                    if ctx.pressed != HitTarget::None {
                        ctx.pressed = HitTarget::None;
                        ctx.repaint();
                    }
                    return LRESULT(0);
                }
                WM_KEYDOWN => {
                    let vk = wparam.0 as u32;
                    if ctx.recording {
                        let _ = handle_recorder_key(ctx, vk);
                        return LRESULT(0);
                    }
                    match vk {
                        VK_TAB => {
                            let reverse = key_down(VK_SHIFT);
                            ctx.focus = tab_focus(ctx.focus, reverse);
                            ctx.repaint();
                            return LRESULT(0);
                        }
                        VK_RETURN | VK_SPACE => {
                            activate_focus(ctx);
                            return LRESULT(0);
                        }
                        VK_LEFT | VK_UP | VK_RIGHT | VK_DOWN => {
                            let arrow = match vk {
                                VK_LEFT => Arrow::Left,
                                VK_UP => Arrow::Up,
                                VK_RIGHT => Arrow::Right,
                                _ => Arrow::Down,
                            };
                            match arrow_action(ctx.focus, arrow) {
                                NavAction::MoveFocus(focus) => {
                                    ctx.focus = focus;
                                    ctx.repaint();
                                }
                                NavAction::ChooseFormat { focus, format } => {
                                    ctx.focus = focus;
                                    apply_format(ctx, format);
                                }
                                NavAction::ChooseLanguage { focus, choice } => {
                                    ctx.focus = focus;
                                    apply_language(ctx, choice);
                                }
                            }
                            return LRESULT(0);
                        }
                        _ => {}
                    }
                }
                WM_SYSKEYDOWN => {
                    if ctx.recording {
                        let _ = handle_recorder_key(ctx, wparam.0 as u32);
                        return LRESULT(0);
                    }
                }
                WM_KEYUP | WM_SYSKEYUP => {
                    if ctx.recording {
                        return LRESULT(0);
                    }
                }
                WM_CHAR | WM_SYSCHAR => {
                    return LRESULT(0);
                }
                WM_CLOSE => {
                    ctx.recording = false;
                    ctx.hover = HitTarget::None;
                    ctx.pressed = HitTarget::None;
                    unsafe {
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    }
                    return LRESULT(0);
                }
                WM_DESTROY => return LRESULT(0),
                WM_NCDESTROY => {
                    unsafe {
                        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    }
                    return LRESULT(0);
                }
                WM_COMMAND => return LRESULT(0),
                _ => {}
            }
        }
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    fn register_settings_class(hinstance: HINSTANCE) {
        let class_wide = wide(SETTINGS_CLASS);
        let cursor =
            unsafe { LoadCursorW(HINSTANCE::default(), IDC_ARROW) }.unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(settings_wndproc),
            hInstance: hinstance,
            hCursor: cursor,
            lpszClassName: PCWSTR(class_wide.as_ptr()),
            ..Default::default()
        };
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::RegisterClassExW(&class);
        }
    }

    pub fn refresh_history_if_open(state: &mut HostState) {
        let Some(window) = state.settings.as_ref() else {
            return;
        };
        let ctx_ptr = window.ctx_ptr;
        if ctx_ptr.is_null() {
            return;
        }
        unsafe {
            let ctx = &mut *ctx_ptr;
            ctx.repaint();
        }
    }

    pub fn show(host_hwnd: HWND, state: &mut HostState) {
        let existing = state
            .settings
            .as_ref()
            .map(|window| (window.hwnd, window.ctx_ptr));
        if let Some((hwnd, ctx_ptr)) = existing {
            unsafe {
                let ctx = &mut *ctx_ptr;
                ctx.recording = false;
                refresh_from_state(ctx);
                let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                let _ = SetForegroundWindow(hwnd);
                let _ = SetFocus(hwnd);
            }
            return;
        }

        let host_state = state as *mut HostState;
        let small_icon = crate::appicon::app_icon_small();
        let big_icon = crate::appicon::app_icon_big();
        let mut ctx = Box::new(SettingsContext::new(
            host_hwnd,
            host_state,
            small_icon,
            big_icon,
        ));
        let ctx_ptr = &mut *ctx as *mut SettingsContext;

        let Ok(hinstance) = (unsafe { GetModuleHandleW(None) }) else {
            return;
        };
        let hinstance: HINSTANCE = hinstance.into();
        register_settings_class(hinstance);

        let class_wide = wide(SETTINGS_CLASS);
        let title_wide = wide(SETTINGS_TITLE);
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: CLIENT_W,
            bottom: CLIENT_H,
        };
        unsafe {
            let _ = AdjustWindowRectEx(&mut rect, style, false, WINDOW_EX_STYLE(0));
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(class_wide.as_ptr()),
                PCWSTR(title_wide.as_ptr()),
                style,
                100,
                100,
                width,
                height,
                HWND::default(),
                windows::Win32::UI::WindowsAndMessaging::HMENU::default(),
                hinstance,
                Some(ctx_ptr.cast()),
            )
        };
        match hwnd {
            Ok(hwnd) => {
                let window = SettingsWindow::new(hwnd, ctx, ctx_ptr);
                state.settings = Some(window);
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(hwnd);
                    let _ = SetFocus(hwnd);
                }
            }
            Err(error) => {
                eprintln!(
                    "mrpicker: settings window creation failed (error {})",
                    error.code().0
                );
            }
        }
    }

    pub fn destroy(state: &mut HostState) {
        if let Some(window) = state.settings.take() {
            unsafe {
                let _ = DestroyWindow(window.hwnd);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, LanguageChoice};

    fn assert_inside(inner: UiRect, outer: UiRect, label: &str) {
        assert!(inner.width > 0 && inner.height > 0, "{label}: positive size");
        assert!(inner.left >= outer.left, "{label}: left inside");
        assert!(inner.top >= outer.top, "{label}: top inside");
        assert!(inner.right() <= outer.right(), "{label}: right inside");
        assert!(inner.bottom() <= outer.bottom(), "{label}: bottom inside");
    }

    #[test]
    fn layout_cards_are_spacious_ordered_and_inside_the_client() {
        let client = UiRect::new(0, 0, CLIENT_W, CLIENT_H);
        assert!((520..=580).contains(&CLIENT_W));
        assert!((600..=700).contains(&CLIENT_H));
        let cards = [
            hotkey_card_rect(),
            format_card_rect(),
            behaviour_card_rect(),
            language_card_rect(),
            history_card_rect(),
        ];
        for card in cards {
            assert_inside(card, client, "card");
            assert!(card.width >= 240, "cards keep breathing room");
        }
        for (index, pair) in cards.windows(2).enumerate() {
            if index == 2 {
                // Behaviour and language share a row.
                assert_eq!(pair[0].top, pair[1].top);
                assert!(pair[0].right() + 8 <= pair[1].left);
            } else {
                assert!(
                    pair[0].bottom() + 8 <= pair[1].top,
                    "cards separated at index {index}"
                );
            }
        }
        assert_inside(header_logo_rect(), client, "logo");
        assert_inside(header_title_rect(), client, "title");
        assert_inside(header_subtitle_rect(), client, "subtitle");
        assert!(header_logo_rect().bottom() < hotkey_card_rect().top);
        assert!(history_card_rect().bottom() < footer_line_rect().top);
        assert_inside(about_line_rect(), client, "about line");
        assert_inside(about_desc_rect(), client, "about description");
        assert_inside(status_line_rect(), client, "status line");
    }

    #[test]
    fn card_children_stay_inside_their_cards_without_overlap() {
        let hotkey = hotkey_card_rect();
        assert_inside(hotkey_title_rect(), hotkey, "hotkey title");
        assert_inside(recorder_rect(), hotkey, "recorder");
        assert_inside(hotkey_message_rect(), hotkey, "hotkey message");
        assert!(hotkey_title_rect().bottom() <= recorder_rect().top);
        assert!(recorder_rect().bottom() <= hotkey_message_rect().top);

        let format = format_card_rect();
        assert_inside(format_title_rect(), format, "format title");
        for index in 0..3 {
            assert_inside(format_row_rect(index), format, "format row");
            assert_inside(format_name_rect(index), format_row_rect(index), "format name");
            assert_inside(format_sample_rect(index), format_row_rect(index), "format sample");
            assert_inside(
                format_indicator_rect(index),
                format_row_rect(index),
                "format indicator",
            );
        }
        assert_inside(format_preview_rect(), format, "format preview");
        assert_eq!(format_row_rect(0).top, format_preview_rect().top);
        assert_eq!(format_row_rect(2).bottom(), format_preview_rect().bottom());
        assert!(format_row_rect(0).right() + 8 <= format_preview_rect().left);

        for (index, _) in [
            LanguageChoice::System,
            LanguageChoice::English,
            LanguageChoice::Spanish,
            LanguageChoice::Korean,
        ]
        .into_iter()
        .enumerate()
        {
            assert_inside(
                language_segment_rect(index),
                language_card_rect(),
                "language segment",
            );
        }
        assert_inside(toggle_rect(), autostart_hit_rect(), "toggle");
        assert_inside(autostart_label_rect(), autostart_hit_rect(), "autostart label");
        assert_inside(autostart_hit_rect(), behaviour_card_rect(), "autostart hit area");

        let history = history_card_rect();
        assert_inside(history_title_rect(), history, "history title");
        assert_inside(clear_history_rect(), history, "clear history");
        assert_inside(history_grid_rect(), history, "history grid");
        assert!(history_title_rect().right() <= clear_history_rect().left);
        assert!(history_title_rect().bottom() <= history_grid_rect().top);
    }

    #[test]
    fn header_icon_is_centered_in_the_logo_slot_and_aligned_with_title() {
        let logo = header_logo_rect();
        let icon = header_icon_rect();
        let title = header_title_rect();
        assert_eq!(icon.left, logo.left + (logo.width - icon.width) / 2);
        assert_eq!(icon.top, logo.top + (logo.height - icon.height) / 2);
        assert_eq!(icon.width, 32);
        assert_eq!(icon.height, 32);
        assert_eq!(icon.top + icon.height / 2, title.top + title.height / 2);
    }

    #[test]
    fn history_grid_fills_the_inner_width_and_stays_in_its_card() {
        let card = history_card_rect();
        let grid = history_grid_rect();
        assert_eq!(history_tile_rect(0).left, grid.left);
        assert_eq!(history_tile_rect(4).right(), grid.right());
        assert_eq!(history_tile_rect(19).bottom(), grid.bottom());
        for index in 0..HISTORY_LIMIT {
            let tile = history_tile_rect(index);
            assert_inside(tile, card, "history tile");
            assert_inside(history_tile_swatch_rect(index), tile, "tile swatch");
            assert_inside(history_tile_label_rect(index), tile, "tile label");
            assert!(
                history_tile_swatch_rect(index).right() <= history_tile_label_rect(index).left
            );
            if index % HISTORY_COLUMNS != HISTORY_COLUMNS - 1 {
                assert!(tile.right() + 2 <= history_tile_rect(index + 1).left);
            }
            if index + HISTORY_COLUMNS < HISTORY_LIMIT {
                assert!(tile.bottom() + 2 <= history_tile_rect(index + HISTORY_COLUMNS).top);
            }
        }
    }

    #[test]
    fn hit_test_maps_controls_and_visible_history_tiles() {
        let recorder = recorder_rect();
        assert_eq!(
            hit_test(recorder.left, recorder.top, 0),
            HitTarget::Control(FOCUS_RECORDER)
        );
        assert_eq!(
            hit_test(recorder.right() - 1, recorder.bottom() - 1, 0),
            HitTarget::Control(FOCUS_RECORDER)
        );
        assert_eq!(hit_test(recorder.right(), recorder.top, 0), HitTarget::None);
        assert_eq!(hit_test(10, 10, 20), HitTarget::None);

        for index in 0..3 {
            let row = format_row_rect(index);
            assert_eq!(
                hit_test(row.left + 4, row.top + 4, 20),
                HitTarget::Control(FOCUS_FORMAT_HEX + index)
            );
        }
        let label = autostart_label_rect();
        assert_eq!(
            hit_test(label.left + 4, label.top + 4, 20),
            HitTarget::Control(FOCUS_AUTOSTART)
        );
        for index in 0..4 {
            let segment = language_segment_rect(index);
            assert_eq!(
                hit_test(segment.left + 4, segment.top + 4, 20),
                HitTarget::Control(FOCUS_LANG_SYSTEM + index)
            );
        }
        let clear = clear_history_rect();
        assert_eq!(
            hit_test(clear.left + 4, clear.top + 4, 20),
            HitTarget::Control(FOCUS_CLEAR_HISTORY)
        );

        let tile = history_tile_rect(2);
        assert_eq!(
            hit_test(tile.left + 3, tile.top + 3, 3),
            HitTarget::HistoryTile(2)
        );
        assert_eq!(
            hit_test(tile.left + 3, tile.top + 3, 2),
            HitTarget::None,
            "tiles beyond the current history length are not clickable"
        );
        assert_eq!(hit_test(tile.left + 3, tile.top + 3, 0), HitTarget::None);

        let last = history_tile_rect(19);
        assert_eq!(
            hit_test(last.right() - 1, last.bottom() - 1, 20),
            HitTarget::HistoryTile(19)
        );
    }

    #[test]
    fn tab_and_arrow_navigation_wrap_within_groups_and_controls() {
        assert_eq!(tab_focus(FOCUS_RECORDER, false), FOCUS_FORMAT_HEX);
        assert_eq!(tab_focus(FOCUS_CLEAR_HISTORY, false), FOCUS_RECORDER);
        assert_eq!(tab_focus(FOCUS_RECORDER, true), FOCUS_CLEAR_HISTORY);
        assert_eq!(tab_focus(FOCUS_CLEAR_HISTORY, true), FOCUS_LANG_KOREAN);

        assert_eq!(
            arrow_action(FOCUS_FORMAT_HEX, Arrow::Right),
            NavAction::ChooseFormat {
                focus: FOCUS_FORMAT_RGB,
                format: ColorFormat::Rgb
            }
        );
        assert_eq!(
            arrow_action(FOCUS_FORMAT_HEX, Arrow::Left),
            NavAction::ChooseFormat {
                focus: FOCUS_FORMAT_HSL,
                format: ColorFormat::Hsl
            }
        );
        assert_eq!(
            arrow_action(FOCUS_FORMAT_HSL, Arrow::Down),
            NavAction::ChooseFormat {
                focus: FOCUS_FORMAT_HEX,
                format: ColorFormat::Hex
            }
        );
        assert_eq!(
            arrow_action(FOCUS_LANG_SYSTEM, Arrow::Left),
            NavAction::ChooseLanguage {
                focus: FOCUS_LANG_KOREAN,
                choice: LanguageChoice::Korean
            }
        );
        assert_eq!(
            arrow_action(FOCUS_LANG_SYSTEM, Arrow::Down),
            NavAction::ChooseLanguage {
                focus: FOCUS_LANG_ENGLISH,
                choice: LanguageChoice::English
            }
        );
        assert_eq!(
            arrow_action(FOCUS_LANG_SPANISH, Arrow::Right),
            NavAction::ChooseLanguage {
                focus: FOCUS_LANG_KOREAN,
                choice: LanguageChoice::Korean
            }
        );
        assert_eq!(
            arrow_action(FOCUS_LANG_KOREAN, Arrow::Right),
            NavAction::ChooseLanguage {
                focus: FOCUS_LANG_SYSTEM,
                choice: LanguageChoice::System
            }
        );
        assert_eq!(
            arrow_action(FOCUS_RECORDER, Arrow::Right),
            NavAction::MoveFocus(FOCUS_FORMAT_HEX)
        );
        assert_eq!(
            arrow_action(FOCUS_RECORDER, Arrow::Up),
            NavAction::MoveFocus(FOCUS_CLEAR_HISTORY)
        );
        assert_eq!(
            arrow_action(FOCUS_CLEAR_HISTORY, Arrow::Down),
            NavAction::MoveFocus(FOCUS_RECORDER)
        );
        assert_eq!(
            arrow_action(FOCUS_AUTOSTART, Arrow::Left),
            NavAction::MoveFocus(FOCUS_FORMAT_HSL)
        );
    }

    #[test]
    fn control_action_maps_every_visible_control() {
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_RECORDER)),
            ControlAction::StartRecording
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_FORMAT_HEX)),
            ControlAction::SetFormat(ColorFormat::Hex)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_FORMAT_RGB)),
            ControlAction::SetFormat(ColorFormat::Rgb)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_FORMAT_HSL)),
            ControlAction::SetFormat(ColorFormat::Hsl)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_AUTOSTART)),
            ControlAction::ToggleAutostart
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_LANG_SYSTEM)),
            ControlAction::SetLanguage(LanguageChoice::System)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_LANG_ENGLISH)),
            ControlAction::SetLanguage(LanguageChoice::English)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_LANG_SPANISH)),
            ControlAction::SetLanguage(LanguageChoice::Spanish)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_LANG_KOREAN)),
            ControlAction::SetLanguage(LanguageChoice::Korean)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_CLEAR_HISTORY)),
            ControlAction::ClearHistory
        );
        assert_eq!(
            control_action(HitTarget::HistoryTile(0)),
            ControlAction::CopyHistory
        );
        assert_eq!(control_action(HitTarget::None), ControlAction::None);
    }

    #[test]
    fn recorder_and_format_labels_are_localized() {
        assert_eq!(
            recorder_label(true, Lang::En, "Ctrl+Alt+C"),
            i18n::tr(Lang::En, i18n::HOTKEY_RECORDING)
        );
        assert_eq!(
            recorder_label(true, Lang::Es, "Ctrl+Alt+C"),
            i18n::tr(Lang::Es, i18n::HOTKEY_RECORDING)
        );
        assert_eq!(recorder_label(false, Lang::En, "Ctrl+Alt+C"), "Ctrl+Alt+C");
        assert_eq!(recorder_label(false, Lang::Es, "Ctrl+Alt+C"), "Ctrl+Alt+C");

        let sample = Rgb::new(58, 123, 213);
        let en = format_choice_labels(Lang::En, sample);
        let es = format_choice_labels(Lang::Es, sample);
        assert_eq!(en[0].0, "HEX");
        assert_eq!(en[1].0, "RGB");
        assert_eq!(en[2].0, "HSL");
        assert_eq!(es[0].0, "HEX");
        assert_eq!(en[0].1, "#3a7bd5");
        assert_eq!(en[1].1, "rgb(58, 123, 213)");
        assert_eq!(en[2].1, crate::format::format_color(sample, ColorFormat::Hsl));
        assert_eq!(en, es);
    }
}

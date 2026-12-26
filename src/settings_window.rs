//! Modeless settings window (plain Win32 controls, custom look colors).

#[cfg(windows)]
pub use platform::{SettingsWindow, destroy, refresh_history_if_open, show};

#[cfg(windows)]
mod platform {
    use crate::color::Rgb;
    use crate::config;
    use crate::format::{ColorFormat, format_samples};
    use crate::history::{self, HISTORY_LIMIT};
    use crate::hotkey::{
        HOTKEY_ID, Hotkey, HotkeyErrorKind, HotkeyRegistration, build_chord, is_modifier_vk,
        modifier_bits, parse_hotkey_or_default,
    };
    use crate::host::HostState;
    use crate::i18n::{
        self, Lang, LanguageChoice, ABOUT_DESCRIPTION, ABOUT_VERSION_FORMAT, AUTOSTART_ERROR,
        AUTOSTART_LABEL, FORMAT_HEX, FORMAT_HSL, FORMAT_RGB, FORMAT_SECTION, HISTORY_CLEAR,
        HISTORY_CLEARED, HISTORY_EMPTY, HISTORY_SAVE_FAILED, HISTORY_SECTION, HOTKEY_CANCELLED,
        HOTKEY_ERROR_CONFLICT, HOTKEY_ERROR_FAILED, HOTKEY_ERROR_MISSING_MODIFIER,
        HOTKEY_ERROR_MODIFIER_ONLY, HOTKEY_ERROR_RESTORE, HOTKEY_ERROR_RESERVED_KEY,
        HOTKEY_ERROR_UNSUPPORTED_KEY, HOTKEY_HINT, HOTKEY_RECORDING, HOTKEY_SECTION,
        LANGUAGE_ENGLISH, LANGUAGE_SPANISH, LANGUAGE_SYSTEM, LANGUAGE_SECTION, STATUS_SAVED,
        STATUS_SAVE_FAILED,
    };
    use crate::look;
    use std::ffi::c_void;
    use windows::Win32::Foundation::{
        COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateFontW, CreateSolidBrush, DEFAULT_GUI_FONT, DeleteObject, EndPaint,
        FillRect, GetStockObject, HBRUSH, HDC, HFONT, HGDIOBJ, InvalidateRect, SetBkColor,
        SetBkMode, SetTextColor, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, SetFocus, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        BN_CLICKED, BM_GETCHECK, BM_SETCHECK, BS_AUTOCHECKBOX, BS_AUTORADIOBUTTON, BS_PUSHBUTTON,
        CallWindowProcW, CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA,
        GWLP_WNDPROC, GetClientRect, GetWindowLongPtrW, ICON_BIG, ICON_SMALL, IDC_ARROW,
        LoadCursorW, RegisterClassExW,
        SW_HIDE, SW_SHOW, SW_SHOWNORMAL, SendMessageW, SetForegroundWindow, SetWindowLongPtrW,
        SetWindowTextW, ShowWindow, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_CTLCOLORBTN, WM_CTLCOLOREDIT,
        WM_CTLCOLORSTATIC, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN, WM_KEYUP, WM_KILLFOCUS,
        WM_NCCREATE, WM_NCDESTROY, WM_PAINT, WM_SETFONT, WM_SETICON, WM_SYSCHAR, WM_SYSKEYDOWN,
        WNDCLASSEXW,
        WINDOW_EX_STYLE, WINDOW_STYLE, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_GROUP,
        WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, CREATESTRUCTW,
    };
    use windows::core::PCWSTR;

    const SETTINGS_CLASS: &str = "MrPickerSettings";
    const SETTINGS_TITLE: &str = "mrpicker";
    const CLIENT_W: i32 = 480;
    const CLIENT_H: i32 = 556;
    const SAMPLE_COLOR: Rgb = Rgb::new(58, 123, 213);
    const SWATCH_X: i32 = 414;
    const SWATCH_Y: i32 = 108;
    const SWATCH_SIZE: i32 = 44;
    const HISTORY_X: i32 = 24;
    const HISTORY_TOP: i32 = 342;
    const HISTORY_COLUMNS: usize = 4;
    const HISTORY_COL_WIDTH: i32 = 108;
    const HISTORY_ROW_HEIGHT: i32 = 22;
    const HISTORY_SWATCH_SIZE: i32 = 14;
    const HISTORY_SWATCH_OFFSET_Y: i32 = 2;
    const HISTORY_LABEL_OFFSET_X: i32 = 20;
    const HISTORY_LABEL_WIDTH: i32 = 84;
    const HISTORY_LABEL_HEIGHT: i32 = 18;

    const ID_HOTKEY_RECORDER: i32 = 101;
    const ID_FORMAT_HEX: i32 = 102;
    const ID_FORMAT_RGB: i32 = 103;
    const ID_FORMAT_HSL: i32 = 104;
    const ID_AUTOSTART: i32 = 105;
    const ID_LANG_SYSTEM: i32 = 106;
    const ID_LANG_ENGLISH: i32 = 107;
    const ID_LANG_SPANISH: i32 = 108;
    const ID_CLEAR_HISTORY: i32 = 109;

    pub struct SettingsWindow {
        hwnd: HWND,
        ctx: Box<SettingsContext>,
        ctx_ptr: *mut SettingsContext,
        _small_icon: Option<crate::appicon::AppIcon>,
        _big_icon: Option<crate::appicon::AppIcon>,
    }

    impl SettingsWindow {
        fn new(
            hwnd: HWND,
            ctx: Box<SettingsContext>,
            ctx_ptr: *mut SettingsContext,
            small_icon: Option<crate::appicon::AppIcon>,
            big_icon: Option<crate::appicon::AppIcon>,
        ) -> Self {
            Self {
                hwnd,
                ctx,
                ctx_ptr,
                _small_icon: small_icon,
                _big_icon: big_icon,
            }
        }
    }

    fn set_window_icons(
        hwnd: HWND,
        small: Option<&crate::appicon::AppIcon>,
        big: Option<&crate::appicon::AppIcon>,
    ) {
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
        palette: look::SettingsPalette,
        font: HFONT,
        owns_font: bool,
        background_brush: HBRUSH,
        control_brush: HBRUSH,
        accent_brush: HBRUSH,
        border_brush: HBRUSH,
        sample_brush: HBRUSH,
        window_hwnd: HWND,
        lbl_hotkey_section: HWND,
        btn_recorder: HWND,
        lbl_hotkey_msg: HWND,
        lbl_format_section: HWND,
        radio_hex: HWND,
        radio_rgb: HWND,
        radio_hsl: HWND,
        chk_autostart: HWND,
        lbl_language_section: HWND,
        radio_system: HWND,
        radio_english: HWND,
        radio_spanish: HWND,
        lbl_history_section: HWND,
        btn_clear_history: HWND,
        lbl_history_empty: HWND,
        history_labels: Vec<HWND>,
        lbl_about_line: HWND,
        lbl_about_desc: HWND,
        lbl_status: HWND,
        recording: bool,
        recorder_old_proc: isize,
        hotkey_msg_error: bool,
        status_is_error: bool,
    }

    impl Drop for SettingsContext {
        fn drop(&mut self) {
            unsafe {
                if self.owns_font && !self.font.0.is_null() {
                    let _ = DeleteObject(HGDIOBJ(self.font.0));
                }
                for brush in [
                    self.background_brush,
                    self.control_brush,
                    self.accent_brush,
                    self.border_brush,
                    self.sample_brush,
                ] {
                    if !brush.0.is_null() {
                        let _ = DeleteObject(HGDIOBJ(brush.0));
                    }
                }
            }
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn colorref(rgb: Rgb) -> COLORREF {
        COLORREF(
            u32::from(rgb.r) | (u32::from(rgb.g) << 8) | (u32::from(rgb.b) << 16),
        )
    }

    fn set_text(hwnd: HWND, text: &str) {
        if hwnd.0.is_null() {
            return;
        }
        let text = wide(text);
        unsafe {
            let _ = SetWindowTextW(hwnd, PCWSTR(text.as_ptr()));
        }
    }

    fn set_check(hwnd: HWND, checked: bool) {
        if hwnd.0.is_null() {
            return;
        }
        unsafe {
            SendMessageW(
                hwnd,
                BM_SETCHECK,
                WPARAM(if checked { 1 } else { 0 }),
                LPARAM(0),
            );
        }
    }

    fn is_checked(hwnd: HWND) -> bool {
        if hwnd.0.is_null() {
            return false;
        }
        unsafe { SendMessageW(hwnd, BM_GETCHECK, WPARAM(0), LPARAM(0)).0 != 0 }
    }

    fn create_ui_font(look: &look::ResolvedLook) -> (HFONT, bool) {
        let face = look
            .font
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("Segoe UI");
        let scale = look
            .text_percent
            .unwrap_or(100.0)
            .clamp(80.0, 150.0)
            / 100.0;
        let height = -((14.0 * scale).round() as i32).max(9);
        let face_wide = wide(face);
        let font = unsafe {
            CreateFontW(
                height,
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
                5,
                0,
                PCWSTR(face_wide.as_ptr()),
            )
        };
        if !font.0.is_null() {
            return (font, true);
        }
        let stock = unsafe { GetStockObject(DEFAULT_GUI_FONT) };
        (HFONT(stock.0), false)
    }

    impl SettingsContext {
        fn new(host_hwnd: HWND, host_state: *mut HostState) -> Self {
            let host = unsafe { &*host_state };
            let palette = look::resolve_settings_palette(
                host.look.theme,
                look::system_uses_dark_theme(),
                host.look.accent.as_deref(),
            );
            let (font, owns_font) = create_ui_font(&host.look);
            unsafe {
                let background_brush = CreateSolidBrush(colorref(palette.window_bg));
                let control_brush = CreateSolidBrush(colorref(palette.control_bg));
                let accent_brush = CreateSolidBrush(colorref(palette.accent));
                let border_brush = CreateSolidBrush(colorref(palette.border));
                let sample_brush = CreateSolidBrush(colorref(SAMPLE_COLOR));
                Self {
                    host_state,
                    host_hwnd,
                    lang: host.lang,
                    palette,
                    font,
                    owns_font,
                    background_brush,
                    control_brush,
                    accent_brush,
                    border_brush,
                    sample_brush,
                    window_hwnd: HWND::default(),
                    lbl_hotkey_section: HWND::default(),
                    btn_recorder: HWND::default(),
                    lbl_hotkey_msg: HWND::default(),
                    lbl_format_section: HWND::default(),
                    radio_hex: HWND::default(),
                    radio_rgb: HWND::default(),
                    radio_hsl: HWND::default(),
                    chk_autostart: HWND::default(),
                    lbl_language_section: HWND::default(),
                    radio_system: HWND::default(),
                    radio_english: HWND::default(),
                    radio_spanish: HWND::default(),
                    lbl_history_section: HWND::default(),
                    btn_clear_history: HWND::default(),
                    lbl_history_empty: HWND::default(),
                    history_labels: Vec::new(),
                    lbl_about_line: HWND::default(),
                    lbl_about_desc: HWND::default(),
                    lbl_status: HWND::default(),
                    recording: false,
                    recorder_old_proc: 0,
                    hotkey_msg_error: false,
                    status_is_error: false,
                }
            }
        }

        fn host(&self) -> &HostState {
            unsafe { &*self.host_state }
        }

        fn host_mut(&mut self) -> &mut HostState {
            unsafe { &mut *self.host_state }
        }

        #[allow(clippy::too_many_arguments)]
        unsafe fn create_child(
            &mut self,
            parent: HWND,
            hinstance: HINSTANCE,
            class: &str,
            text: &str,
            style: u32,
            id: i32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
        ) -> HWND {
            let class_wide = wide(class);
            let text_wide = wide(text);
            let menu = windows::Win32::UI::WindowsAndMessaging::HMENU(
                id as isize as *mut c_void,
            );
            let hwnd = match unsafe {
                CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    PCWSTR(class_wide.as_ptr()),
                    PCWSTR(text_wide.as_ptr()),
                    WINDOW_STYLE(style),
                    x,
                    y,
                    width,
                    height,
                    parent,
                    menu,
                    hinstance,
                    None,
                )
            } {
                Ok(hwnd) => hwnd,
                Err(_) => return HWND::default(),
            };
            if !hwnd.0.is_null() && !self.font.0.is_null() {
                unsafe {
                    SendMessageW(
                        hwnd,
                        WM_SETFONT,
                        WPARAM(self.font.0 as usize),
                        LPARAM(1),
                    );
                }
            }
            hwnd
        }

        unsafe fn build_children(&mut self, parent: HWND, hinstance: HINSTANCE) {
            let base = WS_CHILD.0 | WS_VISIBLE.0;
            let x = 24;
            let label_style = base;

            self.lbl_hotkey_section = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    12,
                    432,
                    18,
                )
            };
            self.btn_recorder = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    base | WS_TABSTOP.0 | (BS_PUSHBUTTON as u32),
                    ID_HOTKEY_RECORDER,
                    x,
                    32,
                    240,
                    28,
                )
            };
            if !self.btn_recorder.0.is_null() {
                let old = unsafe {
                    SetWindowLongPtrW(
                        self.btn_recorder,
                        GWLP_WNDPROC,
                        recorder_wndproc as *const () as usize as isize,
                    )
                };
                self.recorder_old_proc = old;
                unsafe {
                    SetWindowLongPtrW(
                        self.btn_recorder,
                        GWLP_USERDATA,
                        self as *mut SettingsContext as isize,
                    );
                }
            }
            self.lbl_hotkey_msg = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    64,
                    432,
                    18,
                )
            };
            self.lbl_format_section = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    90,
                    360,
                    18,
                )
            };
            let radio_style = base | WS_TABSTOP.0 | (BS_AUTORADIOBUTTON as u32);
            self.radio_hex = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    radio_style | WS_GROUP.0,
                    ID_FORMAT_HEX,
                    x,
                    112,
                    380,
                    20,
                )
            };
            self.radio_rgb = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    radio_style,
                    ID_FORMAT_RGB,
                    x,
                    134,
                    380,
                    20,
                )
            };
            self.radio_hsl = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    radio_style,
                    ID_FORMAT_HSL,
                    x,
                    156,
                    380,
                    20,
                )
            };
            self.chk_autostart = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    base | WS_TABSTOP.0 | (BS_AUTOCHECKBOX as u32),
                    ID_AUTOSTART,
                    x,
                    190,
                    432,
                    22,
                )
            };
            self.lbl_language_section = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    220,
                    432,
                    18,
                )
            };
            self.radio_system = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    radio_style | WS_GROUP.0,
                    ID_LANG_SYSTEM,
                    x,
                    240,
                    432,
                    20,
                )
            };
            self.radio_english = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    radio_style,
                    ID_LANG_ENGLISH,
                    x,
                    262,
                    432,
                    20,
                )
            };
            self.radio_spanish = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    radio_style,
                    ID_LANG_SPANISH,
                    x,
                    284,
                    432,
                    20,
                )
            };
            self.window_hwnd = parent;
            self.lbl_history_section = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    314,
                    330,
                    18,
                )
            };
            self.btn_clear_history = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "BUTTON",
                    "",
                    base | WS_TABSTOP.0 | (BS_PUSHBUTTON as u32),
                    ID_CLEAR_HISTORY,
                    376,
                    310,
                    80,
                    24,
                )
            };
            self.lbl_history_empty = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    HISTORY_TOP,
                    432,
                    18,
                )
            };
            self.history_labels.clear();
            for index in 0..HISTORY_LIMIT {
                let column = index % HISTORY_COLUMNS;
                let row = index / HISTORY_COLUMNS;
                let column_x = HISTORY_X + column as i32 * HISTORY_COL_WIDTH;
                let row_y = HISTORY_TOP + row as i32 * HISTORY_ROW_HEIGHT;
                let label = unsafe {
                    self.create_child(
                        parent,
                        hinstance,
                        "STATIC",
                        "",
                        label_style,
                        0,
                        column_x + HISTORY_LABEL_OFFSET_X,
                        row_y,
                        HISTORY_LABEL_WIDTH,
                        HISTORY_LABEL_HEIGHT,
                    )
                };
                self.history_labels.push(label);
            }
            self.lbl_about_line = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    462,
                    432,
                    18,
                )
            };
            self.lbl_about_desc = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    480,
                    432,
                    18,
                )
            };
            self.lbl_status = unsafe {
                self.create_child(
                    parent,
                    hinstance,
                    "STATIC",
                    "",
                    label_style,
                    0,
                    x,
                    506,
                    432,
                    40,
                )
            };
        }
    }

    unsafe fn set_status(ctx: &mut SettingsContext, text: &str, is_error: bool) {
        ctx.status_is_error = is_error;
        set_text(ctx.lbl_status, text);
        if !ctx.lbl_status.0.is_null() {
            unsafe {
                let _ = InvalidateRect(ctx.lbl_status, None, true);
            }
        }
    }

    unsafe fn set_hotkey_message(ctx: &mut SettingsContext, text: &str, is_error: bool) {
        ctx.hotkey_msg_error = is_error;
        set_text(ctx.lbl_hotkey_msg, text);
        if !ctx.lbl_hotkey_msg.0.is_null() {
            unsafe {
                let _ = InvalidateRect(ctx.lbl_hotkey_msg, None, true);
            }
        }
    }

    fn current_hotkey_text(ctx: &SettingsContext) -> String {
        parse_hotkey_or_default(&ctx.host().config.hotkey).format()
    }

    fn format_radio_texts(lang: Lang, sample: Rgb) -> [String; 3] {
        let samples = format_samples(sample);
        [
            format!("{}   {}", i18n::tr(lang, FORMAT_HEX), samples[0].1),
            format!("{}   {}", i18n::tr(lang, FORMAT_RGB), samples[1].1),
            format!("{}   {}", i18n::tr(lang, FORMAT_HSL), samples[2].1),
        ]
    }

    fn latest_sample_color(ctx: &SettingsContext) -> Rgb {
        ctx.host()
            .history
            .latest_color()
            .unwrap_or(SAMPLE_COLOR)
    }

    fn update_format_radio_texts(ctx: &mut SettingsContext) {
        let lang = ctx.lang;
        let sample = latest_sample_color(ctx);
        let texts = format_radio_texts(lang, sample);
        set_text(ctx.radio_hex, &texts[0]);
        set_text(ctx.radio_rgb, &texts[1]);
        set_text(ctx.radio_hsl, &texts[2]);
    }

    fn update_sample_brush(ctx: &mut SettingsContext, color: Rgb) {
        let brush = unsafe { CreateSolidBrush(colorref(color)) };
        if brush.0.is_null() {
            return;
        }
        let old = std::mem::replace(&mut ctx.sample_brush, brush);
        if !old.0.is_null() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(old.0));
            }
        }
    }

    fn refresh_history(ctx: &mut SettingsContext) {
        let entries: Vec<String> = ctx.host().history.entries().to_vec();
        let empty = entries.is_empty();
        for (index, label) in ctx.history_labels.iter().copied().enumerate() {
            if label.0.is_null() {
                continue;
            }
            if let Some(hex) = entries.get(index) {
                set_text(label, hex);
                unsafe {
                    let _ = ShowWindow(label, SW_SHOW);
                }
            } else {
                set_text(label, "");
                unsafe {
                    let _ = ShowWindow(label, SW_HIDE);
                }
            }
        }
        if !ctx.lbl_history_empty.0.is_null() {
            if empty {
                let lang = ctx.lang;
                set_text(ctx.lbl_history_empty, i18n::tr(lang, HISTORY_EMPTY));
            } else {
                // Clear the text as well as hiding: the static must never show
                // "No colours yet" over a populated grid.
                set_text(ctx.lbl_history_empty, "");
            }
            unsafe {
                let _ = ShowWindow(
                    ctx.lbl_history_empty,
                    if empty { SW_SHOW } else { SW_HIDE },
                );
            }
        }
        let sample = entries
            .first()
            .and_then(|hex| crate::color::parse_hex(hex))
            .unwrap_or(SAMPLE_COLOR);
        update_sample_brush(ctx, sample);
        update_format_radio_texts(ctx);
        if !ctx.window_hwnd.0.is_null() {
            unsafe {
                let _ = InvalidateRect(ctx.window_hwnd, None, false);
            }
        }
    }

    fn sync_control_states(ctx: &mut SettingsContext) {
        let host = ctx.host();
        let format = host.config.default_format;
        set_check(ctx.radio_hex, format == ColorFormat::Hex);
        set_check(ctx.radio_rgb, format == ColorFormat::Rgb);
        set_check(ctx.radio_hsl, format == ColorFormat::Hsl);
        let choice = i18n::language_choice(host.config.language.as_deref());
        set_check(ctx.radio_system, choice == LanguageChoice::System);
        set_check(ctx.radio_english, choice == LanguageChoice::English);
        set_check(ctx.radio_spanish, choice == LanguageChoice::Spanish);
        let autostart_on = crate::autostart::is_on();
        if host.config.autostart != autostart_on {
            // Keep the in-memory snapshot in sync with the registry without
            // enabling or disabling autostart on its own.
            ctx.host_mut().config.autostart = autostart_on;
        }
        set_check(ctx.chk_autostart, autostart_on);
        if !ctx.recording {
            set_text(ctx.btn_recorder, &current_hotkey_text(ctx));
        }
    }

    fn apply_language_labels(ctx: &mut SettingsContext) {
        let lang = ctx.lang;
        ctx.hotkey_msg_error = false;
        set_text(ctx.lbl_hotkey_section, i18n::tr(lang, HOTKEY_SECTION));
        set_text(ctx.lbl_hotkey_msg, i18n::tr(lang, HOTKEY_HINT));
        set_text(ctx.lbl_format_section, i18n::tr(lang, FORMAT_SECTION));
        update_format_radio_texts(ctx);
        set_text(ctx.chk_autostart, i18n::tr(lang, AUTOSTART_LABEL));
        set_text(ctx.lbl_language_section, i18n::tr(lang, LANGUAGE_SECTION));
        set_text(ctx.radio_system, i18n::tr(lang, LANGUAGE_SYSTEM));
        set_text(ctx.radio_english, i18n::tr(lang, LANGUAGE_ENGLISH));
        set_text(ctx.radio_spanish, i18n::tr(lang, LANGUAGE_SPANISH));
        set_text(ctx.lbl_history_section, i18n::tr(lang, HISTORY_SECTION));
        set_text(ctx.btn_clear_history, i18n::tr(lang, HISTORY_CLEAR));
        set_text(ctx.lbl_history_empty, i18n::tr(lang, HISTORY_EMPTY));
        set_text(
            ctx.lbl_about_line,
            &i18n::tr_fmt(lang, ABOUT_VERSION_FORMAT, env!("CARGO_PKG_VERSION")),
        );
        set_text(ctx.lbl_about_desc, i18n::tr(lang, ABOUT_DESCRIPTION));
        if ctx.recording {
            set_text(ctx.btn_recorder, i18n::tr(lang, HOTKEY_RECORDING));
        }
        sync_control_states(ctx);
    }

    fn refresh_from_state(ctx: &mut SettingsContext) {
        let host_lang = ctx.host().lang;
        ctx.lang = host_lang;
        apply_language_labels(ctx);
        refresh_history(ctx);
    }

    fn clear_history(ctx: &mut SettingsContext) {
        ctx.host_mut().history.clear();
        let save_result = history::save(&ctx.host().history);
        refresh_history(ctx);
        let lang = ctx.lang;
        match save_result {
            Ok(()) => unsafe {
                set_status(ctx, i18n::tr(lang, HISTORY_CLEARED), false);
            },
            Err(error) => {
                eprintln!("mrpicker: could not save history: {error}");
                let message = i18n::tr_fmt(lang, HISTORY_SAVE_FAILED, &error.to_string());
                unsafe {
                    set_status(ctx, &message, true);
                }
            }
        }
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

    fn finish_recording(ctx: &mut SettingsContext) {
        ctx.recording = false;
        let chord_text = current_hotkey_text(ctx);
        set_text(ctx.btn_recorder, &chord_text);
    }

    fn cancel_recording(ctx: &mut SettingsContext, cancelled_by_user: bool) {
        ctx.recording = false;
        let chord_text = current_hotkey_text(ctx);
        set_text(ctx.btn_recorder, &chord_text);
        let lang = ctx.lang;
        if cancelled_by_user {
            unsafe {
                set_hotkey_message(ctx, i18n::tr(lang, HOTKEY_CANCELLED), false);
            }
        } else {
            unsafe {
                set_hotkey_message(ctx, i18n::tr(lang, HOTKEY_HINT), false);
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
                        unsafe {
                            set_hotkey_message(ctx, i18n::tr(lang, HOTKEY_HINT), false);
                            set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
                        }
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
                        unsafe {
                            set_status(ctx, &message, true);
                        }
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
                unsafe {
                    set_hotkey_message(ctx, &message, true);
                }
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
        if vk == crate::hotkey::VK_ESCAPE {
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
                    return true;
                }
                true
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = chord_error_text(lang, error);
                unsafe {
                    set_hotkey_message(ctx, message, true);
                }
                true
            }
        }
    }

    fn apply_format(ctx: &mut SettingsContext, format: ColorFormat) {
        if ctx.host().config.default_format == format {
            sync_control_states(ctx);
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.default_format = format;
        match config::save(&candidate) {
            Ok(()) => {
                ctx.host_mut().config = candidate;
                sync_control_states(ctx);
                let lang = ctx.lang;
                unsafe {
                    set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
                }
            }
            Err(error) => {
                sync_control_states(ctx);
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                unsafe {
                    set_status(ctx, &message, true);
                }
            }
        }
    }

    fn apply_language(ctx: &mut SettingsContext, choice: LanguageChoice) {
        if i18n::language_choice(ctx.host().config.language.as_deref()) == choice {
            sync_control_states(ctx);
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
                apply_language_labels(ctx);
                unsafe {
                    set_status(ctx, i18n::tr(new_lang, STATUS_SAVED), false);
                }
            }
            Err(error) => {
                sync_control_states(ctx);
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                unsafe {
                    set_status(ctx, &message, true);
                }
            }
        }
    }

    fn apply_autostart(ctx: &mut SettingsContext, desired: bool) {
        let previous = crate::autostart::is_on();
        if desired == previous {
            sync_control_states(ctx);
            return;
        }
        if let Err(error) = crate::autostart::set(desired) {
            sync_control_states(ctx);
            let lang = ctx.lang;
            let message = i18n::tr_fmt(lang, AUTOSTART_ERROR, &error.to_string());
            unsafe {
                set_status(ctx, &message, true);
            }
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.autostart = desired;
        match config::save(&candidate) {
            Ok(()) => {
                ctx.host_mut().config = candidate;
                sync_control_states(ctx);
                let lang = ctx.lang;
                unsafe {
                    set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
                }
            }
            Err(error) => {
                let _ = crate::autostart::set(previous);
                sync_control_states(ctx);
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                unsafe {
                    set_status(ctx, &message, true);
                }
            }
        }
    }

    fn text_color_for(ctx: &SettingsContext, target: HWND) -> Rgb {
        if target == ctx.lbl_status && ctx.status_is_error {
            return ctx.palette.error;
        }
        if target == ctx.lbl_hotkey_msg && ctx.hotkey_msg_error {
            return ctx.palette.error;
        }
        if target == ctx.lbl_hotkey_msg
            || target == ctx.lbl_history_empty
            || target == ctx.lbl_about_desc
        {
            return ctx.palette.muted_text;
        }
        ctx.palette.text
    }

    unsafe extern "system" fn recorder_wndproc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let ctx_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) }
            as *mut SettingsContext;
        if ctx_ptr.is_null() {
            return LRESULT(0);
        }
        let ctx = unsafe { &mut *ctx_ptr };
        if ctx.recording {
            match message {
                WM_KEYDOWN | WM_SYSKEYDOWN => {
                    let vk = wparam.0 as u32;
                    let _ = handle_recorder_key(ctx, vk);
                    return LRESULT(0);
                }
                WM_KEYUP | WM_CHAR | WM_SYSCHAR => return LRESULT(0),
                WM_KILLFOCUS => {
                    cancel_recording(ctx, false);
                }
                _ => {}
            }
        }
        let old = ctx.recorder_old_proc;
        if old == 0 {
            return LRESULT(0);
        }
        let old_proc: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
            unsafe { std::mem::transmute(old) };
        unsafe {
            CallWindowProcW(
                Some(old_proc),
                hwnd,
                message,
                wparam,
                lparam,
            )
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
        let ctx_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) }
            as *mut SettingsContext;
        if !ctx_ptr.is_null() {
            let ctx = unsafe { &mut *ctx_ptr };
            match message {
                windows::Win32::UI::WindowsAndMessaging::WM_CREATE => {
                    if let Ok(hinstance) = unsafe { GetModuleHandleW(None) } {
                        unsafe {
                            ctx.build_children(hwnd, hinstance.into());
                        }
                        refresh_from_state(ctx);
                    }
                    return LRESULT(0);
                }
                WM_COMMAND => {
                    let id = (wparam.0 & 0xFFFF) as i32;
                    let code = ((wparam.0 >> 16) & 0xFFFF) as u32;
                    if code == BN_CLICKED {
                        match id {
                            ID_HOTKEY_RECORDER => {
                                if !ctx.recording {
                                    ctx.recording = true;
                                    let lang = ctx.lang;
                                    set_text(
                                        ctx.btn_recorder,
                                        i18n::tr(lang, HOTKEY_RECORDING),
                                    );
                                    unsafe {
                                        set_hotkey_message(ctx, "", false);
                                        let _ = SetFocus(ctx.btn_recorder);
                                    }
                                }
                            }
                            ID_FORMAT_HEX => apply_format(ctx, ColorFormat::Hex),
                            ID_FORMAT_RGB => apply_format(ctx, ColorFormat::Rgb),
                            ID_FORMAT_HSL => apply_format(ctx, ColorFormat::Hsl),
                            ID_AUTOSTART => {
                                let desired = is_checked(ctx.chk_autostart);
                                apply_autostart(ctx, desired);
                            }
                            ID_LANG_SYSTEM => apply_language(ctx, LanguageChoice::System),
                            ID_LANG_ENGLISH => apply_language(ctx, LanguageChoice::English),
                            ID_LANG_SPANISH => apply_language(ctx, LanguageChoice::Spanish),
                            ID_CLEAR_HISTORY => clear_history(ctx),
                            _ => {}
                        }
                    }
                    return LRESULT(0);
                }
                WM_CTLCOLORSTATIC => {
                    let hdc = HDC(wparam.0 as *mut c_void);
                    let target = HWND(lparam.0 as *mut c_void);
                    let rgb = text_color_for(ctx, target);
                    unsafe {
                        let _ = SetBkColor(hdc, colorref(ctx.palette.window_bg));
                        let _ = SetTextColor(hdc, colorref(rgb));
                        let _ = SetBkMode(hdc, TRANSPARENT);
                    }
                    return LRESULT(ctx.background_brush.0 as isize);
                }
                WM_CTLCOLORBTN => {
                    let hdc = HDC(wparam.0 as *mut c_void);
                    unsafe {
                        let _ = SetBkColor(hdc, colorref(ctx.palette.window_bg));
                        let _ = SetTextColor(hdc, colorref(ctx.palette.control_text));
                        let _ = SetBkMode(hdc, TRANSPARENT);
                    }
                    return LRESULT(ctx.background_brush.0 as isize);
                }
                WM_CTLCOLOREDIT => {
                    let hdc = HDC(wparam.0 as *mut c_void);
                    unsafe {
                        let _ = SetBkColor(hdc, colorref(ctx.palette.control_bg));
                        let _ = SetTextColor(hdc, colorref(ctx.palette.control_text));
                    }
                    return LRESULT(ctx.control_brush.0 as isize);
                }
                WM_ERASEBKGND => return LRESULT(1),
                WM_PAINT => {
                    let mut paint = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
                    let hdc = unsafe { BeginPaint(hwnd, &mut paint) };
                    let mut rect = RECT::default();
                    unsafe {
                        let _ = GetClientRect(hwnd, &mut rect);
                        let bg = RECT {
                            left: 0,
                            top: 0,
                            right: rect.right,
                            bottom: rect.bottom,
                        };
                        let _ = FillRect(hdc, &bg, ctx.background_brush);
                        let strip = RECT {
                            left: 0,
                            top: 0,
                            right: 4,
                            bottom: rect.bottom,
                        };
                        let _ = FillRect(hdc, &strip, ctx.accent_brush);
                        let border = RECT {
                            left: SWATCH_X,
                            top: SWATCH_Y,
                            right: SWATCH_X + SWATCH_SIZE,
                            bottom: SWATCH_Y + SWATCH_SIZE,
                        };
                        let _ = FillRect(hdc, &border, ctx.accent_brush);
                        let inner = RECT {
                            left: SWATCH_X + 2,
                            top: SWATCH_Y + 2,
                            right: SWATCH_X + SWATCH_SIZE - 2,
                            bottom: SWATCH_Y + SWATCH_SIZE - 2,
                        };
                        let _ = FillRect(hdc, &inner, ctx.sample_brush);
                        for (index, hex) in ctx
                            .host()
                            .history
                            .entries()
                            .iter()
                            .enumerate()
                            .take(HISTORY_LIMIT)
                        {
                            let Some(rgb) = crate::color::parse_hex(hex) else {
                                continue;
                            };
                            let column = (index % HISTORY_COLUMNS) as i32;
                            let row = (index / HISTORY_COLUMNS) as i32;
                            let x = HISTORY_X + column * HISTORY_COL_WIDTH;
                            let y = HISTORY_TOP
                                + row * HISTORY_ROW_HEIGHT
                                + HISTORY_SWATCH_OFFSET_Y;
                            let border = RECT {
                                left: x,
                                top: y,
                                right: x + HISTORY_SWATCH_SIZE,
                                bottom: y + HISTORY_SWATCH_SIZE,
                            };
                            let _ = FillRect(hdc, &border, ctx.border_brush);
                            let fill = RECT {
                                left: x + 1,
                                top: y + 1,
                                right: x + HISTORY_SWATCH_SIZE - 1,
                                bottom: y + HISTORY_SWATCH_SIZE - 1,
                            };
                            let color_brush = CreateSolidBrush(colorref(rgb));
                            if !color_brush.0.is_null() {
                                let _ = FillRect(hdc, &fill, color_brush);
                                let _ = DeleteObject(HGDIOBJ(color_brush.0));
                            }
                        }
                        let _ = EndPaint(hwnd, &paint);
                    }
                    return LRESULT(0);
                }
                WM_CLOSE => {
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
            let _ = RegisterClassExW(&class);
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
            refresh_history(ctx);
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
            }
            return;
        }

        let host_state = state as *mut HostState;
        let mut ctx = Box::new(SettingsContext::new(host_hwnd, host_state));
        let ctx_ptr = &mut *ctx as *mut SettingsContext;

        let Ok(hinstance) = (unsafe { GetModuleHandleW(None) }) else {
            return;
        };
        let hinstance: HINSTANCE = hinstance.into();
        register_settings_class(hinstance);

        let class_wide = wide(SETTINGS_CLASS);
        let title_wide = wide(SETTINGS_TITLE);
        let style = WS_OVERLAPPED
            | WS_CAPTION
            | WS_SYSMENU
            | WS_MINIMIZEBOX
            | WS_CLIPCHILDREN;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: CLIENT_W,
            bottom: CLIENT_H,
        };
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::AdjustWindowRectEx(
                &mut rect,
                style,
                false,
                WINDOW_EX_STYLE(0),
            );
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let small_icon = crate::appicon::app_icon_small();
        let big_icon = crate::appicon::app_icon_big();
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
                set_window_icons(hwnd, small_icon.as_ref(), big_icon.as_ref());
                let window = SettingsWindow::new(hwnd, ctx, ctx_ptr, small_icon, big_icon);
                state.settings = Some(window);
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(hwnd);
                }
            }
            Err(error) => {
                eprintln!("mrpicker: settings window creation failed (error {})", error.code().0);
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

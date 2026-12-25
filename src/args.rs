//! Pure command-line parsing for mrpicker.

use crate::look::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Command {
    #[default]
    Open,
    Pick,
    Settings,
    Resident,
    Quit,
    Uninstall,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Args {
    pub theme: Option<Theme>,
    pub lang: Option<String>,
    pub command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Remote {
    Open,
    Pick,
    Settings,
    Resident,
    Quit,
    Uninstall,
}

pub type RemoteCommand = Remote;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenReply {
    Quit,
    KeepRunning,
}

pub const VERSION_SEGMENT_MAX: u32 = 1023;

pub fn parse_args<I, S>(args: I) -> Args
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let tokens: Vec<String> = args
        .into_iter()
        .map(|token| token.as_ref().to_string())
        .collect();
    let mut parsed = Args::default();
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index].as_str();
        if token == "--theme" || token == "--lang" {
            let is_theme = token == "--theme";
            let value = if index + 1 < tokens.len() && !tokens[index + 1].starts_with('-') {
                index += 1;
                Some(tokens[index].as_str())
            } else {
                None
            };
            if let Some(raw) = value {
                if is_theme {
                    if let Some(theme) = Theme::parse(raw) {
                        parsed.theme = Some(theme);
                    }
                } else {
                    let trimmed = raw.trim();
                    if !trimmed.is_empty() {
                        parsed.lang = Some(trimmed.to_string());
                    }
                }
            }
        } else if let Some(raw) = token.strip_prefix("--theme=") {
            if let Some(theme) = Theme::parse(raw) {
                parsed.theme = Some(theme);
            }
        } else if let Some(raw) = token.strip_prefix("--lang=") {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                parsed.lang = Some(trimmed.to_string());
            }
        } else if let Some(command) = flag_command(token)
            && command_rank(command) > command_rank(parsed.command)
        {
            parsed.command = command;
        }
        index += 1;
    }
    parsed
}

fn flag_command(token: &str) -> Option<Command> {
    match token {
        "--pick" => Some(Command::Pick),
        "--settings" => Some(Command::Settings),
        "--resident" => Some(Command::Resident),
        "--quit" => Some(Command::Quit),
        "--uninstall" => Some(Command::Uninstall),
        _ => None,
    }
}

fn command_rank(command: Command) -> u8 {
    match command {
        Command::Open => 0,
        Command::Resident => 1,
        Command::Settings => 2,
        Command::Pick => 3,
        Command::Quit => 4,
        Command::Uninstall => 5,
    }
}

pub fn parse_env() -> Args {
    let mut args = std::env::args();
    let _ = args.next();
    parse_args(args)
}

fn parse_version_segment(raw: Option<&str>) -> u32 {
    let text = raw.unwrap_or("").trim_start();
    let mut value: u32 = 0;
    let mut seen_digit = false;
    for ch in text.chars() {
        let Some(digit) = ch.to_digit(10) else {
            break;
        };
        seen_digit = true;
        value = value
            .saturating_mul(10)
            .saturating_add(digit)
            .min(VERSION_SEGMENT_MAX);
    }
    if seen_digit { value } else { 0 }
}

pub fn pack_version(version: &str) -> u32 {
    let trimmed = version.trim();
    let cleaned = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let mut segments = cleaned.split('.');
    let major = parse_version_segment(segments.next());
    let minor = parse_version_segment(segments.next());
    let patch = parse_version_segment(segments.next());
    (major << 20) | (minor << 10) | patch
}

pub fn reply_to_open(running_version: u32, sender_version: u32) -> OpenReply {
    if sender_version > running_version {
        OpenReply::Quit
    } else {
        OpenReply::KeepRunning
    }
}

pub fn sender_should_replace(sender_version: u32, running_version: u32) -> bool {
    sender_version > running_version
}

impl Args {
    pub fn remote_command(&self) -> Option<Remote> {
        self.command.to_remote()
    }
}

impl Command {
    pub fn to_remote(self) -> Option<Remote> {
        match self {
            Command::Open => Some(Remote::Open),
            Command::Pick => Some(Remote::Pick),
            Command::Settings => Some(Remote::Settings),
            Command::Quit => Some(Remote::Quit),
            Command::Uninstall => Some(Remote::Uninstall),
            Command::Resident => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Args {
        parse_args(args.iter().copied())
    }

    #[test]
    fn default_is_open_with_no_theme_or_lang() {
        let args = parse(&[]);
        assert_eq!(args.command, Command::Open);
        assert_eq!(args.theme, None);
        assert_eq!(args.lang, None);
        assert_eq!(args.remote_command(), Some(Remote::Open));
    }

    #[test]
    fn theme_accepts_both_flag_forms_and_all_values() {
        for (text, theme) in [
            ("system", Theme::System),
            ("light", Theme::Light),
            ("dark", Theme::Dark),
            ("black", Theme::Black),
        ] {
            assert_eq!(
                parse(&["--theme", text]).theme,
                Some(theme),
                "space form {text}"
            );
            assert_eq!(
                parse(&[&format!("--theme={text}")]).theme,
                Some(theme),
                "equals form {text}"
            );
        }
    }

    #[test]
    fn theme_invalid_or_empty_value_is_ignored() {
        assert_eq!(parse(&["--theme", "purple"]).theme, None);
        assert_eq!(parse(&["--theme="]).theme, None);
        assert_eq!(parse(&["--theme", "--pick"]).theme, None);
    }

    #[test]
    fn lang_accepts_both_flag_forms() {
        assert_eq!(parse(&["--lang", "es"]).lang.as_deref(), Some("es"));
        assert_eq!(
            parse(&["--lang=es-CO"]).lang.as_deref(),
            Some("es-CO")
        );
        assert_eq!(parse(&["--lang="]).lang, None);
    }

    #[test]
    fn commands_parse_all_flags() {
        for (flag, command, remote) in [
            ("--pick", Command::Pick, Some(Remote::Pick)),
            ("--settings", Command::Settings, Some(Remote::Settings)),
            ("--resident", Command::Resident, None),
            ("--quit", Command::Quit, Some(Remote::Quit)),
            ("--uninstall", Command::Uninstall, Some(Remote::Uninstall)),
        ] {
            let args = parse(&[flag]);
            assert_eq!(args.command, command, "{flag}");
            assert_eq!(args.remote_command(), remote, "{flag}");
        }
    }

    #[test]
    fn missing_value_leaves_next_option_intact() {
        let args = parse(&["--theme", "--pick"]);
        assert_eq!(args.theme, None);
        assert_eq!(args.command, Command::Pick);

        let args = parse(&["--lang", "--quit"]);
        assert_eq!(args.lang, None);
        assert_eq!(args.command, Command::Quit);

        let args = parse(&["--theme", "--lang", "es", "--settings"]);
        assert_eq!(args.theme, None);
        assert_eq!(args.lang.as_deref(), Some("es"));
        assert_eq!(args.command, Command::Settings);
    }

    #[test]
    fn leading_exe_path_and_unknown_args_are_ignored() {
        let args = parse(&[
            r"C:\Program Files\mrpicker\mrpicker.exe",
            "--theme",
            "dark",
            "--bogus",
            "value",
            "--unknown=1",
            "--pick",
            "stray",
        ]);
        assert_eq!(args.theme, Some(Theme::Dark));
        assert_eq!(args.command, Command::Pick);
    }

    #[test]
    fn command_precedence_is_deterministic() {
        assert_eq!(parse(&["--pick", "--settings"]).command, Command::Pick);
        assert_eq!(parse(&["--settings", "--pick"]).command, Command::Pick);
        assert_eq!(parse(&["--resident", "--pick"]).command, Command::Pick);
        assert_eq!(parse(&["--pick", "--quit"]).command, Command::Quit);
        assert_eq!(parse(&["--quit", "--uninstall"]).command, Command::Uninstall);
        assert_eq!(parse(&["--resident"]).command, Command::Resident);
        assert_eq!(parse(&["--settings"]).command, Command::Settings);
    }

    #[test]
    fn last_valid_value_flag_wins() {
        let args = parse(&["--theme", "light", "--theme=dark", "--lang", "es", "--lang=fr"]);
        assert_eq!(args.theme, Some(Theme::Dark));
        assert_eq!(args.lang.as_deref(), Some("fr"));
        let args = parse(&["--theme", "light", "--theme", "bogus"]);
        assert_eq!(args.theme, Some(Theme::Light));
    }

    #[test]
    fn version_packing_uses_ten_bits_per_segment() {
        assert_eq!(pack_version("0.0.0"), 0);
        assert_eq!(pack_version("0.1.0"), 1 << 10);
        assert_eq!(pack_version("1.2.3"), (1 << 20) | (2 << 10) | 3);
        assert_eq!(pack_version("1.2.3-beta.1"), (1 << 20) | (2 << 10) | 3);
        assert_eq!(pack_version("1.2.3+build"), (1 << 20) | (2 << 10) | 3);
        assert_eq!(pack_version("v1.2.3"), (1 << 20) | (2 << 10) | 3);
        assert_eq!(pack_version("2.5"), (2 << 20) | (5 << 10));
        assert_eq!(
            pack_version("2000.3000.4000"),
            (1023 << 20) | (1023 << 10) | 1023
        );
        assert_eq!(
            pack_version("999999999999999999999.1.2"),
            (1023 << 20) | (1 << 10) | 2
        );
        assert_eq!(pack_version("abc"), 0);
    }

    #[test]
    fn newer_open_asks_older_instance_to_quit_and_older_open_never_evicts() {
        let older = pack_version("1.2.3");
        let newer = pack_version("1.2.4");

        assert_eq!(reply_to_open(older, newer), OpenReply::Quit);
        assert_eq!(reply_to_open(newer, older), OpenReply::KeepRunning);
        assert_eq!(reply_to_open(older, older), OpenReply::KeepRunning);

        assert_eq!(reply_to_open(pack_version("1.1.9"), pack_version("1.2.0")), OpenReply::Quit);
        assert_eq!(reply_to_open(pack_version("1.2.0"), pack_version("1.1.9")), OpenReply::KeepRunning);
        assert_eq!(reply_to_open(pack_version("0.9.9"), pack_version("1.0.0")), OpenReply::Quit);

        assert!(sender_should_replace(newer, older));
        assert!(!sender_should_replace(older, newer));
        assert!(!sender_should_replace(older, older));
    }

    #[test]
    fn remote_mapping_excludes_resident() {
        assert_eq!(Command::Open.to_remote(), Some(Remote::Open));
        assert_eq!(Command::Pick.to_remote(), Some(Remote::Pick));
        assert_eq!(Command::Settings.to_remote(), Some(Remote::Settings));
        assert_eq!(Command::Quit.to_remote(), Some(Remote::Quit));
        assert_eq!(Command::Uninstall.to_remote(), Some(Remote::Uninstall));
        assert_eq!(Command::Resident.to_remote(), None);
    }
}

//! Bounded recent-colour history persisted as JSON in mrpicker's state file.

use crate::color::Rgb;
use std::io;
use std::path::{Path, PathBuf};

pub const HISTORY_LIMIT: usize = 20;
pub const HISTORY_JSON_KEY: &str = "history";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct History {
    entries: Vec<String>,
}

impl History {
    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn latest_color(&self) -> Option<Rgb> {
        self.entries
            .first()
            .and_then(|hex| crate::color::parse_hex(hex))
    }

    pub fn record(&mut self, rgb: Rgb) {
        self.insert_canonical(rgb.to_hex());
    }

    pub fn push_hex(&mut self, raw: &str) -> bool {
        let Some(rgb) = crate::color::parse_hex(raw) else {
            return false;
        };
        self.insert_canonical(rgb.to_hex());
        true
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    fn insert_canonical(&mut self, hex: String) {
        self.entries
            .retain(|entry| !entry.eq_ignore_ascii_case(&hex));
        self.entries.insert(0, hex);
        if self.entries.len() > HISTORY_LIMIT {
            self.entries.truncate(HISTORY_LIMIT);
        }
    }
}

/// Tolerant JSON reader: missing/bad JSON or bad entries never panic; invalid
/// colours are skipped and valid ones are normalized, deduplicated and capped.
pub fn parse(input: &str) -> History {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return History::default();
    };
    let items = value
        .as_object()
        .and_then(|object| object.get(HISTORY_JSON_KEY))
        .and_then(serde_json::Value::as_array);
    let Some(items) = items else {
        return History::default();
    };
    let mut history = History::default();
    // Walk newest-last-to-first so inserting at the front keeps the file order.
    for item in items.iter().rev() {
        if let Some(raw) = item.as_str() {
            history.push_hex(raw);
        }
    }
    history
}

pub fn serialize(history: &History) -> String {
    serde_json::json!({ HISTORY_JSON_KEY: history.entries }).to_string()
}

/// `%LOCALAPPDATA%\mrpicker\mrpicker-state.json`, or next to rustyfiles'
/// settings when `RUSTYFILES_CONFIG_DIR` is set (see `crate::paths`).
pub fn history_path() -> Option<PathBuf> {
    crate::paths::state_file_from_env()
}

pub fn load() -> History {
    match history_path() {
        Some(path) => load_from_path(&path),
        None => History::default(),
    }
}

pub fn load_from_path(path: &Path) -> History {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(_) => History::default(),
    }
}

pub fn save(history: &History) -> io::Result<()> {
    let path = history_path().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "state directory is unavailable")
    })?;
    save_to_path(&path, history)
}

/// Atomic write via a temp file in the same directory followed by a rename.
pub fn save_to_path(path: &Path, history: &History) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let mut temp_os = path.as_os_str().to_os_string();
    temp_os.push(".tmp");
    let temp_path = PathBuf::from(temp_os);
    let text = serialize(history);
    if let Err(error) = std::fs::write(&temp_path, text.as_bytes()) {
        let _ = std::fs::remove_file(&temp_path);
        return Err(error);
    }
    match std::fs::rename(&temp_path, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&temp_path);
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!(
                "mrpicker-history-test-{}-{nanos}",
                std::process::id()
            ));
            std::fs::create_dir_all(&path).expect("create temp dir");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    fn hex_entries(history: &History) -> Vec<&str> {
        history.entries().iter().map(String::as_str).collect()
    }

    #[test]
    fn new_history_is_empty() {
        let history = History::default();
        assert!(history.is_empty());
        assert_eq!(history.len(), 0);
        assert!(history.entries().is_empty());
        assert_eq!(history.latest_color(), None);
    }

    #[test]
    fn record_pushes_newest_first_as_lowercase_hex() {
        let mut history = History::default();
        history.record(Rgb::new(255, 0, 0));
        history.record(Rgb::new(0, 255, 0));
        history.record(Rgb::new(0, 0, 255));
        assert_eq!(
            hex_entries(&history),
            vec!["#0000ff", "#00ff00", "#ff0000"]
        );
        assert_eq!(history.len(), 3);
        assert_eq!(history.latest_color(), Some(Rgb::new(0, 0, 255)));
    }

    #[test]
    fn recording_existing_colour_moves_it_to_front_without_duplicating() {
        let mut history = History::default();
        history.record(Rgb::new(255, 0, 0));
        history.record(Rgb::new(0, 255, 0));
        history.record(Rgb::new(0, 0, 255));

        assert!(history.push_hex(" #00FF00 "));
        assert_eq!(
            hex_entries(&history),
            vec!["#00ff00", "#0000ff", "#ff0000"]
        );
        assert_eq!(history.len(), 3);

        history.record(Rgb::new(255, 0, 0));
        assert_eq!(
            hex_entries(&history),
            vec!["#ff0000", "#00ff00", "#0000ff"]
        );
        assert_eq!(history.len(), 3);

        assert!(history.push_hex("#00ff00"));
        assert_eq!(
            hex_entries(&history),
            vec!["#00ff00", "#ff0000", "#0000ff"]
        );
    }

    #[test]
    fn invalid_push_hex_is_rejected_without_changing_history() {
        let mut history = History::default();
        history.record(Rgb::new(1, 2, 3));
        for bad in ["", "bogus", "#12345", "#gggggg", "rgb(1, 2, 3)"] {
            assert!(!history.push_hex(bad), "input={bad:?}");
            assert_eq!(hex_entries(&history), vec!["#010203"]);
        }
    }

    #[test]
    fn history_caps_at_twenty_and_drops_the_oldest() {
        let mut history = History::default();
        for value in 0..25u8 {
            history.record(Rgb::new(value, 0, 0));
        }
        assert_eq!(history.len(), HISTORY_LIMIT);
        assert_eq!(history.entries()[0], "#180000");
        assert_eq!(history.entries()[19], "#050000");
        assert!(!history.entries().iter().any(|entry| entry == "#040000"));
    }

    #[test]
    fn clear_removes_every_entry_and_sample_falls_back() {
        let mut history = History::default();
        history.record(Rgb::new(10, 20, 30));
        history.clear();
        assert!(history.is_empty());
        assert_eq!(history.len(), 0);
        assert_eq!(history.latest_color(), None);
    }

    #[test]
    fn parse_and_serialize_roundtrip() {
        let mut history = History::default();
        history.record(Rgb::new(1, 2, 3));
        history.record(Rgb::new(170, 187, 204));
        let text = serialize(&history);
        assert!(text.contains("\"history\""));
        assert_eq!(parse(&text), history);
        assert_eq!(parse(&serialize(&History::default())), History::default());
    }

    #[test]
    fn parse_skips_invalid_entries_normalizes_dedupes_and_caps() {
        let parsed = parse(
            r##"{"history":["#AABBCC","bogus","#123456","#aabbcc", 42, null]}"##,
        );
        assert_eq!(hex_entries(&parsed), vec!["#aabbcc", "#123456"]);

        let mut items = Vec::new();
        for value in 0..25u8 {
            items.push(format!("\"#{value:02x}0000\""));
        }
        let text = format!("{{\"history\":[{}]}}", items.join(","));
        let parsed = parse(&text);
        assert_eq!(parsed.len(), HISTORY_LIMIT);
        assert_eq!(parsed.entries()[0], "#000000");
        assert_eq!(parsed.entries()[19], "#130000");
    }

    #[test]
    fn parse_corrupt_or_unexpected_json_reads_as_empty() {
        for input in [
            "",
            "not json",
            "{}",
            r##"{"history":"#ffffff"}"##,
            r#"{"history":[1,2,3]}"#,
            r##"["#ffffff"]"##,
            "null",
        ] {
            assert_eq!(parse(input), History::default(), "input={input:?}");
        }
    }

    #[test]
    fn load_missing_and_corrupt_files_return_empty_without_rewriting() {
        let dir = TempDir::new();
        let missing = dir.path.join("missing.json");
        assert_eq!(load_from_path(&missing), History::default());
        assert!(!missing.exists());

        let corrupt = dir.path.join("mrpicker-state.json");
        let body = "{not valid";
        std::fs::write(&corrupt, body).expect("write corrupt file");
        assert_eq!(load_from_path(&corrupt), History::default());
        assert_eq!(
            std::fs::read_to_string(&corrupt).expect("read corrupt file"),
            body,
            "reading must not rewrite a corrupt file"
        );

        let binary = dir.path.join("binary.json");
        let raw = [0xffu8, 0xfe, 0x00];
        std::fs::write(&binary, raw).expect("write binary file");
        assert_eq!(load_from_path(&binary), History::default());
        assert_eq!(std::fs::read(&binary).expect("read binary file"), raw);
    }

    #[test]
    fn save_and_load_roundtrip_atomically_in_temp_dir() {
        let dir = TempDir::new();
        let path = dir.path.join("nested").join(crate::paths::STATE_FILE_NAME);
        let mut history = History::default();
        history.record(Rgb::new(10, 20, 30));
        history.record(Rgb::new(40, 50, 60));

        save_to_path(&path, &history).expect("save");
        assert_eq!(load_from_path(&path), history);
        assert!(
            !path.with_file_name("mrpicker-state.json.tmp").exists(),
            "temp file must be renamed away"
        );
        let text = std::fs::read_to_string(&path).expect("read saved file");
        assert!(text.contains("#28323c"));
        assert!(text.contains("#0a141e"));

        history.clear();
        save_to_path(&path, &history).expect("overwrite with empty");
        assert_eq!(load_from_path(&path), History::default());
    }

    #[test]
    fn save_failure_is_returned_instead_of_panicking() {
        let dir = TempDir::new();
        let blocker = dir.path.join("not-a-directory");
        std::fs::write(&blocker, b"x").expect("write blocker file");
        let path = blocker.join(crate::paths::STATE_FILE_NAME);
        let history = History::default();
        assert!(save_to_path(&path, &history).is_err());
    }
}

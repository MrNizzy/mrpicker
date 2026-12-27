//! Named colour palettes model and JSON persistence.
//!
//! Palette state lives in `mrpicker-palettes.json` next to the history state
//! file (see `crate::paths`). Colours are stored normalized as lowercase
//! `#rrggbb`; palettes are always addressed by their stable `id` (names are
//! trimmed to 1..=32 chars and may repeat). Missing or corrupt files read as
//! the seeded default palettes without rewriting the file.
//!
//! A store always has at least one palette: zero-palette files are repaired to
//! a fresh empty `Default` palette. The JSON carries a schema `version` (2);
//! older files without it are treated as version 1 and migrate by adding an
//! empty `Default` palette before the existing ones when none is named
//! `Default`.

use crate::color::parse_hex;
use serde::Serialize;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

pub const MAX_PALETTES: usize = 20;
pub const MAX_COLORS: usize = 64;
pub const MAX_NAME_LEN: usize = 32;
pub const STORE_VERSION: u32 = 2;
pub const DEFAULT_PALETTE_NAME: &str = "Default";

/// Seeded example palettes for a fresh store (editable and deletable).
const DEFAULT_PALETTES: [(&str, &[&str]); 3] = [
    (
        "Material",
        &[
            "#f44336", "#e91e63", "#9c27b0", "#673ab7", "#3f51b5", "#2196f3", "#00bcd4",
            "#009688", "#4caf50", "#ffc107", "#ff9800", "#ff5722",
        ],
    ),
    (
        "Tailwind",
        &[
            "#ef4444", "#f97316", "#f59e0b", "#84cc16", "#22c55e", "#10b981", "#14b8a6",
            "#06b6d4", "#0ea5e9", "#3b82f6", "#6366f1", "#8b5cf6",
        ],
    ),
    (
        "Web",
        &[
            "#000000", "#ffffff", "#ff0000", "#008000", "#0000ff", "#ffff00", "#00ffff",
            "#ff00ff", "#ffa500", "#800080", "#808080", "#000080",
        ],
    ),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Palette {
    pub id: String,
    pub name: String,
    pub colors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteStore {
    pub palettes: Vec<Palette>,
    pub active: Option<String>,
}

#[derive(Serialize)]
struct PaletteFile<'a> {
    version: u32,
    palettes: &'a [Palette],
    active: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteError {
    NotFound,
    NameEmpty,
    NameTooLong,
    TooManyPalettes,
    TooManyColors,
    InvalidColor,
    DuplicateColor,
    OutOfRange,
    LastPalette,
}

impl fmt::Display for PaletteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::NotFound => "palette not found",
            Self::NameEmpty => "palette name cannot be empty",
            Self::NameTooLong => "palette name is too long",
            Self::TooManyPalettes => "too many palettes",
            Self::TooManyColors => "too many colors in palette",
            Self::InvalidColor => "invalid color (expected #rrggbb)",
            Self::DuplicateColor => "color already exists in palette",
            Self::OutOfRange => "index out of range",
            Self::LastPalette => "cannot delete the last palette",
        };
        f.write_str(message)
    }
}

impl std::error::Error for PaletteError {}

impl Default for PaletteStore {
    fn default() -> Self {
        Self::defaults()
    }
}

fn normalize_name(name: &str) -> Result<String, PaletteError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(PaletteError::NameEmpty);
    }
    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(PaletteError::NameTooLong);
    }
    Ok(trimmed.to_string())
}

fn normalize_color(hex: &str) -> Result<String, PaletteError> {
    parse_hex(hex)
        .map(|rgb| rgb.to_hex())
        .ok_or(PaletteError::InvalidColor)
}

/// Next monotonic free id (`p1`, `p2`, ...) derived from the highest numeric
/// `pN` id currently present.
fn next_id_for(store: &PaletteStore) -> String {
    let max = store
        .palettes
        .iter()
        .filter_map(|palette| palette.id.strip_prefix('p'))
        .filter_map(|rest| rest.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("p{}", max.saturating_add(1))
}

impl PaletteStore {
    /// Fresh seeded state: empty `Default` first and active, then the editable
    /// examples `Material`, `Tailwind` and `Web`.
    pub fn defaults() -> Self {
        let mut palettes = Vec::with_capacity(DEFAULT_PALETTES.len() + 1);
        palettes.push(Palette {
            id: "p1".to_string(),
            name: DEFAULT_PALETTE_NAME.to_string(),
            colors: Vec::new(),
        });
        for (index, (name, colors)) in DEFAULT_PALETTES.iter().enumerate() {
            palettes.push(Palette {
                id: format!("p{}", index + 2),
                name: (*name).to_string(),
                colors: colors.iter().map(|color| (*color).to_string()).collect(),
            });
        }
        let active = palettes.first().map(|palette| palette.id.clone());
        Self { palettes, active }
    }

    pub fn active_palette(&self) -> Option<&Palette> {
        self.active
            .as_deref()
            .and_then(|id| self.palette_by_id(id))
    }

    pub fn palette_by_id(&self, id: &str) -> Option<&Palette> {
        self.palettes.iter().find(|palette| palette.id == id)
    }

    pub fn palette_by_id_mut(&mut self, id: &str) -> Option<&mut Palette> {
        self.palettes.iter_mut().find(|palette| palette.id == id)
    }

    pub fn palette_index(&self, id: &str) -> Option<usize> {
        self.palettes.iter().position(|palette| palette.id == id)
    }

    /// Appends a new empty palette and returns its id. If the store has no
    /// active palette, the new one becomes active; otherwise active is kept.
    pub fn create(&mut self, name: &str) -> Result<String, PaletteError> {
        let name = normalize_name(name)?;
        if self.palettes.len() >= MAX_PALETTES {
            return Err(PaletteError::TooManyPalettes);
        }
        let id = next_id_for(self);
        let has_active = self.active_palette().is_some();
        self.palettes.push(Palette {
            id: id.clone(),
            name,
            colors: Vec::new(),
        });
        if !has_active {
            self.active = Some(id.clone());
        }
        Ok(id)
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), PaletteError> {
        let name = normalize_name(name)?;
        let palette = self
            .palette_by_id_mut(id)
            .ok_or(PaletteError::NotFound)?;
        palette.name = name;
        Ok(())
    }

    /// Removes a palette. Deleting the last remaining palette is refused with
    /// `LastPalette` (a store always keeps at least one palette). Deleting the
    /// active palette selects the next remaining palette.
    pub fn delete(&mut self, id: &str) -> Result<(), PaletteError> {
        let index = self.palette_index(id).ok_or(PaletteError::NotFound)?;
        if self.palettes.len() <= 1 {
            return Err(PaletteError::LastPalette);
        }
        let was_active = self.active.as_deref() == Some(id);
        self.palettes.remove(index);
        if was_active {
            let next = index.min(self.palettes.len() - 1);
            self.active = Some(self.palettes[next].id.clone());
        }
        Ok(())
    }

    pub fn set_active(&mut self, id: &str) -> Result<(), PaletteError> {
        if self.palette_index(id).is_some() {
            self.active = Some(id.to_string());
            Ok(())
        } else {
            Err(PaletteError::NotFound)
        }
    }

    /// Moves the active palette by `direction` steps with wrap-around and
    /// returns the new active id. With no valid active palette it selects the
    /// first palette (positive direction) or last (negative) and repairs the
    /// invalid active. An empty store stays `None`.
    pub fn cycle_active(&mut self, direction: i8) -> Option<String> {
        let len = self.palettes.len();
        if len == 0 {
            self.active = None;
            return None;
        }
        let current = self
            .active
            .as_deref()
            .and_then(|id| self.palette_index(id));
        let next = match current {
            Some(index) => {
                (index as isize + isize::from(direction)).rem_euclid(len as isize) as usize
            }
            None if direction < 0 => len - 1,
            None => 0,
        };
        let id = self.palettes[next].id.clone();
        self.active = Some(id.clone());
        Some(id)
    }

    /// Adds a normalized colour. An existing colour (case-insensitive after
    /// normalization) is ignored and returns `Ok(false)`; full palettes reject
    /// new colours with `TooManyColors`.
    pub fn add_color(&mut self, palette_id: &str, hex: &str) -> Result<bool, PaletteError> {
        let palette = self
            .palette_by_id_mut(palette_id)
            .ok_or(PaletteError::NotFound)?;
        let normalized = normalize_color(hex)?;
        if palette.colors.contains(&normalized) {
            return Ok(false);
        }
        if palette.colors.len() >= MAX_COLORS {
            return Err(PaletteError::TooManyColors);
        }
        palette.colors.push(normalized);
        Ok(true)
    }

    /// Replaces the colour at `index` keeping its position. Replacing a colour
    /// with another colour already present in the palette is rejected with
    /// `DuplicateColor`; the same normalized value is a no-op.
    pub fn update_color(
        &mut self,
        palette_id: &str,
        index: usize,
        hex: &str,
    ) -> Result<(), PaletteError> {
        let palette = self
            .palette_by_id_mut(palette_id)
            .ok_or(PaletteError::NotFound)?;
        let normalized = normalize_color(hex)?;
        if index >= palette.colors.len() {
            return Err(PaletteError::OutOfRange);
        }
        if palette.colors[index] == normalized {
            return Ok(());
        }
        if palette.colors.contains(&normalized) {
            return Err(PaletteError::DuplicateColor);
        }
        palette.colors[index] = normalized;
        Ok(())
    }

    pub fn remove_color(&mut self, palette_id: &str, index: usize) -> Result<(), PaletteError> {
        let palette = self
            .palette_by_id_mut(palette_id)
            .ok_or(PaletteError::NotFound)?;
        if index >= palette.colors.len() {
            return Err(PaletteError::OutOfRange);
        }
        palette.colors.remove(index);
        Ok(())
    }

    /// Moves the colour at `from` so it ends up at index `to`.
    pub fn move_color(
        &mut self,
        palette_id: &str,
        from: usize,
        to: usize,
    ) -> Result<(), PaletteError> {
        let palette = self
            .palette_by_id_mut(palette_id)
            .ok_or(PaletteError::NotFound)?;
        if from >= palette.colors.len() || to >= palette.colors.len() {
            return Err(PaletteError::OutOfRange);
        }
        if from != to {
            let color = palette.colors.remove(from);
            palette.colors.insert(to, color);
        }
        Ok(())
    }

    /// Atomic write via a temp file in the same directory followed by rename.
    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let mut temp_os = path.as_os_str().to_os_string();
        temp_os.push(".tmp");
        let temp_path = PathBuf::from(temp_os);
        let text = serialize(self);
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

    pub fn save_to_env(&self) -> io::Result<()> {
        let path = crate::paths::palettes_file_from_env().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "state directory is unavailable")
        })?;
        self.save_to(&path)
    }
}

fn has_default_palette(store: &PaletteStore) -> bool {
    store
        .palettes
        .iter()
        .any(|palette| palette.name.eq_ignore_ascii_case(DEFAULT_PALETTE_NAME))
}

/// Tolerant JSON reader. Corrupt or malformed JSON (including a missing
/// `palettes` array) reads as the seeded defaults; invalid palette entries are
/// skipped, invalid colours skipped, colours normalized/deduped/capped, limits
/// clamped, ids repaired to fresh unique ones. Zero-palette stores are repaired
/// to a fresh empty `Default`; version 1 files gain an empty `Default` before
/// the existing palettes when none is named `Default` (unless the palette limit
/// is already reached); an invalid active id is repaired to `Default` or the
/// first remaining palette.
pub fn parse(input: &str) -> PaletteStore {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(input) else {
        return PaletteStore::defaults();
    };
    let Some(object) = value.as_object() else {
        return PaletteStore::defaults();
    };
    let Some(items) = object
        .get("palettes")
        .and_then(serde_json::Value::as_array)
    else {
        return PaletteStore::defaults();
    };
    let version = object
        .get("version")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(1);
    let mut store = PaletteStore {
        palettes: Vec::new(),
        active: None,
    };
    for item in items {
        if store.palettes.len() >= MAX_PALETTES {
            break;
        }
        let Some(entry) = item.as_object() else {
            continue;
        };
        let Some(raw_name) = entry.get("name").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let trimmed = raw_name.trim();
        if trimmed.is_empty() {
            continue;
        }
        let name: String = trimmed.chars().take(MAX_NAME_LEN).collect();
        let id = match entry
            .get("id")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
        {
            Some(candidate)
                if !candidate.is_empty()
                    && !store.palettes.iter().any(|palette| palette.id == candidate) =>
            {
                candidate.to_string()
            }
            _ => next_id_for(&store),
        };
        let mut colors: Vec<String> = Vec::new();
        if let Some(color_items) = entry
            .get("colors")
            .and_then(serde_json::Value::as_array)
        {
            for color_item in color_items {
                if colors.len() >= MAX_COLORS {
                    break;
                }
                let Some(raw) = color_item.as_str() else {
                    continue;
                };
                let Some(rgb) = parse_hex(raw) else {
                    continue;
                };
                let hex = rgb.to_hex();
                if !colors.contains(&hex) {
                    colors.push(hex);
                }
            }
        }
        store.palettes.push(Palette { id, name, colors });
    }
    let valid_active = object
        .get("active")
        .and_then(serde_json::Value::as_str)
        .filter(|id| store.palettes.iter().any(|palette| palette.id == *id))
        .map(str::to_string);

    if store.palettes.is_empty() {
        store.palettes.push(Palette {
            id: "p1".to_string(),
            name: DEFAULT_PALETTE_NAME.to_string(),
            colors: Vec::new(),
        });
        store.active = Some("p1".to_string());
        return store;
    }

    if version < u64::from(STORE_VERSION)
        && !has_default_palette(&store)
        && store.palettes.len() < MAX_PALETTES
    {
        let id = next_id_for(&store);
        store.palettes.insert(
            0,
            Palette {
                id,
                name: DEFAULT_PALETTE_NAME.to_string(),
                colors: Vec::new(),
            },
        );
    }

    let fallback = store
        .palettes
        .iter()
        .find(|palette| palette.name.eq_ignore_ascii_case(DEFAULT_PALETTE_NAME))
        .or_else(|| store.palettes.first())
        .map(|palette| palette.id.clone());
    store.active = valid_active.or(fallback);
    store
}

pub fn serialize(store: &PaletteStore) -> String {
    serde_json::to_string(&PaletteFile {
        version: STORE_VERSION,
        palettes: &store.palettes,
        active: store.active.as_deref(),
    })
    .unwrap_or_else(|_| format!("{{\"version\":{STORE_VERSION},\"palettes\":[],\"active\":null}}"))
}

/// Missing/unreadable files read as the seeded defaults without touching disk.
pub fn load_from(path: &Path) -> PaletteStore {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(_) => PaletteStore::defaults(),
    }
}

pub fn load_from_env() -> PaletteStore {
    match crate::paths::palettes_file_from_env() {
        Some(path) => load_from(&path),
        None => PaletteStore::defaults(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let unique = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "mrpicker-palettes-test-{}-{nanos}-{unique}",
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

    fn palette(id: &str, name: &str, colors: &[&str]) -> Palette {
        Palette {
            id: id.to_string(),
            name: name.to_string(),
            colors: colors.iter().map(|c| c.to_string()).collect(),
        }
    }

    fn store_with(palettes: Vec<Palette>, active: Option<&str>) -> PaletteStore {
        PaletteStore {
            palettes,
            active: active.map(str::to_string),
        }
    }

    fn ids(store: &PaletteStore) -> Vec<&str> {
        store.palettes.iter().map(|p| p.id.as_str()).collect()
    }

    fn colors<'a>(store: &'a PaletteStore, id: &str) -> Vec<&'a str> {
        store
            .palette_by_id(id)
            .expect("palette exists")
            .colors
            .iter()
            .map(String::as_str)
            .collect()
    }

    fn color_store() -> PaletteStore {
        store_with(
            vec![palette(
                "p1",
                "Test",
                &["#000000", "#111111", "#222222", "#333333"],
            )],
            Some("p1"),
        )
    }

    #[test]
    fn defaults_seed_default_and_three_named_palettes_with_valid_unique_colors() {
        let store = PaletteStore::defaults();
        assert_eq!(store, PaletteStore::default());
        assert!(store.palettes[0].colors.is_empty());
        for palette in store.palettes.iter().skip(1) {
            assert_eq!(
                palette.colors.len(),
                12,
                "{} has {} colors",
                palette.name,
                palette.colors.len()
            );
            let mut seen = HashSet::new();
            for color in &palette.colors {
                let rgb = crate::color::parse_hex(color).expect("valid seed color");
                assert_eq!(&rgb.to_hex(), color, "seed colors normalized lowercase");
                assert!(
                    seen.insert(color.clone()),
                    "duplicate seed color {color} in {}",
                    palette.name
                );
            }
        }
    }

    #[test]
    fn create_appends_palette_with_monotonic_id_and_activates_only_when_none() {
        let mut store = store_with(Vec::new(), None);
        assert_eq!(store.create("  Work  "), Ok("p1".to_string()));
        assert_eq!(ids(&store), vec!["p1"]);
        assert_eq!(
            store.palette_by_id("p1").map(|p| p.name.as_str()),
            Some("Work")
        );
        assert_eq!(store.active.as_deref(), Some("p1"));
        assert!(store.palette_by_id("p1").unwrap().colors.is_empty());

        assert_eq!(store.create("Hobby"), Ok("p2".to_string()));
        assert_eq!(ids(&store), vec!["p1", "p2"]);
        assert_eq!(store.active.as_deref(), Some("p1"));

        let mut defaults = PaletteStore::defaults();
        assert_eq!(defaults.create("Extra"), Ok("p5".to_string()));
        assert_eq!(ids(&defaults), vec!["p1", "p2", "p3", "p4", "p5"]);
        assert_eq!(defaults.active.as_deref(), Some("p1"));

        let mut active_other = PaletteStore::defaults();
        active_other.set_active("p2").unwrap();
        assert_eq!(active_other.create("Another"), Ok("p5".to_string()));
        assert_eq!(active_other.active.as_deref(), Some("p2"));

        let mut deleted = PaletteStore::defaults();
        deleted.delete("p1").unwrap();
        assert_eq!(deleted.create("Recreated"), Ok("p5".to_string()));
    }

    #[test]
    fn create_enforces_palette_limit_and_duplicate_names() {
        let mut store = store_with(Vec::new(), None);
        for index in 0..MAX_PALETTES {
            assert_eq!(
                store.create(&format!("Palette {index}")),
                Ok(format!("p{}", index + 1))
            );
        }
        let snapshot = store.clone();
        assert_eq!(
            store.create("Overflow"),
            Err(PaletteError::TooManyPalettes)
        );
        assert_eq!(store, snapshot);

        let mut dup = store_with(Vec::new(), None);
        let first = dup.create("Same").unwrap();
        let second = dup.create("Same").unwrap();
        assert_ne!(first, second);
        assert_eq!(dup.palettes.iter().filter(|p| p.name == "Same").count(), 2);
    }

    #[test]
    fn names_are_trimmed_and_validated_by_char_count() {
        let mut store = store_with(Vec::new(), None);
        assert_eq!(store.create(""), Err(PaletteError::NameEmpty));
        assert_eq!(store.create("   \t"), Err(PaletteError::NameEmpty));
        assert_eq!(
            store.create(&"a".repeat(MAX_NAME_LEN + 1)),
            Err(PaletteError::NameTooLong)
        );
        assert_eq!(
            store.create(&"é".repeat(MAX_NAME_LEN + 1)),
            Err(PaletteError::NameTooLong)
        );
        assert!(store.palettes.is_empty());
        assert_eq!(store.active, None);

        let id = store.create("  Unicode é  ").unwrap();
        assert_eq!(store.palette_by_id(&id).unwrap().name, "Unicode é");
        let max_len_id = store.create(&"é".repeat(MAX_NAME_LEN)).unwrap();
        assert_eq!(
            store
                .palette_by_id(&max_len_id)
                .unwrap()
                .name
                .chars()
                .count(),
            MAX_NAME_LEN
        );
        store.create(&"b".repeat(MAX_NAME_LEN)).unwrap();
    }

    #[test]
    fn rename_trims_updates_and_validates_name_without_losing_colors() {
        let mut store = store_with(vec![palette("p1", "Old", &["#aabbcc"])], Some("p1"));
        assert_eq!(store.rename("p1", "  New Name  "), Ok(()));
        assert_eq!(store.palette_by_id("p1").unwrap().name, "New Name");
        assert_eq!(colors(&store, "p1"), vec!["#aabbcc"]);

        let snapshot = store.clone();
        assert_eq!(store.rename("p1", "   "), Err(PaletteError::NameEmpty));
        assert_eq!(
            store.rename("p1", &"x".repeat(MAX_NAME_LEN + 1)),
            Err(PaletteError::NameTooLong)
        );
        assert_eq!(store.rename("ghost", "Other"), Err(PaletteError::NotFound));
        assert_eq!(store, snapshot);

        let mut dup = store_with(
            vec![palette("p1", "A", &[]), palette("p2", "B", &[])],
            Some("p1"),
        );
        assert_eq!(dup.rename("p2", "A"), Ok(()));
        assert_eq!(dup.palette_by_id("p1").unwrap().name, "A");
        assert_eq!(dup.palette_by_id("p2").unwrap().name, "A");
    }

    #[test]
    fn delete_selects_next_active_or_none_and_reports_unknown() {
        let mut store = PaletteStore::defaults();
        assert_eq!(store.delete("p2"), Ok(()));
        assert_eq!(ids(&store), vec!["p1", "p3", "p4"]);
        assert_eq!(store.active.as_deref(), Some("p1"));

        assert_eq!(store.delete("p1"), Ok(()));
        assert_eq!(ids(&store), vec!["p3", "p4"]);
        assert_eq!(store.active.as_deref(), Some("p3"));

        let before = store.clone();
        assert_eq!(store.delete("ghost"), Err(PaletteError::NotFound));
        assert_eq!(store, before);

        let mut middle = store_with(
            vec![
                palette("p1", "A", &[]),
                palette("p2", "B", &[]),
                palette("p3", "C", &[]),
                palette("p4", "D", &[]),
            ],
            Some("p2"),
        );
        assert_eq!(middle.delete("p2"), Ok(()));
        assert_eq!(ids(&middle), vec!["p1", "p3", "p4"]);
        assert_eq!(middle.active.as_deref(), Some("p3"));

        assert_eq!(middle.set_active("p4"), Ok(()));
        assert_eq!(middle.delete("p4"), Ok(()));
        assert_eq!(ids(&middle), vec!["p1", "p3"]);
        assert_eq!(middle.active.as_deref(), Some("p3"));

        assert_eq!(middle.delete("p1"), Ok(()));
        assert_eq!(ids(&middle), vec!["p3"]);
        assert_eq!(middle.active.as_deref(), Some("p3"));
        let snapshot = middle.clone();
        assert_eq!(middle.delete("p3"), Err(PaletteError::LastPalette));
        assert_eq!(middle, snapshot);
        assert_eq!(middle.delete("ghost"), Err(PaletteError::NotFound));
    }

    #[test]
    fn set_active_switches_or_reports_not_found() {
        let mut store = PaletteStore::defaults();
        assert_eq!(store.set_active("p4"), Ok(()));
        assert_eq!(store.active.as_deref(), Some("p4"));
        assert_eq!(store.active_palette().map(|p| p.name.as_str()), Some("Web"));
        assert_eq!(store.set_active("nope"), Err(PaletteError::NotFound));
        assert_eq!(store.active.as_deref(), Some("p4"));
        assert_eq!(store.set_active(""), Err(PaletteError::NotFound));
    }

    #[test]
    fn cycle_active_wraps_in_both_directions_and_noops_when_empty() {
        let mut store = PaletteStore::defaults();
        assert_eq!(store.cycle_active(1), Some("p2".to_string()));
        assert_eq!(store.active.as_deref(), Some("p2"));
        assert_eq!(store.cycle_active(1), Some("p3".to_string()));
        assert_eq!(store.cycle_active(1), Some("p4".to_string()));
        assert_eq!(store.cycle_active(1), Some("p1".to_string()));
        assert_eq!(store.cycle_active(-1), Some("p4".to_string()));
        assert_eq!(store.cycle_active(-1), Some("p3".to_string()));
        assert_eq!(store.cycle_active(2), Some("p1".to_string()));
        assert_eq!(store.cycle_active(5), Some("p2".to_string()));
        assert_eq!(store.cycle_active(-4), Some("p2".to_string()));

        let mut no_active = store_with(
            vec![palette("p1", "A", &[]), palette("p2", "B", &[])],
            None,
        );
        assert_eq!(no_active.cycle_active(1), Some("p1".to_string()));
        no_active.active = None;
        assert_eq!(no_active.cycle_active(-1), Some("p2".to_string()));
        no_active.active = Some("ghost".to_string());
        assert_eq!(no_active.cycle_active(1), Some("p1".to_string()));

        let mut empty = store_with(Vec::new(), None);
        assert_eq!(empty.cycle_active(1), None);
        assert_eq!(empty.active, None);
        assert_eq!(empty.cycle_active(-1), None);
    }

    #[test]
    fn add_color_normalizes_dedupes_and_reports_errors_without_changes() {
        let mut store = store_with(vec![palette("p1", "Test", &[])], Some("p1"));
        assert_eq!(store.add_color("p1", "#AABBCC"), Ok(true));
        assert_eq!(store.add_color("p1", "00ff00"), Ok(true));
        assert_eq!(store.add_color("p1", "  #FF0000  "), Ok(true));
        assert_eq!(
            colors(&store, "p1"),
            vec!["#aabbcc", "#00ff00", "#ff0000"]
        );

        assert_eq!(store.add_color("p1", "#AABBCC"), Ok(false));
        assert_eq!(store.add_color("p1", "aabbcc"), Ok(false));
        assert_eq!(
            colors(&store, "p1"),
            vec!["#aabbcc", "#00ff00", "#ff0000"]
        );

        for bad in ["", "bogus", "#12345", "#gggggg", "#1234567", "rgb(1, 2, 3)"] {
            assert_eq!(
                store.add_color("p1", bad),
                Err(PaletteError::InvalidColor),
                "input={bad:?}"
            );
        }
        assert_eq!(colors(&store, "p1").len(), 3);

        assert_eq!(
            store.add_color("ghost", "#ffffff"),
            Err(PaletteError::NotFound)
        );

        for index in 3..MAX_COLORS {
            let hex = format!("#{index:02x}{index:02x}{index:02x}");
            assert_eq!(store.add_color("p1", &hex), Ok(true));
        }
        assert_eq!(colors(&store, "p1").len(), MAX_COLORS);
        assert_eq!(colors(&store, "p1")[MAX_COLORS - 1], "#3f3f3f");

        assert_eq!(store.add_color("p1", "#aabbcc"), Ok(false));
        let snapshot = store.clone();
        assert_eq!(
            store.add_color("p1", "#ffffff"),
            Err(PaletteError::TooManyColors)
        );
        assert_eq!(store, snapshot);
    }

    #[test]
    fn update_color_replaces_in_place_and_rejects_duplicates_and_bounds() {
        let mut store = color_store();
        assert_eq!(store.update_color("p1", 1, "#ABCDEF"), Ok(()));
        assert_eq!(
            colors(&store, "p1"),
            vec!["#000000", "#abcdef", "#222222", "#333333"]
        );

        assert_eq!(store.update_color("p1", 1, "ABCDEF"), Ok(()));
        assert_eq!(store.update_color("p1", 0, "#000000"), Ok(()));

        let snapshot = store.clone();
        assert_eq!(
            store.update_color("p1", 0, "#222222"),
            Err(PaletteError::DuplicateColor)
        );
        assert_eq!(
            store.update_color("p1", 0, "bad"),
            Err(PaletteError::InvalidColor)
        );
        assert_eq!(
            store.update_color("p1", 9, "#ffffff"),
            Err(PaletteError::OutOfRange)
        );
        assert_eq!(
            store.update_color("ghost", 0, "#ffffff"),
            Err(PaletteError::NotFound)
        );
        assert_eq!(store, snapshot);
    }

    #[test]
    fn remove_color_removes_at_index_and_checks_bounds() {
        let mut store = color_store();
        assert_eq!(store.remove_color("p1", 1), Ok(()));
        assert_eq!(
            colors(&store, "p1"),
            vec!["#000000", "#222222", "#333333"]
        );
        let snapshot = store.clone();
        assert_eq!(store.remove_color("p1", 3), Err(PaletteError::OutOfRange));
        assert_eq!(store.remove_color("ghost", 0), Err(PaletteError::NotFound));
        assert_eq!(store, snapshot);

        assert_eq!(store.remove_color("p1", 2), Ok(()));
        assert_eq!(store.remove_color("p1", 1), Ok(()));
        assert_eq!(store.remove_color("p1", 0), Ok(()));
        assert!(store.palette_by_id("p1").unwrap().colors.is_empty());
        assert_eq!(store.remove_color("p1", 0), Err(PaletteError::OutOfRange));
    }

    #[test]
    fn move_color_reorders_with_bounds_checks() {
        let mut store = color_store();
        assert_eq!(store.move_color("p1", 0, 2), Ok(()));
        assert_eq!(
            colors(&store, "p1"),
            vec!["#111111", "#222222", "#000000", "#333333"]
        );
        assert_eq!(store.move_color("p1", 3, 0), Ok(()));
        assert_eq!(
            colors(&store, "p1"),
            vec!["#333333", "#111111", "#222222", "#000000"]
        );
        assert_eq!(store.move_color("p1", 1, 1), Ok(()));
        assert_eq!(
            colors(&store, "p1"),
            vec!["#333333", "#111111", "#222222", "#000000"]
        );

        let snapshot = store.clone();
        assert_eq!(store.move_color("p1", 4, 0), Err(PaletteError::OutOfRange));
        assert_eq!(store.move_color("p1", 0, 4), Err(PaletteError::OutOfRange));
        assert_eq!(
            store.move_color("ghost", 0, 1),
            Err(PaletteError::NotFound)
        );
        assert_eq!(store, snapshot);
    }

    #[test]
    fn lookup_helpers_find_palettes_by_id_and_active() {
        let mut store = PaletteStore::defaults();
        assert_eq!(store.palette_index("p2"), Some(1));
        assert_eq!(store.palette_index("nope"), None);
        assert_eq!(
            store.palette_by_id("p2").map(|p| p.name.as_str()),
            Some("Material")
        );
        assert!(store.palette_by_id("nope").is_none());
        assert!(store.palette_by_id_mut("nope").is_none());
        store.palette_by_id_mut("p2").unwrap().name = "Renamed".to_string();
        assert_eq!(store.palette_by_id("p2").unwrap().name, "Renamed");
        assert_eq!(
            store.active_palette().map(|p| p.id.as_str()),
            Some("p1")
        );

        let mut empty = store_with(Vec::new(), None);
        assert_eq!(empty.active_palette(), None);
        assert_eq!(empty.palette_index("p1"), None);
        empty.active = Some("ghost".to_string());
        assert_eq!(empty.active_palette(), None);
    }

    #[test]
    fn serialize_and_parse_roundtrip_with_expected_json_shape() {
        let mut store = PaletteStore::defaults();
        let id = store.create("Custom").unwrap();
        assert_eq!(id, "p5");
        assert_eq!(store.add_color(&id, "#ABCDEF"), Ok(true));
        let text = serialize(&store);
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["version"], serde_json::json!(2));
        assert_eq!(value["active"], serde_json::json!("p1"));
        assert_eq!(value["palettes"].as_array().unwrap().len(), 5);
        let first = &value["palettes"][0];
        assert_eq!(first["id"], serde_json::json!("p1"));
        assert_eq!(first["name"], serde_json::json!("Default"));
        assert_eq!(first["colors"], serde_json::json!([]));
        let last = &value["palettes"][4];
        assert_eq!(last["id"], serde_json::json!(id.clone()));
        assert_eq!(last["colors"], serde_json::json!(["#abcdef"]));
        assert_eq!(parse(&text), store);

        let empty = store_with(Vec::new(), None);
        let empty_value: serde_json::Value = serde_json::from_str(&serialize(&empty)).unwrap();
        assert_eq!(
            empty_value,
            serde_json::json!({"version": 2, "palettes": [], "active": null})
        );
        let repaired = parse(&serialize(&empty));
        assert_eq!(ids(&repaired), vec!["p1"]);
        assert_eq!(repaired.palette_by_id("p1").unwrap().name, "Default");
        assert_eq!(repaired.active.as_deref(), Some("p1"));
    }

    #[test]
    fn parse_tolerates_partial_damage_and_repairs_ids_colors_and_active() {
        let long_name = "Very Long Name 012345678901234567890123456789";
        let expected_long: String = long_name.trim().chars().take(MAX_NAME_LEN).collect();
        let input = format!(
            r##"{{
                "palettes": [
                    {{"id":"p1","name":"  One  ","colors":["#AABBCC","bogus","#aabbcc","#123456",42,null]}},
                    {{"id":"p2","name":"Two"}},
                    {{"id":"","name":"NoId"}},
                    "not-an-object",
                    {{"name":"MissingId"}},
                    {{"id":"p1","name":"DuplicateId"}},
                    {{"id":"p7","name":"{long_name}"}},
                    {{"id":"p8","name":"   "}},
                    {{"id":"p9","name":"BadColors","colors":"#ffffff"}}
                ],
                "active": "ghost"
            }}"##
        );
        let store = parse(&input);
        assert_eq!(
            ids(&store),
            vec!["p10", "p1", "p2", "p3", "p4", "p5", "p7", "p9"],
            "v1 migration inserts Default before the existing palettes"
        );
        assert_eq!(store.palette_by_id("p10").unwrap().name, "Default");
        assert!(colors(&store, "p10").is_empty());
        assert_eq!(store.palette_by_id("p1").unwrap().name, "One");
        assert_eq!(
            colors(&store, "p1"),
            vec!["#aabbcc", "#123456"]
        );
        assert_eq!(colors(&store, "p2"), Vec::<&str>::new());
        assert_eq!(store.palette_by_id("p3").unwrap().name, "NoId");
        assert_eq!(store.palette_by_id("p4").unwrap().name, "MissingId");
        assert_eq!(store.palette_by_id("p5").unwrap().name, "DuplicateId");
        assert_eq!(store.palette_by_id("p7").unwrap().name, expected_long);
        assert_eq!(colors(&store, "p9"), Vec::<&str>::new());
        assert_eq!(
            store.active.as_deref(),
            Some("p10"),
            "invalid active repaired to the migrated Default"
        );
    }

    #[test]
    fn parse_clamps_limits_for_palettes_and_colors() {
        let palette_items: Vec<String> = (1..=25)
            .map(|index| format!(r#"{{"id":"p{index}","name":"N{index}"}}"#))
            .collect();
        let input = format!(
            r#"{{"palettes":[{}],"active":"p12"}}"#,
            palette_items.join(",")
        );
        let store = parse(&input);
        assert_eq!(store.palettes.len(), MAX_PALETTES);
        assert_eq!(store.palettes[MAX_PALETTES - 1].id, "p20");
        assert_eq!(store.active.as_deref(), Some("p12"));

        let color_items: Vec<String> = (0..80)
            .map(|index| format!("\"#{index:02x}0000\""))
            .collect();
        let input = format!(
            r#"{{"version":2,"palettes":[{{"id":"p1","name":"Many","colors":[{}]}}],"active":null}}"#,
            color_items.join(",")
        );
        let store = parse(&input);
        let palette = store.palette_by_id("p1").unwrap();
        assert_eq!(palette.colors.len(), MAX_COLORS);
        assert_eq!(palette.colors[0], "#000000");
        assert_eq!(palette.colors[MAX_COLORS - 1], "#3f0000");
        assert_eq!(store.active.as_deref(), Some("p1"));
    }

    #[test]
    fn corrupt_or_malformed_json_reads_as_seeded_defaults() {
        for input in [
            "",
            "not json",
            "null",
            "[]",
            "{}",
            r#"{"palettes":null}"#,
            r##"{"palettes":"#ffffff"}"##,
            r#"{"palettes":42}"#,
            r##"["#ffffff"]"##,
        ] {
            assert_eq!(
                parse(input),
                PaletteStore::defaults(),
                "input={input:?}"
            );
        }
    }

    #[test]
    fn load_missing_and_corrupt_files_return_seeded_and_never_rewrite() {
        let dir = TempDir::new();
        let missing = dir.path.join("missing.json");
        assert_eq!(load_from(&missing), PaletteStore::defaults());
        assert!(!missing.exists());

        let corrupt = dir.path.join(crate::paths::PALETTES_FILE_NAME);
        let body = "{not valid";
        std::fs::write(&corrupt, body).expect("write corrupt file");
        assert_eq!(load_from(&corrupt), PaletteStore::defaults());
        assert_eq!(
            std::fs::read_to_string(&corrupt).expect("read corrupt file"),
            body,
            "reading must not rewrite a corrupt file"
        );

        let empty_file = dir.path.join("empty.json");
        std::fs::write(&empty_file, b"").expect("write empty file");
        assert_eq!(load_from(&empty_file), PaletteStore::defaults());
        assert_eq!(
            std::fs::read(&empty_file).expect("read empty file"),
            b""
        );

        let binary = dir.path.join("binary.json");
        let raw = [0xffu8, 0xfe, 0x00];
        std::fs::write(&binary, raw).expect("write binary file");
        assert_eq!(load_from(&binary), PaletteStore::defaults());
        assert_eq!(std::fs::read(&binary).expect("read binary file"), raw);

        let emptied = dir.path.join("emptied.json");
        let emptied_body = r#"{"palettes":[],"active":null}"#;
        std::fs::write(&emptied, emptied_body).expect("write emptied file");
        let loaded = load_from(&emptied);
        assert_eq!(ids(&loaded), vec!["p1"]);
        assert_eq!(loaded.palette_by_id("p1").unwrap().name, "Default");
        assert_eq!(loaded.active.as_deref(), Some("p1"));
        assert_ne!(loaded, PaletteStore::defaults());
        assert_eq!(
            std::fs::read_to_string(&emptied).expect("read emptied file"),
            emptied_body
        );
    }

    #[test]
    fn save_and_load_roundtrip_atomically_leaves_no_temp_files() {
        let dir = TempDir::new();
        let path = dir
            .path
            .join("nested")
            .join(crate::paths::PALETTES_FILE_NAME);
        let mut store = PaletteStore::defaults();
        let id = store.create("Custom").unwrap();
        assert_eq!(store.rename(&id, " Renamed "), Ok(()));
        assert_eq!(store.add_color(&id, "#ABCDEF"), Ok(true));
        assert_eq!(store.set_active(&id), Ok(()));

        store.save_to(&path).expect("save");
        assert_eq!(load_from(&path), store);

        let mut temp_os = path.as_os_str().to_os_string();
        temp_os.push(".tmp");
        let temp_path = PathBuf::from(temp_os);
        assert!(!temp_path.exists(), "temp file must be renamed away");
        let entries: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .collect();
        assert_eq!(entries.len(), 1, "only the palette file remains in the directory");

        let text = std::fs::read_to_string(&path).expect("read saved file");
        assert!(text.contains("\"version\":2"));
        assert!(text.contains("\"Renamed\""));
        assert!(text.contains("#abcdef"));

        let empty = store_with(Vec::new(), None);
        empty.save_to(&path).expect("save empty");
        let loaded = load_from(&path);
        assert_eq!(ids(&loaded), vec!["p1"]);
        assert_eq!(loaded.palette_by_id("p1").unwrap().name, "Default");
        assert_eq!(loaded.active.as_deref(), Some("p1"));
        assert_ne!(loaded, empty);
        assert_ne!(loaded, PaletteStore::defaults());
    }

    #[test]
    fn save_failure_is_returned_instead_of_panicking() {
        let dir = TempDir::new();
        let blocker = dir.path.join("not-a-directory");
        std::fs::write(&blocker, b"x").expect("write blocker file");
        let path = blocker.join(crate::paths::PALETTES_FILE_NAME);
        let store = PaletteStore::defaults();
        assert!(store.save_to(&path).is_err());
    }

    #[test]
    fn palette_error_display_messages_are_descriptive() {
        for error in [
            PaletteError::NotFound,
            PaletteError::NameEmpty,
            PaletteError::NameTooLong,
            PaletteError::TooManyPalettes,
            PaletteError::TooManyColors,
            PaletteError::InvalidColor,
            PaletteError::DuplicateColor,
            PaletteError::OutOfRange,
            PaletteError::LastPalette,
        ] {
            assert!(!error.to_string().is_empty());
        }
    }

    #[test]
    fn defaults_seed_default_first_empty_then_examples() {
        let store = PaletteStore::defaults();
        assert_eq!(store, PaletteStore::default());
        assert_eq!(store.palettes.len(), 4);
        assert_eq!(ids(&store), vec!["p1", "p2", "p3", "p4"]);
        let names: Vec<&str> = store.palettes.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Default", "Material", "Tailwind", "Web"]);
        assert_eq!(store.active.as_deref(), Some("p1"));
        assert_eq!(
            store.active_palette().map(|p| p.name.as_str()),
            Some("Default")
        );
        assert!(colors(&store, "p1").is_empty(), "Default starts empty");
        for id in ["p2", "p3", "p4"] {
            assert_eq!(colors(&store, id).len(), 12, "{id} keeps 12 example colours");
        }
        assert_eq!(colors(&store, "p2")[0], "#f44336");
        assert_eq!(colors(&store, "p3")[0], "#ef4444");
        assert_eq!(colors(&store, "p4")[11], "#000080");
    }

    #[test]
    fn add_color_accepts_cap_of_64_and_rejects_the_65th() {
        assert_eq!(MAX_COLORS, 64);
        let mut store = store_with(vec![palette("p1", "Big", &[])], Some("p1"));
        for index in 0..MAX_COLORS {
            let hex = format!("#{index:06x}");
            assert_eq!(store.add_color("p1", &hex), Ok(true), "index {index}");
        }
        assert_eq!(colors(&store, "p1").len(), MAX_COLORS);
        let snapshot = store.clone();
        assert_eq!(
            store.add_color("p1", "#ffffff"),
            Err(PaletteError::TooManyColors)
        );
        assert_eq!(store, snapshot);
        assert_eq!(
            store.add_color("p1", "#000000"),
            Ok(false),
            "existing colour stays a no-op when full"
        );
        assert_eq!(store, snapshot);
    }

    #[test]
    fn v1_migration_adds_default_before_existing_palettes_and_keeps_active() {
        let input = r##"{
            "palettes": [
                {"id":"p1","name":"Material","colors":["#F44336","#4CAF50"]},
                {"id":"p2","name":"Work","colors":["#123456"]}
            ],
            "active": "p2"
        }"##;
        let store = parse(input);
        assert_eq!(ids(&store), vec!["p3", "p1", "p2"]);
        let names: Vec<&str> = store.palettes.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Default", "Material", "Work"]);
        assert!(colors(&store, "p3").is_empty());
        assert_eq!(colors(&store, "p1"), vec!["#f44336", "#4caf50"]);
        assert_eq!(colors(&store, "p2"), vec!["#123456"]);
        assert_eq!(store.active.as_deref(), Some("p2"), "valid active kept");

        let invalid_active =
            parse(r#"{"palettes":[{"id":"p1","name":"Only"}],"active":"ghost"}"#);
        assert_eq!(ids(&invalid_active), vec!["p2", "p1"]);
        assert_eq!(invalid_active.active.as_deref(), Some("p2"));
        assert_eq!(
            invalid_active
                .active_palette()
                .map(|p| p.name.as_str()),
            Some("Default")
        );

        let full_items: Vec<String> = (1..=MAX_PALETTES)
            .map(|index| format!(r#"{{"id":"p{index}","name":"N{index}"}}"#))
            .collect();
        let full = parse(&format!(
            r#"{{"palettes":[{}],"active":"p5"}}"#,
            full_items.join(",")
        ));
        assert_eq!(full.palettes.len(), MAX_PALETTES);
        assert_eq!(full.active.as_deref(), Some("p5"));
        assert!(full.palettes.iter().all(|p| p.name != "Default"));
    }

    #[test]
    fn v1_with_existing_default_keeps_active_and_targets_default_when_invalid() {
        let input = r##"{
            "palettes": [
                {"id":"p1","name":"default","colors":["#abcdef"]},
                {"id":"p2","name":"Work","colors":[]}
            ],
            "active": "p2"
        }"##;
        let store = parse(input);
        assert_eq!(ids(&store), vec!["p1", "p2"]);
        assert_eq!(store.palette_by_id("p1").unwrap().name, "default");
        assert_eq!(colors(&store, "p1"), vec!["#abcdef"]);
        assert_eq!(store.active.as_deref(), Some("p2"));

        let invalid = parse(
            r#"{"palettes":[{"id":"p1","name":"Other"},{"id":"p2","name":"Default"}],"active":"ghost"}"#,
        );
        assert_eq!(ids(&invalid), vec!["p1", "p2"]);
        assert_eq!(invalid.active.as_deref(), Some("p2"));
    }

    #[test]
    fn v2_does_not_readd_renamed_or_deleted_default_and_repairs_active() {
        let renamed = parse(
            r##"{"version":2,"palettes":[{"id":"p1","name":"Mine","colors":["#112233"]}],"active":"p1"}"##,
        );
        assert_eq!(ids(&renamed), vec!["p1"]);
        assert_eq!(renamed.palette_by_id("p1").unwrap().name, "Mine");
        assert_eq!(renamed.active.as_deref(), Some("p1"));

        let deleted = parse(
            r#"{"version":2,"palettes":[{"id":"p1","name":"Material"},{"id":"p2","name":"Tailwind"}],"active":"ghost"}"#,
        );
        assert_eq!(ids(&deleted), vec!["p1", "p2"]);
        assert_eq!(deleted.active.as_deref(), Some("p1"));

        let with_default = parse(
            r#"{"version":2,"palettes":[{"id":"p1","name":"Other"},{"id":"p2","name":"Default"}],"active":"ghost"}"#,
        );
        assert_eq!(with_default.active.as_deref(), Some("p2"));
    }

    #[test]
    fn zero_palette_stores_are_repaired_to_a_fresh_default() {
        for input in [
            r#"{"palettes":[],"active":null}"#,
            r#"{"version":2,"palettes":[],"active":null}"#,
            r#"{"palettes":[]}"#,
            r#"{"version":2,"palettes":[],"active":"p9"}"#,
            r#"{"palettes":[{"id":"p1","name":"   "}, 7]}"#,
        ] {
            let store = parse(input);
            assert_eq!(ids(&store), vec!["p1"], "input={input}");
            assert_eq!(store.palette_by_id("p1").unwrap().name, "Default");
            assert!(colors(&store, "p1").is_empty());
            assert_eq!(store.active.as_deref(), Some("p1"));
        }
    }

    #[test]
    fn delete_refuses_the_last_palette_and_leaves_the_store_intact() {
        let mut store = store_with(vec![palette("p1", "Only", &["#abcdef"])], Some("p1"));
        let snapshot = store.clone();
        assert_eq!(store.delete("p1"), Err(PaletteError::LastPalette));
        assert_eq!(store, snapshot);

        let mut defaults = PaletteStore::defaults();
        for id in ["p2", "p3", "p4"] {
            assert_eq!(defaults.delete(id), Ok(()));
        }
        assert_eq!(ids(&defaults), vec!["p1"]);
        assert_eq!(defaults.active.as_deref(), Some("p1"));
        let snapshot = defaults.clone();
        assert_eq!(defaults.delete("p1"), Err(PaletteError::LastPalette));
        assert_eq!(defaults, snapshot);
        assert_eq!(defaults.delete("ghost"), Err(PaletteError::NotFound));
    }

    #[test]
    fn serialize_emits_version_two_and_roundtrips() {
        assert_eq!(STORE_VERSION, 2);
        let mut store = PaletteStore::defaults();
        let id = store.create("Custom").unwrap();
        assert_eq!(store.add_color(&id, "#ABCDEF"), Ok(true));
        let text = serialize(&store);
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(value["version"], serde_json::json!(2));
        assert_eq!(value["active"], serde_json::json!("p1"));
        let palettes = value["palettes"].as_array().unwrap();
        assert_eq!(palettes.len(), 5);
        assert_eq!(palettes[0]["id"], serde_json::json!("p1"));
        assert_eq!(palettes[0]["name"], serde_json::json!("Default"));
        assert_eq!(palettes[0]["colors"], serde_json::json!([]));
        assert_eq!(parse(&text), store);

        assert!(serialize(&store_with(Vec::new(), None)).contains("\"version\":2"));
    }
}

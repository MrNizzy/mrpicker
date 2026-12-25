//! Path resolution for mrpicker's data and state files.

use std::path::{Path, PathBuf};

pub const APP_DIR_NAME: &str = "mrpicker";
pub const STATE_FILE_NAME: &str = "mrpicker-state.json";

fn non_empty(path: Option<&Path>) -> Option<&Path> {
    path.filter(|p| !p.as_os_str().is_empty())
}

pub fn resolve_data_dir(
    config_dir_override: Option<&Path>,
    appdata: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(override_dir) = non_empty(config_dir_override) {
        return Some(override_dir.to_path_buf());
    }
    non_empty(appdata).map(|dir| dir.join(APP_DIR_NAME))
}

pub fn resolve_state_dir(local_appdata: Option<&Path>) -> Option<PathBuf> {
    non_empty(local_appdata).map(|dir| dir.join(APP_DIR_NAME))
}

pub fn resolve_state_file(
    state_dir: Option<&Path>,
    rustyfiles_config_dir: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(rusty_dir) = non_empty(rustyfiles_config_dir) {
        return Some(rusty_dir.join(STATE_FILE_NAME));
    }
    non_empty(state_dir).map(|dir| dir.join(STATE_FILE_NAME))
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

pub fn data_dir_from_env() -> Option<PathBuf> {
    let override_dir = env_path("MRPICKER_CONFIG_DIR");
    let appdata = env_path("APPDATA");
    resolve_data_dir(override_dir.as_deref(), appdata.as_deref())
}

pub fn state_dir_from_env() -> Option<PathBuf> {
    let local = env_path("LOCALAPPDATA");
    resolve_state_dir(local.as_deref())
}

pub fn state_file_from_env() -> Option<PathBuf> {
    let state_dir = state_dir_from_env();
    let rusty = env_path("RUSTYFILES_CONFIG_DIR");
    resolve_state_file(state_dir.as_deref(), rusty.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_override_wins_over_appdata() {
        let override_dir = PathBuf::from(r"C:\custom\mrpicker");
        let appdata = PathBuf::from(r"C:\Users\u\AppData\Roaming");
        assert_eq!(
            resolve_data_dir(Some(&override_dir), Some(&appdata)),
            Some(override_dir)
        );
    }

    #[test]
    fn data_dir_defaults_to_appdata_mrpicker_and_ignores_empty_override() {
        let appdata = PathBuf::from(r"C:\Users\u\AppData\Roaming");
        assert_eq!(
            resolve_data_dir(None, Some(&appdata)),
            Some(appdata.join("mrpicker"))
        );
        assert_eq!(
            resolve_data_dir(Some(Path::new("")), Some(&appdata)),
            Some(appdata.join("mrpicker"))
        );
        assert_eq!(resolve_data_dir(None, None), None);
    }

    #[test]
    fn state_dir_defaults_to_localappdata_mrpicker() {
        let local = PathBuf::from(r"C:\Users\u\AppData\Local");
        assert_eq!(
            resolve_state_dir(Some(&local)),
            Some(local.join("mrpicker"))
        );
        assert_eq!(resolve_state_dir(Some(Path::new(""))), None);
        assert_eq!(resolve_state_dir(None), None);
    }

    #[test]
    fn state_file_moves_next_to_rustyfiles_settings_when_rustyfiles_config_dir_is_set() {
        let local_state = PathBuf::from(r"C:\Users\u\AppData\Local\mrpicker");
        let rusty = PathBuf::from(r"C:\Users\u\AppData\Roaming\rustyfiles");
        assert_eq!(
            resolve_state_file(Some(&local_state), Some(&rusty)),
            Some(rusty.join("mrpicker-state.json"))
        );
        assert_eq!(
            resolve_state_file(Some(&local_state), None),
            Some(local_state.join("mrpicker-state.json"))
        );
        assert_eq!(
            resolve_state_file(Some(&local_state), Some(Path::new(""))),
            Some(local_state.join("mrpicker-state.json"))
        );
        assert_eq!(resolve_state_file(None, None), None);
    }
}

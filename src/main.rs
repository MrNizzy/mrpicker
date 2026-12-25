// F0 scaffold: parsing, look and path resolution are unit-tested; the GUI,
// hotkey and lifecycle wiring arrive with T2+.
#![allow(dead_code)]

mod args;
mod layout;
mod look;
mod paths;

fn main() {
    let args = args::parse_env();
    let resolved = look::resolve_from_env(&args);
    let _language = look::effective_language(
        resolved.language.as_deref(),
        look::windows_display_language().as_deref(),
    );
}

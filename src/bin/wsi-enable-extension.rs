//! Installer step: add the extension to GNOME's enabled list, keeping the others.
//!
//! GNOME reads the list at login, so this works before the Shell knows the files.

use linux_window_selection_indicator::extension_list::with_extension;
use linux_window_selection_indicator::gsettings::Settings;
use linux_window_selection_indicator::logging::{log, trace};
use std::process::ExitCode;

const UUID: &str = "window-selection-indicator@local";
const KEY: &str = "enabled-extensions";

/// Enable the extension for the current user.
///
/// Parameters: None.
/// Returns: exit code 0 when enabled, 1 on failure.
fn main() -> ExitCode {
    trace("wsi-enable-extension: parameters=none");
    let code = ExitCode::from(u8::from(enable().is_none()));
    trace(&format!("wsi-enable-extension -> {code:?}"));
    code
}

/// Write the enabled list only when the extension is missing from it.
///
/// Parameters: None.
/// Returns: Some(()) when enabled, or None after reporting a failure.
fn enable() -> Option<()> {
    trace("enable: parameters=none");
    let settings = Settings {
        schema: "org.gnome.shell",
        schema_dir: None,
    };
    match with_extension(&settings.get(KEY)?, UUID) {
        Ok(Some(list)) => settings.set(KEY, &list)?,
        Ok(None) => {}
        Err(message) => {
            log("ERROR", &message);
            return None;
        }
    }
    trace("enable -> Some(())");
    Some(())
}

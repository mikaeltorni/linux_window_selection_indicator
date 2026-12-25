//! The `lwsi ptr` command: parse one request, then read or change the pointer.

use crate::gsettings::Settings;
use crate::logging::{log, trace};
use std::path::Path;

const EXTENSION_DIR: &str = ".local/share/gnome-shell/extensions/window-selection-indicator@local";
const SCHEMA: &str = "org.gnome.shell.extensions.window-selection-indicator";
const HELP: &str = "Usage: lwsi ptr [on|off|status|N]\n\
    N: maximum length in pixels (1–1000); a number also enables the pointer.";

/// One accepted command line.
#[derive(Debug, PartialEq)]
pub enum Request {
    Help,
    Status,
    Enable(bool),
    Length(u16),
}

/// Turn command-line arguments into a request.
///
/// Parameters: arguments - words after the program name.
/// Returns: the request, or the usage error to show.
pub fn parse(arguments: &[String]) -> Result<Request, &'static str> {
    trace(&format!("parse({arguments:?})"));
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let request = match words.as_slice() {
        ["--help" | "-h", ..] => Ok(Request::Help),
        [] | ["ptr"] | ["ptr", "" | "status"] => Ok(Request::Status),
        ["ptr", "on"] => Ok(Request::Enable(true)),
        ["ptr", "off"] => Ok(Request::Enable(false)),
        ["ptr", length] => parse_length(length).map(Request::Length),
        _ => Err("usage: lwsi ptr [on|off|status|N]"),
    };
    trace(&format!("parse -> {request:?}"));
    request
}

/// Accept one to four digits, leading zeros included, from 1 to 1000.
///
/// Parameters: text - typed length.
/// Returns: the length in pixels, or the error to show.
fn parse_length(text: &str) -> Result<u16, &'static str> {
    trace(&format!("parse_length({text:?})"));
    let digits = text.len() <= 4 && text.bytes().all(|byte| byte.is_ascii_digit());
    let length = text
        .parse()
        .ok()
        .filter(|length| digits && (1..=1000).contains(length))
        .ok_or("pointer length must be an integer from 1 to 1000 pixels");
    trace(&format!("parse_length -> {length:?}"));
    length
}

/// Carry out one command line against the extension installed in a home folder.
///
/// Parameters: arguments - words after the program name; home - user's home folder.
/// Returns: the exit code: 0 done, 1 settings failure, 2 usage error.
pub fn run(arguments: &[String], home: &Path) -> u8 {
    trace(&format!("run({arguments:?}, {home:?})"));
    let code = match parse(arguments) {
        Ok(Request::Help) => {
            println!("{HELP}");
            0
        }
        Ok(request) => {
            let schemas = home.join(EXTENSION_DIR).join("schemas");
            if schemas.join("gschemas.compiled").is_file() {
                let settings = Settings {
                    schema: SCHEMA,
                    schema_dir: Some(schemas),
                };
                u8::from(apply(&request, &settings).is_none())
            } else {
                log(
                    "ERROR",
                    "indicator is not installed; run bash install.sh --select outline,ptr",
                );
                1
            }
        }
        Err(message) => {
            log("ERROR", message);
            2
        }
    };
    trace(&format!("run -> {code}"));
    code
}

/// Store the requested change, then print the resulting state.
///
/// Parameters: request - accepted request; settings - installed pointer settings.
/// Returns: Some(()) when every settings call succeeded, otherwise None.
fn apply(request: &Request, settings: &Settings) -> Option<()> {
    trace(&format!("apply({request:?})"));
    match request {
        Request::Help | Request::Status => {}
        Request::Enable(enabled) => set_enabled(settings, *enabled)?,
        Request::Length(length) => {
            settings.set("pointer-max-length", &length.to_string())?;
            log("INFO", &format!("cursor vector maximum length {length}px"));
            set_enabled(settings, true)?;
        }
    }
    let state = on_off(settings.get("pointer-enabled")? == "true");
    let length = settings.get("pointer-max-length")?;
    println!("ptr {state} {length}px");
    trace("apply -> Some(())");
    Some(())
}

/// Store whether the pointer line is shown.
///
/// Parameters: settings - installed pointer settings; enabled - wanted state.
/// Returns: Some(()) once stored, or None on failure.
fn set_enabled(settings: &Settings, enabled: bool) -> Option<()> {
    trace(&format!("set_enabled({enabled})"));
    settings.set("pointer-enabled", &enabled.to_string())?;
    log("INFO", &format!("cursor vector {}", on_off(enabled)));
    trace("set_enabled -> Some(())");
    Some(())
}

/// Name a switch state the way the command accepts and prints it.
///
/// Parameters: enabled - switch state.
/// Returns: "on" or "off".
fn on_off(enabled: bool) -> &'static str {
    trace(&format!("on_off({enabled})"));
    let name = if enabled { "on" } else { "off" };
    trace(&format!("on_off -> {name}"));
    name
}

//! Control the installed pointer live: `lwsi ptr [on|off|status|1..1000]`.

use linux_window_selection_indicator::{logging::log, pointer};
use std::path::PathBuf;
use std::process::ExitCode;

/// Run the command for the current user's home folder.
///
/// Parameters: None (reads the command line and `HOME`).
/// Returns: the command's exit code.
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let Some(home) = std::env::var_os("HOME") else {
        log("ERROR", "HOME is not set");
        return ExitCode::from(1);
    };
    ExitCode::from(pointer::run(&arguments, &PathBuf::from(home)))
}

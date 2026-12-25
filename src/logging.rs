//! Stderr logging; stdout stays reserved for command results.

/// Print one status line in the format the Bash installer also uses.
///
/// Parameters: level - severity label; message - text to show.
/// Returns: None.
pub fn log(level: &str, message: &str) {
    eprintln!("Window Selection Indicator [{level}]: {message}");
}

/// Print a function entry or exit line when `ISC_LOG_LEVEL=debug`.
///
/// Parameters: message - function name with its parameters or result.
/// Returns: None.
pub fn trace(message: &str) {
    if std::env::var_os("ISC_LOG_LEVEL").is_some_and(|level| level == "debug") {
        log("DEBUG", message);
    }
}

//! Access to one GSettings schema through the `gsettings` command.

use crate::logging::{log, trace};
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// A schema and, for schemas outside the system path, its compiled directory.
pub struct Settings {
    pub schema: &'static str,
    pub schema_dir: Option<PathBuf>,
}

impl Settings {
    /// Read one key.
    ///
    /// Parameters: self - schema to query; key - setting name.
    /// Returns: the printed value without its newline, or None on failure.
    pub fn get(&self, key: &str) -> Option<String> {
        let value = self.run(&["get", self.schema, key]);
        trace(&format!("Settings::get({key}) -> {value:?}"));
        value
    }

    /// Write one key.
    ///
    /// Parameters: self - schema to change; key - setting name; value - GVariant text.
    /// Returns: Some(()) once stored, or None on failure.
    pub fn set(&self, key: &str, value: &str) -> Option<()> {
        let stored = self.run(&["set", self.schema, key, value]).map(|_| ());
        trace(&format!("Settings::set({key}, {value}) -> {stored:?}"));
        stored
    }

    /// Run `gsettings`, leaving its own error text on stderr.
    ///
    /// Parameters: self - schema directory source; arguments - command arguments.
    /// Returns: trimmed stdout, or None when the command fails.
    fn run(&self, arguments: &[&str]) -> Option<String> {
        trace(&format!("Settings::run({arguments:?})"));
        let mut command = Command::new("gsettings");
        command.args(arguments).stderr(Stdio::inherit());
        if let Some(directory) = &self.schema_dir {
            command.env("GSETTINGS_SCHEMA_DIR", directory);
        }
        let output = match command.output() {
            Ok(output) => output,
            Err(error) => {
                log("ERROR", &format!("gsettings could not run: {error}"));
                return None;
            }
        };
        let text = String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned();
        output.status.success().then_some(text)
    }
}

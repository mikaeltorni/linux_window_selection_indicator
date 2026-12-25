//! Run the built `lwsi` command against a temporary home and a fake `gsettings`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

const FAKE: &str = r#"#!/bin/sh
[ -e "$HOME/broken" ] && exit 1
if [ "$1" = set ]; then printf '%s\n' "$4" >"$HOME/$3"; else cat "$HOME/$3"; fi
"#;

/// A temporary home folder that is removed when the test ends.
struct Home(PathBuf);

impl Home {
    /// Create a home with stored pointer defaults and the fake command.
    ///
    /// Parameters: name - unique folder name; installed - add the compiled schema.
    /// Returns: the prepared home.
    fn new(name: &str, installed: bool) -> Self {
        println!("Home::new({name}, {installed})");
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&root);
        let schemas = root
            .join(".local/share/gnome-shell/extensions/window-selection-indicator@local/schemas");
        fs::create_dir_all(&schemas).unwrap();
        if installed {
            fs::write(schemas.join("gschemas.compiled"), "").unwrap();
        }
        fs::write(root.join("pointer-enabled"), "false\n").unwrap();
        fs::write(root.join("pointer-max-length"), "100\n").unwrap();
        fs::write(root.join("gsettings"), FAKE).unwrap();
        fs::set_permissions(root.join("gsettings"), PermissionsExt::from_mode(0o755)).unwrap();
        println!("{root:?}");
        Self(root)
    }

    /// Run lwsi in this home.
    ///
    /// Parameters: self - home to use; arguments - command arguments.
    /// Returns: exit status and captured output.
    fn lwsi(&self, arguments: &[&str]) -> Output {
        println!("Home::lwsi({arguments:?})");
        let path = format!("{}:{}", self.0.display(), std::env::var("PATH").unwrap());
        let output = Command::new(env!("CARGO_BIN_EXE_lwsi"))
            .args(arguments)
            .env("HOME", &self.0)
            .env("PATH", path)
            .env_remove("ISC_LOG_LEVEL")
            .output()
            .unwrap();
        println!("{output:?}");
        output
    }
}

impl Drop for Home {
    /// Remove the temporary folder.
    ///
    /// Parameters: self - home to remove.
    /// Returns: None.
    fn drop(&mut self) {
        println!("Home::drop({:?})", self.0);
        let _ = fs::remove_dir_all(&self.0);
        println!("None");
    }
}

/// Accepted commands print the state and keep the previous length.
///
/// Parameters: None.
/// Returns: None.
#[test]
fn accepted_commands_change_and_print_state() {
    println!("parameters=none");
    let home = Home::new("accepted", true);
    let cases: [(&[&str], &str); 9] = [
        (&[], "ptr off 100px\n"),
        (&["ptr"], "ptr off 100px\n"),
        (&["ptr", "on"], "ptr on 100px\n"),
        (&["ptr", "off"], "ptr off 100px\n"),
        (&["ptr", "0095"], "ptr on 95px\n"),
        (&["ptr", "1"], "ptr on 1px\n"),
        (&["ptr", "1000"], "ptr on 1000px\n"),
        (&["ptr", "off"], "ptr off 1000px\n"),
        (&["ptr", "status"], "ptr off 1000px\n"),
    ];
    for (arguments, expected) in cases {
        let output = home.lwsi(arguments);
        assert_eq!(output.status.code(), Some(0), "{arguments:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{arguments:?}"
        );
    }
    println!("None");
}

/// Rejected commands exit 2 with nothing on stdout and nothing stored.
///
/// Parameters: None.
/// Returns: None.
#[test]
fn rejected_commands_leave_settings_alone() {
    println!("parameters=none");
    let home = Home::new("rejected", true);
    let length_error = "pointer length must be an integer from 1 to 1000 pixels";
    let usage_error = "usage: lwsi ptr [on|off|status|N]";
    let cases: [(&[&str], &str); 10] = [
        (&["ptr", "0"], length_error),
        (&["ptr", "1001"], length_error),
        (&["ptr", "00095"], length_error),
        (&["ptr", "-1"], length_error),
        (&["ptr", "+5"], length_error),
        (&["ptr", "95 px"], length_error),
        (&["ptr", "nope"], length_error),
        (&["ptr", "on", "extra"], usage_error),
        (&["unknown"], usage_error),
        (&[""], usage_error),
    ];
    for (arguments, message) in cases {
        let output = home.lwsi(arguments);
        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        assert!(output.stdout.is_empty(), "{arguments:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            format!("Window Selection Indicator [ERROR]: {message}\n"),
            "{arguments:?}"
        );
    }
    let state = home.lwsi(&["ptr", "status"]);
    assert_eq!(String::from_utf8_lossy(&state.stdout), "ptr off 100px\n");
    println!("None");
}

/// Help works anywhere; a missing install or failing gsettings exits 1.
///
/// Parameters: None.
/// Returns: None.
#[test]
fn help_and_failures_use_their_exit_codes() {
    println!("parameters=none");
    let missing = Home::new("missing", false);
    for flag in ["--help", "-h"] {
        let output = missing.lwsi(&[flag]);
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "Usage: lwsi ptr [on|off|status|N]\nN: maximum length in pixels (1–1000); a number also enables the pointer.\n"
        );
    }
    let output = missing.lwsi(&["ptr", "on"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("indicator is not installed"));

    let broken = Home::new("broken-settings", true);
    fs::write(broken.0.join("broken"), "").unwrap();
    for action in ["on", "95", "status"] {
        let output = broken.lwsi(&["ptr", action]);
        assert_eq!(output.status.code(), Some(1), "{action}");
        assert!(output.stdout.is_empty(), "{action}");
    }
    println!("None");
}

# Linux Window Selection Indicator — GNOME focused-window outline

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Linux Window Selection Indicator is a GNOME focused-window outline extension for users who
want a visible border that follows the active application window.

It draws a teal border around the window you are typing in, so you can find it at a
glance on a busy or multi-monitor desktop. An optional line points from the cursor
toward that window.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_window_selection_indicator)](https://github.com/mikaeltorni/linux_window_selection_indicator/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_window_selection_indicator)](https://github.com/mikaeltorni/linux_window_selection_indicator/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_window_selection_indicator)](https://github.com/mikaeltorni/linux_window_selection_indicator/issues)

[Installation](#install) · [Pointer settings](#live-pointer-controls) · [Environment variables](#environment-variables) · [FAQ](#gnome-focused-window-outline-faq) · [MIT license](LICENSE.md)

## What the focused-window outline does

- Draws a 4px teal border at 60% opacity around the focused window.
- Follows focus, moves, resizes and workspace changes.
- Works with normal windows, including terminals, browsers and editors.
- Never blocks clicks or drag and drop.
- Can add a cursor-to-window line, switched on or off with one command.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11, the workstation VM used for verification.
- **Declared support:** GNOME Shell 45–50 (extension `metadata.json`).
- **Tools:** Bash, Python 3 and the GNOME settings tools (`gsettings`, `glib-compile-schemas`). No extra Python packages.
- **Rust:** the installer builds the `lwsi` command with your Cargo (1.75 or newer). If Cargo is missing on x86-64, it uses `curl` to download a checksum-verified Rust toolchain into `~/.cargo` and `~/.rustup` (about 800 MB). No C compiler is needed.
- **Access:** no root, account or API key needed.

## Quick start

Run the installer as your desktop user inside your GNOME session:

```bash
git clone https://github.com/mikaeltorni/linux_window_selection_indicator.git
cd linux_window_selection_indicator
bash install.sh --select outline
bash install.sh --detect
```

Then load the extension: on X11 press `Alt+F2`, type `r` and press Enter; on Wayland,
log out and back in. A teal border should appear around the focused window.

## Install

There are two components. `outline` is on by default. `ptr`, the cursor line, is off
by default and needs `outline`.

| Command | What it does |
| --- | --- |
| `bash install.sh` | Open a menu, or install the defaults when there is no terminal |
| `bash install.sh --select outline,ptr` | Install the border and the cursor line |
| `bash install.sh --select outline,ptr --ptr-length 95` | Also set the line's maximum length |
| `bash install.sh --list-components` | List components and their defaults |
| `bash install.sh --detect` | Show what is installed |
| `bash install.sh --uninstall ptr` | Turn off only the line |
| `bash install.sh --uninstall outline` | Disable the extension; its files and line preference stay |

No command needs `sudo`. The installer copies the extension and the `lwsi` command into your home folder and adds the extension to GNOME's enabled list;
[installed files](docs/installer.md#installed-files) lists the exact paths. To delete
the files as well, [remove everything](docs/installer.md#remove-everything).

To update, run `git pull && bash install.sh --reconfigure outline`, then load the
extension again as above. You can also choose this project in the
[mt_stack](https://github.com/mikaeltorni/mt_stack) installer. The
[installer reference](docs/installer.md) lists every option.

## Live pointer controls

The installer adds the `lwsi` command to `~/.local/bin`. It controls only the cursor
line, and changes apply immediately:

```sh
lwsi ptr 95      # set the maximum length to 95px and turn the line on
lwsi ptr off     # hide the line, keeping its length and the outline
lwsi ptr on      # show the line at the saved length
lwsi ptr status  # print e.g. "ptr on 95px"
lwsi --help
```

`lwsi` and `lwsi ptr` also print the status. If the command is not found, run
`~/.local/bin/lwsi`.

### Settings reference

The line's two settings are stored in GSettings, GNOME's settings store, under
`org.gnome.shell.extensions.window-selection-indicator`. They survive logins and updates.

| Key | Type | Default | What it does |
| --- | --- | --- | --- |
| `pointer-enabled` | boolean | `false` | Show the cursor-to-window line |
| `pointer-max-length` | integer, 1–1000 | `100` | Maximum line length in logical pixels |

`lwsi` is the simplest way to change them. To use `gsettings`, point it at the
extension's schema folder:

```bash
GSETTINGS_SCHEMA_DIR="$HOME/.local/share/gnome-shell/extensions/window-selection-indicator@local/schemas" \
  gsettings set org.gnome.shell.extensions.window-selection-indicator pointer-max-length 95
```

The border's color, width and opacity are fixed. The extension has no preferences
window and adds no keyboard shortcuts.

## Environment variables

These two are optional and read only while the installer runs, for example
`WSI_PTR=off bash install.sh --default`. The result is saved in the settings above.

| Variable | Default | What it does |
| --- | --- | --- |
| `WSI_PTR` | unset, which keeps your current setting | `on` or `off`; overrides the `ptr` selection |
| `WSI_PTR_LENGTH` | unset, which keeps the saved length (`100` at first) | Maximum line length, 1–1000; `--ptr-length` wins over it |

The [installer reference](docs/installer.md#shared-installer-variables) lists the
optional variables for the target account, logs and saved selections.

## GNOME focused-window outline FAQ

### What does the outline follow?

The focused application window, as focus, position, size or workspace changes. It applies to normal windows such as terminals, browsers, and editors.

### How do I install only the focus outline?

Run `bash install.sh --select outline` from the checkout as the GNOME desktop user. Check the result with `bash install.sh --detect`.

### How do I enable the cursor-to-window line?

Run `bash install.sh --select outline,ptr`. If the outline is already installed, `lwsi ptr on` is enough.

### When does the line disappear?

It hides when the cursor is inside the focused window, when no window is focused, and while the overview is open. It also gets shorter as the cursor nears the window. If it never appears, check `lwsi ptr status`.

### Where do I change the pointer visualization?

Use [`lwsi`](#live-pointer-controls) to turn the line on or off and set its length. Its color and width are fixed.

### Why is there no border after installing?

Load the extension as described in [Quick start](#quick-start), then run `gnome-extensions info window-selection-indicator@local`. If it is enabled but not active, GNOME may have all user extensions turned off, which this installer does not change. Run `gsettings set org.gnome.shell disable-user-extensions false` to allow them.

### Why can I not drag favourites in the taskbar?

An older loaded copy of the extension could block dragging. Run `lwsi ptr off` for an immediate fix. Then update, load the new code as described in [Quick start](#quick-start), and run `lwsi ptr on`.

## Related GNOME window tools

Both are optional; the outline works without them.

- [Linux Hotkey Window Tools](https://github.com/mikaeltorni/linux_hotkey_window_tools) moves and resizes windows with the pointer.
- [Agent Command Center](https://github.com/mikaeltorni/linux_agent_command_center) draws its own status outlines around agent terminals; [the two are independent](docs/design.md#relationship-to-other-mt_stack-projects).

## Verification

The tests use a temporary home and never open windows or reload your desktop. See
[how to run them](docs/installer.md#run-the-tests), or read
[how the outline and line are drawn](docs/design.md). Report problems in
[issues](https://github.com/mikaeltorni/linux_window_selection_indicator/issues).

## License

Linux Window Selection Indicator uses the [MIT license](LICENSE.md). It is provided as is, without warranty; read the [disclaimer](docs/disclaimer.md).

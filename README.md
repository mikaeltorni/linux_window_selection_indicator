# Linux Window Selection Indicator — GNOME focused-window outline

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Linux Window Selection Indicator is a GNOME focused-window outline extension for users who
want a visible border that follows the active application window.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_window_selection_indicator)](https://github.com/mikaeltorni/linux_window_selection_indicator/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_window_selection_indicator)](https://github.com/mikaeltorni/linux_window_selection_indicator/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_window_selection_indicator)](https://github.com/mikaeltorni/linux_window_selection_indicator/issues)

[Installation](#install) · [Pointer settings](#live-pointer-controls) · [Verification](#verification) · [Installer commands](#installer-lifecycle) · [MIT license](LICENSE.md)

[Linux Hotkey Window Tools](https://github.com/mikaeltorni/linux_hotkey_window_tools) provides pointer-driven movement and resizing alongside the visual focus indicator.

## Quick start

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_window_selection_indicator.git
cd linux_window_selection_indicator
bash install.sh --list-components
```

Install the extension from the target user's GNOME session:

```bash
bash install.sh --select outline
bash install.sh --detect
```

The Ubuntu 24.04.5 GNOME 46 X11 workstation VM detected the outline and confirmed its extension was active.

A small GNOME Shell extension that draws a 4px teal outline at 60% opacity
around the focused application window. It follows focus, moves, resizes, and
workspace changes on every normal window, including terminals, browsers, and
editors.
The extension does not inspect agent processes, statuses, or terminal classes.

The optional `ptr` component draws a 4px teal line from the cursor hotspot
toward the nearest edge of the focused window, only on the active workspace. It disappears
when the cursor enters the window, focus is absent, or the overview is open.
The line shortens smoothly as the cursor approaches the nearest window edge.
Its length is the lesser of the actual window distance and the configured maximum
(100px by default) multiplied by the square root of the current distance divided
by the farthest possible distance from this window across every connected monitor.
This curve keeps the stroke visible past the cursor graphic during an approach;
a strictly linear scale made the line disappear under the cursor well before it
reached the window. The farthest reachable monitor pixel gives the full configured
length, and the line reaches zero at the window edge. Monitor positions,
resolutions, and window moves/resizes are included automatically; empty gaps in
staggered monitor layouts do not count. Neither indicator intercepts clicks or
drag targets. Both actors are explicitly excluded from Shell actor picking:
GNOME drag and drop uses `Clutter.PickMode.ALL`, which also includes actors
marked `reactive: false`. Without that exclusion, the cursor vector could hide
taskbar favourites from drop detection and prevent reordering.

The pointer uses the original direct tracking behavior without motion prediction
or smoothing. Polling targets 1000 probes per second with 1ms timer delays
and monotonic deadlines. This is a best-effort target: other Shell work can
delay [GLib timer dispatch](https://docs.gtk.org/glib/func.timeout_add.html).
A delayed callback resumes normally instead of issuing a catch-up burst.
Polling runs at normal priority so it yields to input processing. A cursor move
queues a normal compositor redraw; while that frame is pending, redundant polls
are skipped. The pre-paint callback positions a bounded paint region, then the
vector's own `Clutter.Content` callback samples the actual cursor again when its
paint nodes are built, after layout and frame preparation. This removes the
extra stale-input interval between the global pre-paint sample and drawing the
line. It leaves the hardware cursor unchanged and uses no prediction or smoothing.

The region includes a 64px margin for input arriving during frame preparation.
A sudden warp beyond that margin omits the stroke for the current frame; the
next tracking tick moves the region and redraws it safely. The line is never
painted outside the area the compositor has reserved for this frame. A single
1×6 texture supplies the four-pixel stroke, with one transparent row on each
side. GPU paint nodes place and rotate it without Cairo repainting or per-motion allocation changes. The region resizes
only when the configured maximum length changes. Window/monitor geometry stays
cached until it changes. Stationary input does not force redraws; disabling
`ptr` removes both tracking callbacks.

Visible updates still depend on compositor/display timing: a 120Hz monitor
cannot display 1000 frames per second just because the tracker targets 1000Hz.
The installer preserves display settings. The hardware cursor can still update
between compositor presentations, so zero separation at every instant is not
promised. The paint-time sampling follows GNOME's
[content rendering interface](https://raw.githubusercontent.com/GNOME/gnome-shell/gnome-46/js/ui/magnifier.js)
and the [Mutter frame sequence](https://raw.githubusercontent.com/GNOME/mutter/gnome-46/clutter/clutter/clutter-stage-view.c).

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11 — the workstation VM used for verification.
- GNOME Shell 45–50 (extension `metadata.json`)

## Install

Run `bash install.sh` from this checkout for the component menu (or defaults
without a terminal). The outline is default-on; the cursor vector is default-off.
Use `bash install.sh --select outline,ptr` to install both. The master setup's
`installation_configs/default.json` preset selects the outline and leaves the pointer
vector off; `installation_configs/empty.json` selects no components. Use
`bash install.sh --uninstall ptr` to disable only the vector. `--default`, `--all`,
`--list-components`, `--detect`, and `--reconfigure ptr` use the shared framework.

The installer copies the extension to the desktop user's `~/.local/share/gnome-shell/extensions` and enables it.
On X11, new extension code requires GNOME Shell's in-place Alt+F2 `r` reload;
on Wayland, sign out and back in after installation. No extra Python packages
or root access are required.

If the cursor vector disappears while the outline is still visible, check
`lwsi ptr status`. A saved `off` setting persists across logins and ordinary
outline reinstalls; use `lwsi ptr on` to restore it at its saved maximum length.
The pointer intentionally hides when the cursor is inside the focused window,
when no eligible window is focused, and while the overview is open.

If favourite dragging is blocked by an older loaded copy, `lwsi ptr off` disables
the vector immediately while keeping the outline. Install the corrected code
and activate it with the X11 reload or the next Wayland login described above,
then use `lwsi ptr on`. The current code excludes both indicators from drag-target
picking, so the restored vector allows taskbar favourites to be reordered.

Set `WSI_PTR=on` or `WSI_PTR=off` when running the installer to explicitly
persist pointer enablement, for example `WSI_PTR=off bash install.sh --default`.
The override takes precedence over selecting `ptr`; omitting it preserves your
current setting unless you explicitly install or uninstall `ptr`. GNOME Shell
reads the saved setting live, so an export in a terminal alone has no effect.

Configure the maximum length in the installer menu's `ptr` settings, or use
`bash install.sh --select outline,ptr --ptr-length 95`. `WSI_PTR_LENGTH=95`
provides the same setting through the environment; the CLI option takes
precedence. The accepted range is 1–1000 logical pixels. Length changes apply
live and preserve the pointer's on/off setting. `--configure-component ptr`
opens the same length prompt, including before the first install.

## Live pointer controls

The installer adds `lwsi` to `~/.local/bin`. It controls just the pointer:

```sh
lwsi ptr 95      # maximum 95px and enable
lwsi ptr off     # hide the vector, keeping its length and the outline
lwsi ptr on      # enable at the saved length
lwsi ptr status  # print e.g. "ptr on 95px"
lwsi ptr         # same status; plain "lwsi" also shows status
lwsi --help
```

These commands apply immediately through the same saved settings as the
installer. `on` and `off` preserve the maximum length. Invalid lengths or extra
arguments fail without changing settings. If `~/.local/bin` is absent from your
shell's PATH, use `~/.local/bin/lwsi` directly.

### Settings reference

The extension is `window-selection-indicator@local` (GNOME Shell 45–50),
deployed to `~/.local/share/gnome-shell/extensions/window-selection-indicator@local/`
and appended to `org.gnome.shell enabled-extensions`. Its schema
`org.gnome.shell.extensions.window-selection-indicator` has two keys:

| Key | Type | Range | Default | Effect |
| --- | --- | --- | --- | --- |
| `pointer-enabled` | bool | — | `false` | Show the cursor-to-window pointer vector. |
| `pointer-max-length` | int | 1–1000 | `100` | Maximum pointer length in px. |

Change them with the installed schema dir
(`WSI_SETTINGS_DIR`, default `$XDG_CACHE_HOME/linux-window-selection-indicator/schemas`)
or via `lwsi` / the installer's `--ptr-length N` (1–1000, default 100; CLI wins
over `WSI_PTR_LENGTH`). The outline itself (4 px teal at 60% opacity around the
focused window) is not configurable and the extension registers no keyboard
shortcuts. `WSI_TARGET_DIR` overrides the deploy path for tests.

Agent Command Center can install this component from a sibling checkout. It
continues to decide agent lifecycle colors and renders those in its own Kitty
outlines; this repository owns only the focused-window indication.

The indicator reads GNOME Shell's focused window directly. It does not read or
publish Linux Keyboard Workflows notes, ACC status snapshots, prompts, or agent state,
so the teal focus indicator never appears as content in the Linux Keyboard Workflows
note display. When an ACC terminal is focused, its ACC status outline and this
focus indicator are independent layers.

The focused-window outline is stacked immediately above the window in GNOME's
window group. Always on top application popups, including Linux Keyboard Workflows's
notes overlay, and GNOME Shell chrome remain above it.

## Environment variables

Environment variables owned by this repository (all prefixed `WSI_`):

| Variable | Default | Where read | Meaning |
| --- | --- | --- | --- |
| `WSI_PTR` | unset (`on` for a fresh `ptr` install) | `lib/pointer_settings.sh`, `lib/installer.sh` | `on`/`off`; persists pointer (cursor-to-window line) enablement during install. |
| `WSI_PTR_LENGTH` | `100` (range 1–1000) | `lib/pointer_settings.sh`, `lib/installer.sh` | Maximum pointer line length in logical pixels; CLI `--ptr-length` takes precedence. |
| `WSI_TEST_HOME` | unset | `tests/test_installer.sh` | Test-only sandbox home for the installer lifecycle test. |

Internal shell paths (`WSI_TARGET_DIR`, `WSI_SCHEMA`, `WSI_SETTINGS_DIR`) are
also `WSI_`-prefixed. The installer only reads these variables from its own
process environment; it never writes them into the user's shell rc files,
`/etc/environment`, or systemd units, so there is nothing to overwrite on the
target system. `WSI_FORBIDDEN_MARKER` in `tests/check_standalone_support.py` is
a test-only fixture.

## Verification

From the project checkout, run:

```sh
node tests/test_pointer.cjs
node tests/test_pointer_paint.cjs
bash tests/test_installer.sh
bash tests/test_extension_contract.sh
bash tests/test_installation_configs.sh
```

The pointer tests use a mocked Shell; installer tests use a temporary home and
an isolated settings backend. They cover workspace/focus visibility, shrinking
and length limits, live enablement, installer selection, configuration before
the first install, invalid input, and the installed command and copy lists.
They do not open windows or reload your desktop. Node is only needed for tests.
The pointer suite also checks drag-target transparency before and after live
pointer enablement; its cases are mapped in [drag target coverage](tests/drag_target_coverage.md).
The restoration and four-pixel paint cases are mapped in
[pointer restoration coverage](tests/restoration_coverage.md).

## Disclaimer

This software is provided under the MIT License on an **“as is”** basis, without warranties of any kind. To the maximum extent permitted by applicable law, the authors and copyright holders shall not be liable for any claims, damages, losses, or other liability arising from the use of this software.

You are solely responsible for determining whether this software is suitable, safe, lawful, and appropriate for your intended use. Unless explicitly stated otherwise, this project is general-purpose software and is not designed, tested, certified, or approved for safety-critical, medical, automotive, aviation, industrial-control, life-support, cybersecurity-critical, financial-critical, or other high-risk use cases.

The authors and copyright holders make no guarantees regarding security, reliability, availability, correctness, compliance, non-infringement, or fitness for any particular purpose.

This notice is intended to clarify the nature of the project and does not impose additional restrictions beyond the MIT License.

## GNOME focused-window outline FAQ

### What does the outline follow?

The outline follows the focused application window as focus, window geometry, or workspace changes. It applies to normal windows such as terminals, browsers, and editors.

### How do I install only the focus outline?

Run `bash install.sh --select outline` from the checkout as the GNOME desktop user. Check the result with `bash install.sh --detect`.

### How do I enable the cursor-to-window line?

Select the optional `ptr` component in addition to `outline`. The installer lists `outline` as its prerequisite.

### When does the line disappear?

It disappears when the pointer is inside the focused window, there is no focused window, or the overview is open. The line length changes as the pointer approaches the nearest edge.

### Where do I change the pointer visualization?

See the live pointer controls for the available settings. Adjust the values in your desktop session and use the verification commands to confirm the selected components.

## Installer lifecycle

Run these commands from this checkout. The component IDs printed by discovery
are the same IDs used by the terminal menu and programmatic actions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open component selection on a terminal; use the default/config selection otherwise. |
| `bash install.sh --help` | Show accepted options (`-h` is equivalent). |
| `bash install.sh --list-components` | Print component IDs, labels and defaults. |
| `bash install.sh --default` | Apply default-on components. |
| `bash install.sh --all` | Apply every component. |
| `bash install.sh --select ID,...` | Apply exactly the named components. |
| `bash install.sh --reconfigure ID,...` | Reapply those components through the same install operations. |
| `bash install.sh --uninstall ID,...` | Run the selected removal operations. |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent`. |
| `bash install.sh --export-selection` | Print selection JSON without applying it. |

The shared interface also accepts `--config NAME` (an installation JSON name
or path) and `--auth` (explicit permission for authenticated component actions).
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` are equivalent forms.
Advanced discovery is available through `--list-configurable-components`,
`--list-select-configure-components` and `--list-component-config-values`;
`--configure-component ID` opens an available nested screen. Atomic owners
return empty advanced listings and reject unavailable nested configuration.

Explicit `--select ""` selects no optional components; a defined mandatory core
or installation preflight still runs. `--uninstall ""` is a no-op. Unknown or
duplicate IDs, missing operands and conflicting modes reject before component
installation/removal. Help, discovery, detection and export perform no installation.
Cancelling the component menu performs no install/removal. Configuration screens
may save their own settings when explicitly accepted.

The shared terminal screen uses arrows to move, Space to toggle, Enter to
apply and `q`/Escape to cancel; installed components support `u` for removal.
A right-arrow detail action appears where the owner provides configuration.
Removal-only selections skip core installation.
Removing `outline` disables it in GNOME and retains its files and the saved
pointer preference. Detection reports the disabled outline as absent so it can
be selected again.

The licensed `.installer-support/` package is generated by
`linux_installation_scripts_functions`; `manifest.json` records provenance and
SHA-256 hashes, and `LICENSE.md` retains the MIT grant. It is a shared library
subset, not an application checkout. The default bootstrap requires no private
download or sibling repository. Explicit `ISC_COMPONENT_LIB_DIR` /
`ISC_FUNCTIONS_DIR` overrides remain available for development and the old setup
chain. Regenerate support from its owner rather than editing copies. Bash and
Python 3 are needed for this library; project build/runtime requirements above
still apply.

For example, inspect IDs first, then use the same ID with either interface:

```bash
bash install.sh --list-components
bash install.sh --select outline
bash install.sh --detect
bash install.sh --uninstall outline
```

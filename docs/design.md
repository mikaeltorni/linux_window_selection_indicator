# Linux Window Selection Indicator: how the outline and pointer line work

[Back to the README](../README.md)

## Focused-window outline

A small GNOME Shell extension that draws a 4px teal outline at 60% opacity
around the focused application window. It follows focus, moves, resizes, and
workspace changes on every normal window, including terminals, browsers, and
editors.
The extension does not inspect agent processes, statuses, or terminal classes.

The focused-window outline is stacked immediately above the window in GNOME's
window group. Always on top application popups, including Linux Keyboard Workflows's
notes overlay, and GNOME Shell chrome remain above it.

## Pointer line length and visibility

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

## Pointer tracking and paint timing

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

## Relationship to other mt_stack projects

Agent Command Center can install this component from a sibling checkout. It
continues to decide agent lifecycle colors and renders those in its own Kitty
outlines; this repository owns only the focused-window indication.

The indicator reads GNOME Shell's focused window directly. It does not read or
publish Linux Keyboard Workflows notes, ACC status snapshots, prompts, or agent state,
so the teal focus indicator never appears as content in the Linux Keyboard Workflows
note display. When an ACC terminal is focused, its ACC status outline and this
focus indicator are independent layers.

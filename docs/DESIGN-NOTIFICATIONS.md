# Notifications and the Smooth bar

Design and placement of the notification stack and of the bar layer, at `v0.6.4`. The older design and technical briefs are unchanged.

## Where a notification goes

A notification appears at the **lower right corner of the visible monitor**, as if the Windows taskbar did not exist for it.
The anchor is the physical right lower edge of the monitor: the right edge of `Ctx` is the monitor width, the bottom is its height,
and `NOTICE_MARGIN` (12 units) is the only inset. No number of the placement comes from the Windows taskbar, its height or its work area.

| Token | Value | Where |
|---|---:|---|
| `NOTICE_W` | 352 | `crates/shell/src/layout.rs` |
| `NOTICE_GAP` | 10 | `layout.rs`; between two cards and between a card and Smooth's own bar |
| `NOTICE_MARGIN` | 12 | `layout.rs`; from the physical edge of the monitor |
| `NOTICES` | 5 | `crates/shell/src/state.rs`; the most stacked at once, the oldest make room |
| Card radius | 18 | `views/mod.rs::radius` for `What::Notice` |

Rules, all held by `layout::notices`:

1. The first card sits in the corner. Each next card goes above the previous one by `NOTICE_GAP`. The stack grows up and to the left.
2. Smooth's own bar is the only thing that can push the stack up, and only when it is really at the bottom of that monitor and
   visible: `layout::bar_top` returns its top edge, and the stack clears it by `NOTICE_GAP`. A bar at the top, a hidden bar
   or a bar behind a full-screen window leaves the corner to the cards.
3. A card never leaves the monitor: its width is capped at `ctx.w - 2 * NOTICE_MARGIN`, its height at the screen, and the
   stack stops adding cards when the next one would not fit above `NOTICE_MARGIN`.
4. Two monitors are two contexts, each with its own scale. At 100%, 150% or 200% the same rule holds in interface units,
   so the card is the same physical size relative to the monitor and never crosses the edge.
5. The taskbar's state is not an input anywhere in the layout: showing it, hiding it or swapping its size changes no card position.

`NOTICE_MARGIN` is a design token of Smooth, not a value read from the Windows taskbar.

## Visual states

- A card appears out of the corner it sits in and leaves towards it. No position jumps with the taskbar's state.
- Text is wrapped in the card's column; a long body is capped at `BODY_MAX` (74 units) and ends with an ellipsis, so a card cannot
  grow past the screen. The title is ellipsised by the text engine on one line.
- Only one card of the stack holds a hover or press state; a card's whole face is one button (it opens the sender, the thread or
  the update page) and the close button is a separate spot.
- An update notification carries a primary button ("Update now") and stays on the stack 6 seconds longer.

## The Smooth bar is a layer, not a band

- Smooth registers no app bar: `SHAppBarMessage(ABM_NEW/ABM_SETPOS)` is not called, and the second-copy `--strip` helper is gone
  from the running program. `taskbar::Strip` and `taskbar::place` remain in `crates/platform/src/taskbar.rs` unused by the shell.
- A maximised browser or any ordinary window keeps every pixel down to the physical lower edge of its monitor. There is no black
  strip or placeholder where the Windows taskbar used to be.
- The bar is `WS_EX_TOPMOST` and `WS_EX_NOACTIVATE` (`win::pair`); the input window is a `CreateRoundRectRgn` region built only
  from the visible islands and panels (`overlay::mask`), so clicks outside them are meant to go to the window below. A maximised
  window is an ordinary window and is below the topmost layer; whether it stays there in a live session was not run (see below).
- Each monitor has its own overlay pair; the rule holds separately per monitor and at mixed DPI.
- Restoring the Windows taskbar on exit, on a crash and on an explicit `--restore` is untouched: `taskbar::restore` and the guard
  process work as before. This is about the visible state while Smooth runs.

## Full-screen windows, separately

A window that covers its monitor completely and is not merely maximised (`wins::fullscreen`: no `WS_THICKFRAME`/`WS_CAPTION`
combination of a normal window, not the shell) is treated as full screen, not as an ordinary maximised window:

- `Overlay::keep_off` and `Side::Gone` take the bar and its input thread off that screen; the region is emptied and the show
  window is hidden, so the game or video gets the surface directly.
- With `games.step_aside` and a known game or a running D3D full-screen app, the shell steps aside entirely (`App::game`):
  keys are released, panels are closed.
- Notifications: the stack is drawn on the overlay of that monitor and is hidden with the rest of the layer while a full-screen
  window owns the screen. This scenario is **not** verified in a Windows runtime in this change; see below.

## What was checked, and what was not

Checked here, deterministically:

- `cargo test --workspace` passes, including the new `layout::tests` cases: the corner anchor with and without the taskbar, two
  cards stacked, long text, five cards on five screen sizes, two monitors at different scale, bar at the bottom / at the top /
  hidden.
- Offline renders at `docs/design/renders/notices-*.png`, produced by `smooth --render notices <png> [light] [ru] [bar=bottom|top|hidden]
  [count=1|2] [long] [update] [maximized]` from this revision. They prove composition and paint only.

**Not verified in a Windows runtime by this change:**

- Actual taskbar visibility changes while cards are on screen (the layout has no taskbar input, but no live test was run).
- Real multi-monitor setups with mixed DPI on Windows hardware.
- The bar staying above a maximised browser in a live session, and clicks passing through outside the islands.
- Full-screen window behaviour (video, game) with notifications pending.
- Restore of the Windows taskbar after exit / crash / `--restore` (existing code path).

The renders above are mock-ups and are not a substitute for those runtime checks.

# Smooth design system

The visual and interaction reference for the Smooth liquid-glass shell. Every value here is taken from the
code at `v0.6.2` (`53f0d8e`): the crate that owns it is named next to each token, so a change can be traced
and the doc updated with it. Where the code and this document disagree, the code wins and the doc is a bug.

Scope: the existing interface (bar and islands, pill, Home, Start/search, quick settings, switcher, Settings,
menus, tooltips, notifications). It does not add product features.

Renders used below live in `docs/design/renders/` and were produced with `smooth --render <view> <png> [light] [ru]`
from the release build of this revision. They are demo views: they prove layout and paint, not runtime.

## 1. Design tokens

### 1.1 Geometry (`crates/shell/src/layout.rs`, `views/*.rs`, `views/mod.rs`)

All numbers are interface units (device-independent pixels), scaled by the monitor's DPI at paint time.

| Token | Value | Where | Use |
|---|---:|---|---|
| `MARGIN` | 8 | `layout.rs` | gap from the monitor/work area edge to any island or panel |
| `GAP` | 8 | `layout.rs` | distance between neighbouring islands in the row |
| `STRIP` | `PILL_H + MARGIN*2 - 4` = 58 | `layout.rs` | the strip kept free for the bar, top or bottom |
| `bar::H` | 40 | `views/bar.rs` | ordinary island height |
| `bar::PILL_H` | 46 | `views/bar.rs` | the floating pill height |
| `bar::SLOT` | 42 | `views/bar.rs` | app button slot on the bar |
| `Settings` panel | 880 × 620, shrink to `w-24 / h-90` | `views/settings.rs` | Settings size |
| `Settings` navigation | 216 | `views/settings.rs` | left navigation column |
| `Settings` row radius | 14 (`ROW_RADIUS`) | `views/settings.rs` | card corner |
| `Settings` row padding | 16 (`ROW_PAD`) | `views/settings.rs` | inner horizontal padding |
| `Settings` row height | 50 / 62+, wrap | `views/settings.rs::card` | one line / with description; grows when the description wraps |
| `Files` panel | 1000 × 660 | `views/files.rs` | file manager |
| `System` panel | 920 × 640 | `views/system.rs` | Windows settings |
| `Welcome` | `welcome::SIZE` | `views/welcome.rs` | first-run panel |

Panel position is clamped to the work area `MARGIN .. ctx.h - STRIP` (bottom bar) or `STRIP .. ctx.h - MARGIN`
(top bar); see `layout::clamp_panel` and `layout::settings`.

### 1.2 Radii (`views/mod.rs::radius`)

| Surface | Radius |
|---|---:|
| Island | `min(h/2, 24)` |
| Menu | 18 |
| Carried window preview | 15 |
| Tip | 11 |
| Widget / Weather / Windows preview | 24 |
| Panel (Settings, Files, System, Start, Home, Quick, Switcher, Welcome) | 28 |

### 1.3 Colour (`crates/shapes/src/color.rs::Palette`, `Color`)

A palette is derived from the wallpaper accent and the glass tint strength (0.3–0.95). Both themes keep the
same structure and hierarchy; only lightness changes.

| Token | Dark | Light | Use |
|---|---|---|---|
| `text` | `#f6f6f8` | `#16161a` | primary text and icons |
| `dim` | white 0.66 | black 0.62 | secondary text, inactive labels |
| `faint` | white 0.42 | black 0.44 | captions, row descriptions |
| `line` | white 0.09 | black 0.08 | hairlines and dividers |
| `card` | white 0.065 | white 0.46 | card/row fill on glass |
| `track` | white 0.12 | black 0.08 | sliders, switch track, empty rings |
| `well` | white 0.065 | black 0.055 | input fields and pickers |
| `raised` | white 0.17 | white 0.88 | the chosen item in a well |
| `glow` | white 0.065 | black 0.045 | hover highlight |
| `accent` | wallpaper/Windows accent, contrast ≥ 5.0 on `#131318` | accent darkened toward black to ≥ 4.5 on white | selection, focus ring, primary button |
| `on_accent` | `#101014` or white, whichever contrasts more | white | text on accent |
| `tint` | accent hue, L 0.075 → 0.055, alpha = strength → strength+0.08 | accent hue, L 0.97, alpha body-adjusted | glass tint top → bottom |
| `solid` | accent hue, L 0.09 | accent hue, L 0.95 | opaque fallback when Windows transparency is off |
| `rim` | white 0.16 | white 0.70 | 1px glass edge |
| `good` / `warn` / `bad` | `#4ade80` / `#fbbf24` / `#f87171` | `#16a34a` / `#b45309` / `#dc2626` | status |

Rules kept by the palette code: accent is never used as the only carrier of meaning — selected rows also set
`Role::Radio(true)` and a ring, warnings also change text/icon, privacy and microphone/camera states also use
the glyph and label. `Color::contrast` is the same function tests and `readable()` use.

### 1.4 Surface layers (`crates/compose/src/glass.rs`, `docs/DESIGN.md §Glass`)

Every glass surface is five layers bound to one property set (x, y, width, height, corner radius):
`backdrop` → `tint` → `rim` → `shadow` → `content`.
Backdrop modes: **Live** (host backdrop brush blurs what is behind the window), **Wallpaper** (a blurred
wallpaper picture painted once), **Solid** (used when Windows transparency is off). A nested surface (a menu
over a panel) inserts `Glass::over` between backdrop and tint — never a second translucent layer by itself.

### 1.5 Typography (`crates/compose/src/painter.rs`, view files)

Font: `Segoe UI Variable Text` / `Segoe UI Variable Display` (system), a user font from Settings overrides both.
Icon glyphs: `Segoe Fluent Icons`, fallback `Segoe MDL2 Assets`.

| Role | Size / weight | Example |
|---|---|---|
| Panel title | 20 / 600 | Settings page heading; Welcome headline 24 / 600 |
| App brand | 15 / 600 | Settings navigation header |
| Section title | 12.5 / 600 dim | "Glass", "Movement" |
| Row title | 13.5 / 400 text | card title |
| Row description | 12 / 400 faint (wraps) | card subtitle |
| Button / field / segment | 13 / 400–600 | controls |
| Caption | 11.5–12 / 400 | bar labels, hints |

Rules: single-line text that does not fit is ellipsised by DWrite (`Painter::text`); descriptions that carry
meaning use `Ui::para` (wrap) and their container measures the same width, so nothing is cut
(`views/settings.rs::card`). No view has a fixed width for one language — ru and en renders are checked.

## 2. Components and states

All clickable things are one `Spot` record (`shell/src/ui.rs`): rect, action, alternate (right-click) action,
accessible label, detail, role, glow, value, tip, drag key, take id, press picture. Hit-testing, hover,
keyboard focus and screen-reader names come from that record, so picture and semantics cannot drift apart.

| Component | Default | Hover | Pressed | Focus | Selected / On | Disabled | Loading / Error |
|---|---|---|---|---|---|---|---|
| Bar island | glass, glyph + optional label | lift + slight grow under pointer, `glow` | squeeze (`feedback` spring) | focus ring on spot | — | hidden when the island is switched off | amber/red glyph, pill toast |
| App icon | icon, optional running dot | magnify + glide | press squash, hop on launch | ring | active window underline | — | — |
| Pill | compact glyph/status | text tint | press | ring | — | — | status colour + icon |
| Home panel | grows from pill | rows highlight | press | ring on row | tab underline | muted rows | — |
| Start / search | input with caret, results list | row `glow` | press | caret + focus ring; arrows/Tab order | selected row ring | dimmed action | "Reading the folder…" |
| Quick settings | tile grid | tile glow | press | ring | on = accent fill + check glyph | unavailable tiles dim | error text in tile |
| Switcher | grid of live previews | pointer selection after cursor moves | press | keyboard selection ring | selected tile has ring + caption | — | window gone → tile drops |
| Settings row | `card` fill, title + description, control on the right | row glow on control | press on control | ring on control | segment accent; switch accent | off switch is track only | update dot on About |
| Toggle | track + thumb | glow | press | ring | on: accent track | track only | — |
| Slider | track + filled part + thumb | glow | thumb follows pointer (`Grab::Slide`) | ring; arrows | filled accent | — | — |
| Segmented pick | pill segments in `well` | glow per segment | press | ring on segment; `detail` = row title | chosen segment `raised` + 600 | — | — |
| Button | `Kind::Normal` track / `Primary` accent / `Quiet` transparent | glow | press | ring | — | — | — |
| Field | `well`, caret, placeholder hint | — | caret placement | caret + ring | — | — | — |
| Menu | `Glass::over`, 18 radius | row glow | press | arrows / Esc | chosen row | — | — |
| Tooltip | 11 radius, single line, ≤420 wide | — | — | — | — | — | — |
| Settings header grip | title area, `Spot` with `drag` = `panel:` | pointer: move | grabbing | ring | — | close button is a separate spot | — |

Settings header: the title strip beside the close button is the drag handle (`Spot.drag = "panel:"`).
Close is its own spot and never starts a drag. Sliders, fields, buttons and the scrolled body are in the
body slot; the header spot covers only the title strip, so drag does not compete with them.

### 2.1 Settings drag states

| State | Behaviour |
|---|---|
| Default | centred on the screen, clamped clear of the bar (`layout::settings`) |
| Press + move > 3 units | `Grab::Panel { x, y, home }`, panel follows pointer keeping the grabbed point |
| Dragging | clamped to `MARGIN .. w-MARGIN`, `top .. h-STRIP` or `STRIP .. h-MARGIN`; position stored per monitor in `State::panel_pos` as offset from the centred position |
| Release | panel stays where it is; `Overlay::refresh()` and page changes read `State::panel_pos`, so it does not jump back |
| Escape during drag | `home` restored, grab released, panel stays open |
| Lost capture | grab dropped; panel stays at the last clamped position |
| Reopen / page change | same position on the same monitor |
| Monitor change | position is keyed by monitor id; another monitor starts from its own clamped centre |
| Close while dragging | `App::close` drops `Grab::Panel` and releases capture |

## 3. Motion (`crates/motion/src/lib.rs`)

All movement is defined once in `Motion`; views never invent springs or durations. The compositor animates
the visuals; Smooth only sets end values.

| Token | Spring (omega, zeta) | Use |
|---|---|---|
| `panel()` | 15, 0.78 | pill growing into a panel, island opening |
| `retreat()` | 19, 1.0 | shrinking back (never overshoots) |
| `follow()` | 22, 0.82 | selection ring, dragged items, icon magnification |
| `content_in` / `content_out` | 150 ms / 80 ms | view cross-fade |
| `popover` | 140 ms | popover appear |
| `emerge(near)` | 23+4·near, 0.78−0.24·near | bar coming over the screen edge |
| `sink()` | 24, 1.0 | bar going back |
| `bounce()` | 25, 0.42 | small release / appear |
| `swing()` | 13, 0.5 | what hangs on the pointer |
| `hop()` | 520 ms | icon hop on launch |
| `bloom()` | 420 ms | click light |
| `flight()` | 560 ms | screenshot flight to the pill |
| `feedback()` | 32, 1.0 | hover / press of drawn controls |

Speed scales omega and frequencies: Relaxed 0.72, Normal 1.0, Snappy 1.4. Style Calm sets zeta = 1.0
(no overshoot) and drops hop and flight. Reduced motion (Windows "Animation effects" off) makes every spring
`None` and every duration zero: values jump, and the short fades that remain are the only feedback —
reduced motion never becomes no feedback at all.

Interruption: `Spring::go` keeps the exact position and velocity of the running model, so the next spring
starts from where the element is now. Dragged window previews follow the pointer directly; the landing
outline shows the target and Escape cancels (`Grab::Window`, `App::haul`). Dragged Settings follows the
pointer directly (no spring) so it does not lag or stick.

Idle: no frames are scheduled. Polling is limited to what is on screen: keyboard layout only while the
status island or the Windows language page is shown (`App::wants_layout`), window colouring only while a bar
is visible (`App::bar_visible`), stats only while a measured widget or island is visible.

## 4. Renders (dark / light)

Produced with the release binary of `v0.6.2`:

| View | Dark | Light |
|---|---|---|
| bar | `docs/design/renders/bar.png` | `docs/design/renders/bar-light.png` |
| home | `docs/design/renders/home.png` | `docs/design/renders/home-light.png` |
| start | `docs/design/renders/start.png` | `docs/design/renders/start-light.png` |
| search | `docs/design/renders/search.png` | `docs/design/renders/search-light.png` |
| quick | `docs/design/renders/quick.png` | `docs/design/renders/quick-light.png` |
| settings-look | `docs/design/renders/settings-look.png` | `docs/design/renders/settings-look-light.png` |
| settings-general | `docs/design/renders/settings-general.png` | `docs/design/renders/settings-general-light.png` |
| switcher | `docs/design/renders/switcher.png` | `docs/design/renders/switcher-light.png` |
| settings-look (ru) | `docs/design/renders/settings-look-ru.png` | — |
| settings-general (ru) | `docs/design/renders/settings-general-ru.png` | — |
| bar (ru) | `docs/design/renders/bar-ru.png` | — |

How to reproduce: `target\fast\smooth.exe --render <view> <file.png> [light] [ru] [scale=1.5]`.
These are demo renders, not Windows runtime validation.

## 5. Layout checks

Covered by unit tests (`crates/shell/src/layout.rs`): `settings_panel_drags_and_stays_on_screen` (centre,
drag offset kept, clamped at right/top/left/bottom, top vs bottom bar, other monitor, small screen),
`panels_and_menus_stay_on_the_screen`, `popovers_clear_the_bar_on_both_edges`,
`neighbours_make_room_for_an_open_panel`, `a_full_bar_gives_up_widgets_before_apps`,
`start_and_search_share_an_anchor`. Top and bottom bar are also covered by the clamping test.

Verified with renders (ru and en, dark and light): Settings descriptions wrap instead of ellipsis
(`settings-look-ru.png`, the "Background" row). Not covered by renders: 125%/150%/200% DPI, two monitors,
real compositor alignment during animation — they need the manual `--try` run below.

## 6. Accessibility checklist

- [x] Every control is a `Spot` with `label` (name for screen readers) and `role` (Button, Toggle, Radio,
      Slider, Field); `uia.rs` publishes name, role, value, detail from the same record.
- [x] Keyboard: Tab/Shift+Tab and arrows move focus in the same order as spots (`Page::order`), Escape
      closes or returns focus, Enter activates; `detail` disambiguates segments in a row.
- [x] Visible focus ring (`ui.out.ring`), drawn from the same rect as the hover glow.
- [x] Selected state is not colour alone (ring + `Role::Radio(true)` + weight); warnings use glyph/text.
- [x] Reduced motion keeps short fades (see §3).
- [x] Long strings: descriptions wrap; ru renders checked for Settings and bar.
- [ ] DPI and multi-monitor visual check: manual `--try` (unit tests cover the arithmetic, not the compositor).
- [ ] Screen-reader pass over the live app: not run.

## 7. Not verified in this revision

- Settings drag under a real pointer, release, lost capture, Escape, reopen, page change, two monitors,
  mixed DPI: covered by unit tests and by code paths in `input.rs::drag_panel` / `layout::settings`,
  not by a manual `--try` session.
- Live / wallpaper / solid backdrop switching, alignment during spring animation, readability on a light and
  a dark wallpaper: not measured in this revision; renders only show the demo backdrop.
- Top/bottom bar, multi-monitor and long-text behaviour in the real compositor: not run.
- Taskbar restore after crash, `taskkill /F`, Explorer restart, `smooth --restore`: not run in this revision.
- Idle CPU/RAM: measured on the `--try` build at this revision: working set ≈ 75 MB, private ≈ 27 MB, idle
  CPU 31–62 ms per 20 s (same range as 0.6.1). No frame pumping observed; polling gates are in §3.

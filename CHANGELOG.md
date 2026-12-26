# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Smooth: what they will notice, in plain words.

## 0.6.4

### New

- Notifications appear in the lower right corner of the monitor, stacked from its physical edge, as if the Windows taskbar did not exist for them: hiding, showing or resizing the taskbar changes nothing. Smooth's own bar pushes the stack up only when it really stands at the bottom of that screen.
- Several notifications stack at once (up to five), newest in the corner, older ones above it; long text is capped with an ellipsis and never leaves the screen.
- A notification about a new version carries an "Update now" button; a click on any card opens its sender, the T3 Code thread or the update page.

### Changed

- The bar is a floating layer, not a reserved band: Smooth registers no app bar, so a maximised browser or other ordinary window keeps the full height of the monitor down to its physical lower edge and no black strip is left where the Windows taskbar used to be.
- The "Keep space for the bar" setting is gone with its config key; older config files load unchanged.
- Settings, Notifications: "Show in the corner" instead of "Show in the pill".

### Fixed

- Notification cards are placed from the monitor's own corner with its own DPI, so two monitors at different scale do not shift them.

## 0.6.3

### New

- A design system for Smooth: tokens, component states, motion and accessibility, with dark and light renders of the main views, in docs/DESIGN-SYSTEM.md.

### Fixed

- Descriptions in Settings wrap onto a second line instead of being cut off, so long Russian and English texts are shown in full.

## 0.6.2

### New

- The Settings panel can be dragged by its title to wherever it suits: it stays there between redraws and page changes, never leaves the screen or goes under the bar, and Escape during a drag puts it back.

### Changed

- Polish is gone from the interface: English and Russian only. A config saved with language = "pl" falls back to Automatic and keeps every other setting.

### Fixed

- Dates are read strictly: 2026-01-01junk and other trailing text is no longer taken as a date.
- A broken or extreme repeat rule in a calendar (huge INTERVAL, COUNT or UNTIL) no longer crashes the shell or runs on without a bound.
- The taskbar marker is kept until the taskbar is actually back, so a slow Explorer or a crash cannot leave the taskbar hidden.
- Clipboard text and pictures are size-checked before anything is copied, so a huge block cannot make Smooth allocate without limit.
- Keyboard layout and window colouring are only polled while they are on screen.

## 0.6.1

### New

- Files can be dragged from the Files panel into other programs, and files dropped onto the window land in the open folder.
- A Control Panel page in Windows settings, with classic categories that open the matching Smooth page or Windows settings.

## 0.6.0

### New

- A file manager inside Smooth, in the style of liquid glass: navigation, breadcrumbs, back and forward, quick access, drives, search, sorting, list and grid views, copy, move, rename, delete to the Recycle Bin, new folders, and file properties.
- Windows settings inside Smooth: categories, search, real switches for dark mode, transparency, animations, hidden and system files, extensions, mouse and keyboard speeds. Changes apply to Windows at once.
- Folders can be opened from Smooth instead of Explorer: search and the Start menu open them in the Files panel. Windows settings buttons in Start, Quick settings and Home open the new panel.

### Changed

- The shell uses the MSVC toolchain for building; the GNU toolchain is not used.

## 0.5.5

### New

- Other windows are coloured the way Smooth is: title bars, borders and text of every open window take the colours of the current theme. Explorer and Settings switch to dark or light together with Smooth. The switch is in Settings, Appearance, "Colour all windows"; when Smooth quits, the previous look of Windows comes back.

## 0.5.4

### New

- A tray panel on the left of the clock. Drag any tray icon onto it from the list of tray icons or from the background icons, and it stays on the bar. Right-click a docked icon and choose "Remove from the panel" to take it out.

## 0.5.3

### Fixed

- The mark next to the clock shows the keyboard layout in use (РУС / ENG / POL and others installed in Windows), not the language of the interface. A click changes to the next layout; pointing at it lists the layouts installed in Windows.

## 0.5.2

### New

- The bar shows the language it speaks, РУС / POL / ENG, next to the clock in the style of Windows. A click opens the language setting.

## 0.5.1

### New

- The interface speaks Russian. Choose "Русский" under Settings → General → Language, or let it follow Windows.
- Dates, plurals, numbers and quick adding work in Russian too: "Стоматолог завтра в 15:30", "1 ч 30 мин".
- Updates come from this fork's own releases.

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.

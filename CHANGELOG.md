# Changelog

## 0.5.0 (2026-12-12)

Nirufont via NIRUKIT 0.11.0; old fonts remain the fallback. The text is
drawn in Nirufont Mono (NIRUKIT's font pattern: Nirufont Mono,
JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono) when Nirufont
is installed; without it the app looks as before. A `font_path` the user
set still wins.

- The music mark in the footer is the Nirufont music note icon, else the
  old note.

## 0.4.0 (2026-12-07)

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`); needs NIRUKIT 0.6.0.

- `?` and `F1` open the suite's help overlay with every key, drawn from the
  same key table the keys are read from. In the search field `?` types and
  `F1` shows the keys. `Esc`, `?`, `F1`, `q` or a click outside closes the
  overlay; the footer says `? keys`.
- `Ctrl+Q` and `Ctrl+W` quit (new; `Esc` still closes the window when
  nothing else is open).
- All earlier keys keep working with the same modifiers as before (as
  hidden entries of the key table): `Shift+Enter` the other launcher,
  Shift with the arrows, `Esc` and `F5` as without, Ctrl+F with Shift or
  Alt, any modifier with the page keys, Home and End, and in Music with Up
  and Down.
- HiDPI: text, the margins, the details pane, the grid and the logo follow
  the suite's scale (`NIRU_UI_SCALE`, `ui_scale` in
  `~/.config/niruwm/appearance.toml`, else `Xft.dpi`); at scale 1 nothing
  changes.
- An error saving the favourites reads "Could not save the favourites:
  REASON".

## 0.3.3 (2026-12-07)

- Built on NIRUKIT 0.5.0 (was 0.3.0), the shared toolkit of the NIRUX GUI
  apps. Same look and behaviour.
- The `VERSION` file in the source tree states the crate version again.

## 0.3.2 (2026-12-06)

- The installer fetches the matching prebuilt binary again: 0.3.1 still
  pointed at 0.3.0, so updated hosts kept the old version. A test now
  checks that the installer and the crate version agree.

## 0.3.1 (2026-12-06)

- The window toolkit and its widgets come from NIRUKIT 0.3.0, the crate
  shared by the NIRUX GUI apps, instead of a copy of their own. The window
  looks the same (golden images of every view in three themes); copy and
  paste work as before.
- The frame is painted tile by tile into shared memory instead of through
  a framebuffer of the whole window.
- The end-to-end test no longer depends on a NIRUSID installed for the
  user running it.

## 0.3.0 (2026-11-25)

- ROMs are found in your folders, not only in RetroArch playlists:
  `~/Games/roms`, `~/Games/ROMs`, `~/ROMs`, `~/roms`, system folders in
  `~/Games`, RetroArch's file browser folder, the playlist folders and
  `[roms] dirs`. Recursive (6 levels), case-insensitive, BIOS and save
  folders skipped. Playlist entries and scanned files are merged.
- System detection by extension and folder name (archives and disc images
  take the folder's system; a loose .zip is read for the files inside), for
  16 systems from NES to PlayStation, C64 and Amiga.
- Each system is matched to an installed libretro core (user, system and
  Flatpak folders), with `[cores]` preferences; `retroarch -L CORE ROM` or the
  Flatpak. Games without a core are greyed out with what to install.
  `[emulators] c64 = "x64sc"` starts C64 games in VICE; Shift+Enter uses
  RetroArch. `nirugame --cores` prints the mapping.
- Tabs for Favourites, Recent and every system with its count; search counts
  per tab. RetroArch box art (Named_Boxarts, RetroArch's file name rules),
  loaded lazily on a thread and cached; pixel-style system badges otherwise.
- New look: pixel headings and badges, list or grid (`G`), a details pane
  (system, file, size, core, play count, last played), favourites (`F`),
  `/` to search, Home/End, double-click to launch.
- The ROM index is cached in `~/.cache/nirugame/roms.json` and checked by
  folder times, so a start shows the library at once; only visible rows are
  built, so 3000 games scroll at under 3 ms per key press (16 ms in 0.2.0).
- Music: **Open in NIRUSID** (`N`) hands a track to NIRUSID, the suite's full
  SID player, when `nirusid` is installed; otherwise as before. Up/Down and
  Enter choose and play a track.
- Saving the music track keeps the rest of `config.toml`.
- Typing no longer starts a search by itself: letters are commands now
  (`F`, `G`); use `/` or Ctrl+F.
- `tests/xvfb.sh` covers ROMs, cores, VICE, box art, favourites and NIRUSID
  with stand-in programs; `tests/bench.sh` measures 3000 fake ROMs.

## 0.2.0 (2026-11-22)

- The window is drawn with x11rb and a small software canvas (the NIRUFM
  toolkit) instead of egui and OpenGL: first frame in about 20 ms instead of
  about 80 ms, 8 MB of memory instead of about 115 MB, no CPU while idle.
- The release binary is static (musl); no OpenGL or GUI libraries needed.
- Same views, search, launch, SID music and keys. New: Shift+Tab, Page
  Up/Down, Ctrl+F, F5 rescan, type anywhere to search, click a row to
  select it. The libraries are read on a thread while the window opens.
- The theme follows `_NIRUWM_THEME` on the root window and reloads through
  inotify instead of polling the configuration every 2 seconds.
- `tests/xvfb.sh`: end-to-end test with a fake Steam library, `steam` and
  `sidplayfp`.

## 0.1.4

- Do not list the launcher itself as a game.

# Kittix 0.7.1 for Windows x64

[Source tag](https://github.com/usefayman/Kittix/tree/v0.7.1) · [Player guide](GUIDE.md)

The Windows packages are unsigned and remain in draft. The source tag is public.

## Installation
Extract the entire portable ZIP or run Setup. Both include libVLC, FFmpeg and FFprobe. Setup creates a Start menu shortcut, offers desktop and file registration options, and registers an uninstaller in Installed apps. Confirm defaults in Windows Settings. Setup refuses to overwrite an existing copy.

## New in 0.7.1

Kittix has a new name across the player, Setup, shortcuts, file associations and export folders. It uses its own settings directory. Previous installations and their preferences are left in place.

## New in 0.7.0

- Black video host and synchronized window updates during resize, maximize and restore.
- Centered title, seven menus, audio devices, media information and larger dialogs.
- Eleven transport styles, themed cat artwork and separate audio and video file icons.
- First-run setup with control alignment, optional button sounds and fullscreen preferences.

## New in 0.6.0
- Ctrl+F opens Kittix Search and Ctrl+E opens Kittix Clips. Search, copy and clip matching dialogue or export a recent scene directly.
- F8 opens Tape Collection with local covers, custom collections and season browsing. F9 adds dual text tracks, sentence controls and vocabulary notes.
- F10 opens Quick tools for replay, saved scenes, night audio, resume and finish time. Hold Space for 2x speed and use Ctrl+Z to undo a seek.
- MP4 size limits, optional captions, themed borders, center crops and animated WebP are available in Kittix Clips.

Included from 0.5.1
- Honeycomb, Fern Hollow, Cherry Pop and Star Atlas add four original icon sets, new seek handles and matching CRT colors. Open Settings > Themes to preview them.

Included from 0.5.0
- Fullscreen playback uses the whole display. The floating controls and cursor hide together after 2.2 seconds.
- Quick Edit now fills the window with a dedicated preview, transport and two timeline tracks. F7 switches between the editor and player.
- Settings > Themes adds Neon Arcade, Tidal Pool and Campfire with original transport icons and seek handles.

Included from 0.4.0
- F6 adds live MP4 recording, source PNG capture, bidirectional frame stepping and A-B controls.
- F7 adds non-destructive Quick Edit with multiple files, trimming, splitting, reordering, undo, timed captions and cancellable MP4/GIF export.
- Edits last for the session. Capture and export use the first source audio and video streams. Read README.md for output sizes, controls and preview limitations.

Included from 0.3.0
- Save and restore a mixtape in Queue with Ctrl+S and Ctrl+R. Missing files are skipped.
- Search the tape shelf with Ctrl+F. Pin favorites with Space. Cassette labels show saved progress.
- Stop after the current file, even when repeat is enabled.
- Staged settings writes and installer extraction, Windows version metadata and wider Open With support.

Included from 0.2.0
- Chapter navigation, hover thumbnails, stepping, A-B looping, picture and synchronization controls.
- Mini player, screenshot capture, subtitle styling and optional episode intermissions.
- Recent tapes, episode grouping, per-file track choices, a sleep timer, media keys, letter-key customization and four palettes.

## Distribution review

The candidate includes VLC 3.0.24 libraries and plugins, plus Gyan’s FFmpeg 9.0.2 full build and FFprobe. It contains VLC COPYING, AUTHORS and THANKS files and the FFmpeg license and build README.

Before publishing binaries, verify the [VLC source](https://download.videolan.org/pub/videolan/vlc/3.0.24/) and [FFmpeg revision](https://github.com/FFmpeg/FFmpeg/commit/946fcce07b6dcd0331c8cc609192aeff5e1924f8) against the actual builds. Account for plugins, statically linked libraries, patches, build scripts and dependency notices. Provide the corresponding source and notices alongside the downloads. The upstream links alone do not establish coverage.

Check clean installation and removal on Windows and visually inspect GPU playback during resizing, maximizing and restoring. Verify each download against `SHA256SUMS.txt`.

## Uninstall

Close the player first. For Setup installations use Windows Settings > Apps > Installed apps > Kittix > Uninstall. Portable copies can be removed by deleting their extracted directory. Choose a replacement default before removing a registered portable copy. Settings and history remain in %LOCALAPPDATA%\Kittix.

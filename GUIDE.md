# Kittix 0.7.6 player guide

A Windows x64 local player written in Rust with a compact pixel interface and a 52-pixel playback strip.

![Kittix home screen](preview.png)

## Run

Run Setup and choose your shortcuts and registration preferences, or extract the portable ZIP and start Kittix.exe. Setup installs for your account in `%LOCALAPPDATA%\Programs\Kittix`. It stops if the destination exists. Close the player and uninstall an older Kittix installation before installing again.

Kittix uses [VLC 3 x64](https://www.videolan.org/vlc/download-windows.html) from `C:\Program Files\VideoLAN\VLC`, a `vlc` folder beside the player, or the folder set in `KITTIX_VLC`. For export, capture, previews and dialogue search, use [FFmpeg and FFprobe](https://ffmpeg.org/download.html) together beside the player or in your user WinGet Links directory.

Setup reuses recognized tools and fetches missing VLC 3 playback files directly from VideoLAN. Portable users can select Download VLC at first launch. No administrator access is required. A network connection is needed for missing components. Kittix uses Windows System32 curl and checks the byte count and SHA-256 digest of every download.

### Updates

Version 0.7.4 introduces in-app updates. Upgrade older versions manually once. For an installed copy, close the player, uninstall the old version and keep existing components. For portable copies, extract the new ZIP to a writable folder.

Kittix checks the latest stable release of [usefayman/Kittix](https://github.com/usefayman/Kittix/releases) at startup. The check contacts GitHub without sending your media, history or file paths. **Help → Check for updates** lets you check manually, disable startup checks or enable automatic downloads. Downloads stay in memory until you restart or quit. Only select **Restart and update** after saving your work. Close Quick Edit and finish any exports, recordings or component changes first. Close other Kittix instances too.

The updater selects the matching Windows package, checks its size and GitHub SHA-256 digest before reading it, and replaces the player and dependency notices in place. Installed copies also update their uninstaller. Existing preferences, shortcuts, file associations and optional tools stay in place. Screenshots and bundled guides can remain from the original package. Keep the file name Kittix.exe and use a writable directory. If the download fails, check your connection and try again.

**Help → What's new** reopens the release summary. When you launch a file directly, Kittix waits for a launch without media before showing the automatic summary.

### Default player

1. Choose **Choose default video and audio formats** at the end of Setup, from **Help → Welcome** or **Tools → Preferences**. Keep a portable copy in a permanent folder first.
2. Pick **Common video** (MP4, MKV, AVI, MOV, WebM) or **Common audio** (MP3, WAV, FLAC, AAC). Each button replaces the selection in its own group. Choose **All video** or **All audio** for the whole group, or check individual extensions.
3. Gold checks show your selection. Green **Default** marks formats Windows already opens with this copy. Kittix skips them automatically. **Clear selection** clears pending checks only.
4. Choose **Open Windows Default apps** and confirm Kittix for the selected file types. If Windows opens the general page, search for Kittix. Windows may ask for each extension separately.
5. Return to the picker to refresh the count automatically, or use **Check defaults**.

To play a file without changing its default app, turn on **Play with Kittix in the File Explorer menu** in the same window. The switch takes effect immediately for all supported types. Right-click a file and select **Play with Kittix**. On Windows 11, look under **Show more options**. Turn the switch off before moving a portable copy.

| Group | Registered extensions |
| --- | --- |
| Video | MP4, M4V, MKV, AVI, MOV, WMV, WebM, MPEG, MPG, TS, M2TS, FLV, OGV, MTS, VOB, 3GP |
| Audio | MP3, FLAC, WAV, AAC, M4A, OGG, Opus, WMA, AIF, AIFF, MKA, OGA, AC3, ALAC |

Registration alone leaves existing defaults unchanged. You can switch back anytime under [Windows Default apps](https://support.microsoft.com/en-us/windows/change-default-apps-in-windows-e5d82cad-17d1-c53b-3505-f10a32e1894d).

### Optional Features / Add-ons

All 11 themes and their transport icons come with the player. Setup preselects the desktop shortcut, file registration, **Play with Kittix** in File Explorer and Media Tools. Clear **Media Tools** to skip downloading FFmpeg and FFprobe from Gyan’s Essentials build. To install later, press comma, select Optional Features / Add-ons and choose Media Tools. The progress bar tracks the download and extraction. Quick Edit, recording and dialogue search offer the same installation prompt on first use.

Kittix stores downloads in `%LOCALAPPDATA%\Kittix\components`. Close the editor and finish recording before removing Media Tools. External tools are never removed. The uninstaller asks whether to keep downloaded components for portable copies. Settings and media remain in place.

## Watch

Click Media once and move the pointer across Playback, Audio or any other menu heading. Pause over an arrow for about a third of a second to expand it. Press Esc to dismiss.

Click the cat or drop a file, group of files or folder. Use the top-left menu, right click or the three dots to open Playback. Drag the title bar to move, double-click to maximize or restore, drag an edge to resize. Double-click the video or press F11 for fullscreen. The floating menu, controls and cursor disappear after 2.2 seconds of inactivity. Move the mouse to bring them back. Playback keeps the full monitor area and preserves the source aspect ratio. Menus and active drags keep controls visible.

Open folder and choose Play this folder for natural sorting without scanning subdirectories. Opening a single episode such as Show.S01E03.mkv or Show 1x03.mp4 groups matching siblings from the same season. Turn this off in Settings. Opening replaces the queue. Ctrl+L appends files. In the queue, use Ctrl+Up/Down to move an entry or Delete to remove it from the queue only. Removing the current entry stops playback.

In Queue (L), Ctrl+S saves one mixtape with the current order and selected file. Ctrl+R restores it and starts playback, skipping missing files. Replacing the tape asks for confirmation. Saving requires history to be enabled. The mixtape stores paths only and keeps duplicate entries.

In the file browser, click a folder to enter it. Backspace goes up. Space or Ctrl-click marks files for multiple selection. Enter opens them. In the browser, queue or tape shelf, Ctrl+F finds text in filenames and F3 jumps to the next match. Esc leaves search, then dismisses the panel. Use the mouse wheel, arrow keys, Home, End and Page Up/Down to navigate long menus.

## Quick tools

Open F10 for Quick tools. These features leave the normal playback strip unchanged.

| Shortcut | Action |
| --- | --- |
| Ctrl+F | Kittix Search during playback |
| Ctrl+E | Kittix Clips |
| Ctrl+Shift+S | Save the last 30 seconds, or the replay length set in Kittix Clips |
| Ctrl+D | Replay eight seconds with temporary subtitles when available |
| Ctrl+C | Copy the current line from the primary text track |
| Ctrl+B / Ctrl+M | Bookmark the current scene / open saved scenes and vocabulary |
| Ctrl+G | Save the current subtitle line with an optional note |
| Ctrl+Z | Undo a seek in playback, or undo a timeline edit in Quick Edit |
| Hold Space | Play at 2x until released. Tap to pause |
| F8 / F9 / F10 | Tape Collection / Study subtitles / Quick tools |

Click the timestamp to switch between elapsed time and the estimated local finish time. F10 also toggles Night audio, which reloads the file with VLC compression to reduce loud peaks. Smart resume starts five seconds before the remembered position. Turn this off in Quick tools for exact resume.

### Kittix Search and Study subtitles

Open a video and press Ctrl+F. Start typing to filter dialogue. Use the arrow keys to preview matches, Enter to jump, Ctrl+C to copy, or Ctrl+E to open a matching scene in Quick Edit with half a second of context on each side. Within the queue and file browser, Ctrl+F still finds filenames.

Press F9 and enable Study overlay. Select a primary text track and optionally a secondary track. The primary defaults to the first discovered text track, which may differ from VLC's selection. Each language has separate size, position and color controls. F9 also offers automatic pause after each primary line. During playback, Alt+Left goes to the previous line, Alt+Down repeats the current line and Alt+Right skips forward. Disable Study overlay to restore VLC's subtitle track.

Kittix reads embedded text and matching sidecar files locally on first use. Indexing a long movie can take time. Image-based subtitles and audio transcription are unsupported. Loading a subtitle manually through CC gives it priority. Bookmarks use the format Name | note. Ctrl+G prefills the current line so you can append a translation. Ctrl+M lists saved moments, with Enter to revisit and Delete to forget.

### Kittix Clips

![Kittix Clips](kittix-clips.png)

Ctrl+E opens the clip options. Choose a 10, 30 or 60 second replay length. Save directly to MP4 or choose Edit last segment to trim in Quick Edit. Enable dialogue before making the clip to include the primary text track. Select an original, landscape, square or vertical center crop and an optional frame in your current theme. These output options apply to subsequent exports in this session. Cropping and borders are applied at export.

Choose an MP4 size preset or enter a custom whole number of MB. The encoder budgets audio and video bitrate and checks the final file. If a selection cannot fit, shorten it or raise the limit. Quick Edit exports MP4 or GIF. Open Kittix Clips with a timeline to export animated WebP. After a successful export, reopen Kittix Clips to copy the file to the Windows clipboard or watch it. Copying does not upload the file.

### Tape Collection

![Tape Collection with synthetic video samples](collection.png)

Press F8 to see recent and queued files, added tapes and saved scenes. Add a single file or a folder. Browse groups matching episodes by season and includes Favorites, Continue, Watched and Unwatched filters. Random picks from the current view. Covers load from local video frames in the background.

Select a card and press Space or click its three dots to pin, change watched status, choose a custom collection or jump to a saved scene. An empty collection name clears that assignment. Removing an added tape leaves its source file untouched. It may still appear in history, a group, saved moments or the current queue. R opens the compact shelf.

## Default controls

| Key | Action |
| --- | --- |
| Ctrl+O / Ctrl+Shift+O | Open file / folder |
| Space / S | Play or pause / stop |
| Left / Right | Seek five seconds, or thirty with Shift |
| Home | Restart from zero |
| Up / Down / M | Volume / mute |
| N / P | Next / previous episode |
| L / Ctrl+L | Queue / add files |
| R | Tape shelf and recent files |
| F or F11 / Esc | Toggle fullscreen / exit |
| C / Page Up / Page Down | Chapters / previous chapter / next chapter |
| T | Playback tools, video, sound and sleep timer |
| Period | Pause and step forward a frame |
| B | Mark start, mark end at least 300 ms later, then clear the loop |
| V / A | Subtitle / audio tracks |
| G / H | Subtitles 100 ms earlier / later |
| J / K | Audio 50 ms earlier / later |
| [ / ] / Backspace | Decrease / increase / reset playback speed |
| X | Save a PNG in Pictures\Kittix |
| Y | Toggle always on top |
| I | Mini video or compact audio player. Drag to move. I or Esc restores it |
| Comma / F1 | Settings / shortcuts |

Hover over the seek bar for a timestamp and a preview after a short pause. Click or drag to seek. Right-drag horizontally and release to seek, vertically to change volume. Media keys work when Windows routes them to Kittix. Settings > Letter keys lets you swap A-Z shortcuts.

## Advanced controls and Quick Edit

Use F6 for the optional Advanced Controls row in the player. F7 switches to a dedicated editor with its own transport, video track and text track. Both are also available from Playback. In the editor, F6 returns to the player and toggles the advanced row.

![Quick Edit workspace](editor.png)

### F6 / Advanced controls

- Rec (Ctrl+R outside Queue) starts recording a local video at 1x. Press again to finish the MP4 in Videos\Kittix. Pause, seek, switching files, changing speed or starting a loop ends recording. FFmpeg reads the source in real time using the first video and audio streams. Playback effects and subtitles are excluded. For precise endpoints use Quick Edit.
- PNG (X) decodes a source frame directly into Pictures\Kittix. It uses the playback timestamp and keeps encoded dimensions, independent of window size, playback rotation, subtitles and zoom. For best precision pause and step first.
- Prev (Shift+comma) and Next (period) use neighboring frame timestamps. Set A, then Set B at least 300 ms later, then Off. B cycles the same controls.

### F7 / Quick Edit

1. Open a video and press F7 to pause and start a sequence. Use Add clips (Import in a narrow window) or drop files anywhere in the editor to append. Select Back to player, press F7 or press Esc to return without losing your sequence during this session. Clear all starts over, and Undo or Ctrl+Z restores up to 40 edits.
2. Click a clip to select and seek. Drag along the ruler to scrub. Left and Right move 100 ms, or one second with Shift. Split (Ctrl+K) cuts at the playhead. In keeps the part after the playhead, Out keeps the part before. Leave at least 100 ms on each side. Drag clips onto one another to reorder. Del removes the selected clip or caption.
3. Click the clip lane, choose Text, type up to 60 characters and press Enter. Drag the caption body to move it or the gold ends to trim. Click an existing caption and choose Text to edit it. Plain / Pixel switches styles for supported glyphs. Caption times belong to the sequence and stay at their timeline positions when you reorder clips. Shortening the sequence clips captions at the new end.
4. Space previews the cuts in VLC. Previewed sources join the playback queue. Switching files may briefly pause the preview. Caption previews approximate the output. Overlapping captions share a position, so keep them apart.
5. Select MP4 or GIF. A background job renders a copy of the edit list to Videos\Kittix. Cancel discards unfinished output. Closing the app lets an active export finish. Original files are never edited. Save the result before quitting, as the timeline itself is session-only.

Up to 48 segments. The first clip sets the canvas. Other aspect ratios are padded. MP4 uses H.264 at 30 fps, up to 1920 pixels on the long edge, with stereo AAC from the first audio stream or silence. GIF is silent at 12 fps, up to 640 pixels. Stick to short selections for GIFs. Both exports use the first video stream, with captions rendered into the image.

## Picture and sound

T > Video and sound cycles aspect ratio, crop, clockwise rotation, zoom and audio timing. Zoom uses source dimensions. Rotation reloads the file at the current position and uses software decoding. Other playback keeps VLC's automatic acceleration.

Load SRT, ASS, SSA, VTT and SUB files from CC, or drop them during playback. Kittix looks for matching names in the video's folder, Subs and Subtitles, including language suffixes. VLC also discovers tracks independently. CC > Subtitle style changes typeface, relative size, color and bottom margin. Select Apply and reload to use them now. Embedded styling and image subtitles may override these preferences.

## Personalization and data

Settings > Themes previews four core styles and seven additional styles when installed. Honeycomb pairs hexagonal controls with amber and plum. Fern Hollow uses leaf shapes and forest greens. Cherry Pop uses heart motifs and candy pink. Star Atlas uses four-point stars and icy blue on indigo. Neon Arcade uses neon outlines and a diamond handle, Tidal Pool has rounded buttons and a pearl, and Campfire has stepped chevrons and a flame. Midnight has the original beveled buttons. Matcha has leaf shapes, Strawberry Milk has hearts and VHS Sunset has striped transport controls. Optional intermission gives eight seconds to cancel the next episode. Repeat takes priority over auto-play. The sleep timer pauses playback without changing PC power settings. During playback, choose T > Sleep timer > End of this file to stop once before repeat or auto-play. Switching files or stopping cancels this option.

The tape shelf remembers up to 50 paths. Press R, then Space to pin or unpin up to 12 favorites. Gold stars mark pins. The thin mint strip on each unfinished tape shows progress after the next saved checkpoint. Ctrl+F searches the shelf.

![Tape shelf](shelf.png)

In-progress movies show a timestamp after 15 seconds watched with over 30 seconds remaining. Delete forgets a shelf item. Settings > Clear history removes pins, the saved mixtape, added tapes, custom collections, saved scenes and vocabulary, stored paths, resume positions and per-file track choices. Disabling history prevents automatic history updates. Explicitly saved scenes, collection changes and notes remain local. Volume and settings are in %LOCALAPPDATA%\Kittix\settings.json, including in portable mode. Removing it while the application is closed resets the player.

## Development and tests

Before publishing a stable update, refresh WHATSNEW.txt with one short line per change. The player compiles this summary into the executable. Use a higher three-part version, a matching vX.Y.Z GitHub release and the Setup and portable filenames generated by package.ps1. Publish the assets together. Drafts and prereleases are excluded.

Use Rust MSVC x64 and the Windows SDK including rc.exe. Run cargo build --release --offline with dependencies cached, or omit --offline on a connected machine. The installer is a separate Cargo package under installer. Use package.ps1 to rebuild local archives without redistributing media runtimes.

Run cargo test and cargo clippy. The ignored native_controls test requires VLC. For the full suite set KITTIX_TEST_CLIP to a 12-second test MKV with chapters at 0, 4 and 8 seconds, an audio track and a 16:9 landscape frame. Native tests write sample captures and exports beside the clip. Use a disposable 640x360 sample with embedded text subtitles and a matching SRT sidecar containing the word playback during the first 10 seconds. Optionally set KITTIX_TEST_SECOND to a second video at least two seconds long. Set KITTIX_TEST_FORMATS to a directory of video samples and silent.* audio samples. Run cargo test -- --include-ignored.

Run --smoke in a scratch directory to capture the interface. Pass one local clip to test playback, chapters, seeking, tracks and fullscreen. Two clips exercise queue reordering and episode changes. These tests write smoke.log and/or BGRA files in the working directory.

## Limits

Windows only. Local folder enumeration is synchronous. Unmapped glyphs use Unicode fallback. Old VLC handles can finish closing after the window disappears. Rapid switching can still wait if four decoders are shutting down. The Windows build is unsigned. See the [release notes](RELEASE.md) for distribution status.

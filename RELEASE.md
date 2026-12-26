# Kittix 0.7.6 for Windows x64

[Windows downloads](https://github.com/usefayman/Kittix/releases/tag/v0.7.6) · [Player guide](GUIDE.md)

## New in 0.7.6

- Pick common video or audio formats, select a whole group, or mix individual extensions. Open the new pixel-art picker from Setup, **Help → Welcome** or **Tools → Preferences**.
- Gold checks show pending choices. Green **Default** labels show what Windows already opens with Kittix. The count refreshes when you return from Windows Settings. Windows may require confirmation for each type.
- Right-click a supported file and choose **Play with Kittix** without changing your default app. On Windows 11, check **Show more options**. New installations enable this by default. After an in-app update, enable it in the format picker.

![Video and audio presets in Kittix](https://raw.githubusercontent.com/usefayman/Kittix/v0.7.6/installer/formats.png)

On 0.7.4 or later, use **Help → Check for updates** and choose **Restart and update** after downloading. Earlier versions require a manual upgrade. Both packages are unsigned. Verify the downloads against SHA256SUMS.txt.

[Default player guide](https://github.com/usefayman/Kittix/blob/v0.7.6/GUIDE.md#default-player)

## New in 0.7.5

- Choose video and audio formats separately, or check individual extensions from Setup, Help → Welcome or Tools → Preferences.
- Open Windows Default apps directly. The old button could open Documents instead.
- Return to the picker to verify which selected file types actually open with Kittix. Windows controls the final choice and may ask you to confirm each extension.

From 0.7.4, open **Help → Check for updates**, download the update and select **Restart and update**. Older versions need a manual upgrade. Both downloads are unsigned. Verify SHA256SUMS.txt before running.

[Default player guide](https://github.com/usefayman/Kittix/blob/v0.7.5/GUIDE.md#default-player)

## What's new in 0.7.4

- **In-app updates.** Kittix checks for stable releases at startup. In **Help → Check for updates**, you can enable automatic downloads or download manually. Kittix verifies the package before you choose **Restart and update**.
- **What's New.** See the changes once after upgrading. Open **Help → What's new** to read them again.
- **Default player.** Choose **Set as default player for all 30 formats** on the final Setup page, in **Help → Welcome**, or in **Tools → Preferences**. Both editions register 16 video and 14 audio formats. Confirm your choices in Windows Default apps, one file type at a time if prompted.

### Upgrading

Versions through 0.7.3 need one manual upgrade. For Setup, close Kittix and uninstall the old version first. Keep downloaded components to reuse them. For portable copies, extract the ZIP to a permanent folder before registering the player.

Both builds are unsigned. Verify the download against SHA256SUMS.txt before running. Missing VLC playback files require an 83 MB download. Optional Media Tools require 115 MB.

[Update guide](https://github.com/usefayman/Kittix/blob/v0.7.4/GUIDE.md#updates) · [Default player guide](https://github.com/usefayman/Kittix/blob/v0.7.4/GUIDE.md#default-player)

<details>
<summary>See the update settings, What's New and Welcome screens</summary>

![Update settings](https://raw.githubusercontent.com/usefayman/Kittix/v0.7.4/updates.png)

![What's New](https://raw.githubusercontent.com/usefayman/Kittix/v0.7.4/news.png)

![Welcome](https://raw.githubusercontent.com/usefayman/Kittix/v0.7.4/welcome.png)

</details>

## New in 0.7.3

- Click Media once, then glide across the menu headings. Pause on an arrow for about 300 ms to expand it. Commands still require a click or keyboard selection.
- All eleven themes and matching playback icons are built into both editions.
- Setup opens with the movie-night poster. The desktop shortcut, file registration and optional Media Tools start checked. Uncheck anything you want to skip. Windows retains your default apps.

Both downloads are unsigned. Verify them against SHA256SUMS.txt. Setup reuses compatible tools or downloads missing VLC playback files (83 MB) and selected Media Tools (115 MB) directly from their vendors. The portable edition offers missing tools on demand. Uninstall an older Setup installation first. Your settings and history stay in place.

## New in 0.7.2

- A dark setup wizard with the pixel cat, shortcut options, component selection and progress.
- Four core themes and two optional packs. Install Media Tools or Extra Themes in Setup or later from Preferences. Both start unchecked.
- Direct downloads from VideoLAN, Gyan and the Kittix repository. Each file is verified against the compiled manifest before extraction.
- Existing external VLC and FFmpeg installations remain separate. Setup and portable share the per-user component folder.

Both builds are unsigned. Compare the SHA-256 checksums before running either download. The Setup and portable files do not redistribute VLC or FFmpeg. Missing VLC playback files require a separate 83 MB download. Media Tools adds about 115 MB and Extra Themes about 5 KB.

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

## Dependencies

Neither download includes VLC nor FFmpeg. Kittix obtains missing tools separately from their vendors. [See the prerequisites and manual installation steps](GUIDE.md#run). Rust dependency notices and standard library credits are included.

## Uninstall

Close the player first. For Setup installations use Windows Settings > Apps > Installed apps > Kittix > Uninstall. Portable copies can be removed by deleting their extracted directory. Choose a replacement default before removing a registered portable copy. Settings and history remain in %LOCALAPPDATA%\Kittix.

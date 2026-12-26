<h1 align="center">Kittix</h1>
<p align="center"><strong>Find the line. Keep the scene. Get back to the movie.</strong></p>

<p align="center">
<img alt="Rust" src="https://img.shields.io/badge/Rust-2021-ffbc67?style=flat-square">
<img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-91f1ce?style=flat-square">
<a href="https://github.com/usefayman/Kittix/tree/v0.7.1"><img alt="Source v0.7.1" src="https://img.shields.io/badge/source-v0.7.1-ff9b87?style=flat-square"></a>
<a href="#license"><img alt="Project license pending" src="https://img.shields.io/badge/license-pending-a7adbb?style=flat-square"></a>
</p>

Kittix plays local video and music on Windows. Drop in a season, jump to a line of dialogue or turn the last 30 seconds into a clip. A tiny pixel cat keeps you company between movies.

![Kittix in Midnight, with the classic menu bar and compact playback controls](preview.png)

**[Player guide](GUIDE.md) · [Keyboard shortcuts](#keyboard-essentials) · [Build on Windows](#build-on-windows) · [Release notes](RELEASE.md)**

## Windows builds

**v0.7.1 is available as [source](https://github.com/usefayman/Kittix/tree/v0.7.1).** Windows downloads are pending a review of the bundled third-party software. Published builds will appear under [Releases](https://github.com/usefayman/Kittix/releases).

<details>
<summary>Setup and portable instructions for the unsigned release candidate</summary>

1. Compare the SHA-256 hash of your download with the matching line in `SHA256SUMS.txt`. Both editions are unsigned.
2. Run Setup or extract the entire ZIP and open `Kittix.exe`. Keep the included VLC folder, FFmpeg and FFprobe together. Setup stops if a previous installation exists.
3. Choose a theme and left or centered playback controls. For file associations, opt in during Setup or open **Tools → Preferences → Set as default player**. Confirm the file types in Windows Default Apps.

Kittix uses its own settings folder and file associations. Earlier installations and preferences stay in place.

Revisit setup from **Help → Welcome**. Remove an installed copy through Windows Installed apps. History and preferences stay in `%LOCALAPPDATA%\Kittix`.

</details>

## From playback to a finished clip

| When you want to… | Try this |
| --- | --- |
| Watch a whole season | Open a folder or one numbered episode. Kittix groups matching episodes, remembers progress and can resume five seconds early. |
| Find something you missed | **Ctrl+D** replays eight seconds. **Ctrl+F** searches text subtitles. Select a line to jump there. |
| Keep a scene | **Ctrl+E** opens Kittix Clips. Choose a recent segment, captions, crop, border or size budget. Export MP4 or animated WebP. |
| Make a cut | **F7** opens Quick Edit. Trim, split, drag clips into order, add timed text and export an MP4 or GIF. Edits last for the session. |
| Inspect a frame | **F6** reveals recording, frame stepping, A–B looping and lossless source-size PNG snapshots. |
| Learn with subtitles | **F9** opens Study with two text tracks, sentence replay and saved vocabulary. |
| Organize a library | **F8** opens Tape Collection. Pin favorites, group tapes and save a queue as a mixtape. |
| Listen | Open MP3, FLAC, WAV, Ogg, AAC, M4A or Opus. Choose an audio device or switch to compact mode. |

![Quick Edit with a video track and timed caption](editor.png)

Movie formats include MP4, MKV, MOV, AVI, WebM and MPEG-TS. Playback uses libVLC 3. Capture and export use FFmpeg and the first source streams. See the [editing guide](GUIDE.md#advanced-controls-and-quick-edit) for preview and export limits.

<details>
<summary>Explore Kittix Clips and Tape Collection</summary>

**Ctrl+E** · Choose a replay length, crop and size limit.

![Kittix Clips export options](kittix-clips.png)

**F8** · Browse local tapes and pick up where you stopped.

![Tape Collection with generated test patterns](collection.png)

</details>

## Make it yours

**Media · Playback · Audio · Video · Tools · View · Help** put track selection, speed, aspect ratio, synchronization, themes, always-on-top and shortcuts in familiar places. In fullscreen the menus, controls and pointer hide after 2.2 seconds of inactivity.

![Live setup with the theme picker, alignment, sounds and Windows integration](setup.png)

Choose among eleven pixel styles. Try Matcha’s leaf shapes, VHS Sunset’s scanlines or Star Atlas’s constellations. Each has its own transport glyphs and seek handle.

<details>
<summary>Compare four styles and see the full theme picker</summary>

![Four pixel cat designs with matching transport controls](more-themes.png)

![Eleven styles with palette and icon previews](themes.png)

</details>

## Keyboard essentials

| Keys | Action |
| --- | --- |
| Ctrl+O / Ctrl+Shift+O | Open a file / folder |
| Space / hold Space | Pause or play / watch at 2× |
| ← / → | Seek five seconds, or thirty with Shift |
| F11 / Esc | Fullscreen / return |
| A / V | Audio / subtitle tracks |
| L / N / P | Queue / next / previous |
| X / Ctrl+R | Snapshot / toggle recording during playback |
| Ctrl+Z | Undo a seek or an edit |
| Alt+M / P / A / V / T / W / H | Open a menu, then use Left and Right to switch menus |
| F1 / F10 | All shortcuts / quick tools |

## Build on Windows

Use Rust MSVC x64, the Windows SDK with `rc.exe`, and 64-bit VLC 3. Set `KITTIX_VLC` for a custom runtime location.

```powershell
cargo build --release --locked
cargo test --locked
cargo fetch --locked --manifest-path installer/Cargo.toml
.\package.ps1
```

The packaging script expects VLC in Program Files and an FFmpeg distribution with FFprobe, LICENSE and README.txt. Override the paths with `-Vlc` and `-Ffmpeg`. It creates Setup, a portable ZIP and SHA-256 checksums under `release`. See [native testing](GUIDE.md#development-and-tests) for fixture requirements.

## License

Kittix’s project license is pending. The bundled VLC and FFmpeg components carry their own licenses and notices.

# Components on Windows

Setup and the player compile the same manifest and use the same installer. No remote configuration can add a URL or an executable. Each component has an ID, version, HTTPS source, byte count, SHA-256 digest and expected paths. Update the manifest only after verifying upstream releases. Keep the theme JSON byte-stable.

| Component | Policy | Features |
| --- | --- | --- |
| Playback | Required. Reuse VLC 3 x64 or obtain VideoLAN’s ZIP directly. | Playback, native subtitles, playlists, four pixel themes |
| Media Tools | Optional. Reuse a compatible FFmpeg and FFprobe pair or fetch Gyan’s Essentials build once. | Quick Edit, exports, clips, recording, image captures, preview frames and dialogue tools |
| Extra Themes | Optional. Load a data file from the versioned Kittix repository. | Seven more palettes and 84 transport icon masks |

Both optional checkboxes start off. The core includes the UI for each feature. Operations requiring missing tools offer an installation prompt. Opening Settings or hovering over the timeline never starts a download.

Downloads run off the UI thread. Count bytes, verify the archive before unpacking, reject links and traversal, and activate a complete staging directory by rename under %LOCALAPPDATA%\Kittix\components. Only remove component directories marked as owned by Kittix. Shared tools stay under the user's control. Removing an active extra theme restores Midnight. The playback runtime cannot be removed while the player is using it.

The portable package uses the same per-user component store. Component installation requires HTTPS access to the specified upstream hosts. The app does not mirror VLC or FFmpeg on GitHub. Third-party licenses and notices stay with their respective downloads.

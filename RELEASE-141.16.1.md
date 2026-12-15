# Sonora 141.16.1 — Development source release

## Included
- More defensive Web Audio startup: resume the context and start the media element together.
- Improved playback error reporting and audio decode notifications.
- Persisted master volume.
- Persisted EQ/bass/Peak Guard values are restored when the audio graph is created.
- Native Tauri mini-player window with always-on-top behavior.
- Mini-player play/pause, previous and next controls synchronized through BroadcastChannel.
- Browser pop-out fallback.
- Updated Tauri, Cargo, npm, PWA and service-worker version metadata.

## Build on Linux
From this directory:

```bash
npm install
npx tauri build
```

The Debian package should be generated under:

```text
src-tauri/target/release/bundle/deb/
```

Install the generated package with `sudo apt install ./path-to-package.deb`.

## Testing checklist
- [ ] Add a supported audio file and confirm it appears in the library.
- [ ] Start playback, pause, resume, seek and switch tracks.
- [ ] Test each EQ preset and individual EQ sliders.
- [ ] Test bass reduction and boost.
- [ ] Test volume persistence after restart.
- [ ] Test crossfade with two tracks.
- [ ] Open the native mini-player and verify title/status updates.
- [ ] Test mini-player play/pause, previous and next controls.
- [ ] Close and reopen the mini-player.
- [ ] Test the browser pop-out fallback in a browser.
- [ ] Verify existing IndexedDB library and playlists remain available.

## Validation status
The JavaScript source passes `node --check`. A native Rust/Tauri build has not been run in this environment because the Rust toolchain is unavailable here. This is therefore a development source release, not a verified bug-free binary.

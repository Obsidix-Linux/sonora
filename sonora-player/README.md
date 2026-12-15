# Sonora 27.7.1 — Monochrome Music

A local-first browser music player with a redesigned monochrome interface and dedicated bass controls. Open-source under the MIT licence.

## What's new in 27.7.1
- Redesigned interface: refreshed navigation, hero, cards, playback dock and studio panels while preserving the black-and-white identity.
- Dedicated bass control: independent low-shelf gain from −12 dB to +12 dB, saved locally.
- Peak Guard: optional Web Audio dynamics compression to soften sudden peaks and help reduce clipping. It is not a guaranteed brick-wall limiter.
- Equalizer presets are now implemented: Flat, Bass Boost, Treble Boost, Vocal Clarity and Rock. Manual EQ and bass settings are stored locally.
- Updated app, PWA and service-worker version identifiers to 27.7.1.

## Existing features retained
- Local audio import and IndexedDB library; MP3 ID3 title/artist/album, embedded lyrics and cover art parsing.
- Playback, seeking, shuffle, repeat, volume, visualizer and Media Session controls where supported.
- Ten-band EQ, crossfade, lyrics editing/LRC import, Smart Mix, playlists, listening history, mini-player and keyboard shortcuts.
- Playlist JSON export/import and basic M3U matching.

## Run on Zorin OS
From this folder, run `python3 -m http.server 8000`, then open `http://localhost:8000` in a modern Firefox or Chromium browser. Keep the terminal open. Localhost enables IndexedDB and service workers.

## Audio notes
Bass boost can increase perceived loudness and cause distortion on some tracks or speakers. Start near 0 dB and raise it gradually. Peak Guard is an optional compressor, not a medical or hearing-safety feature and not a guaranteed hard limiter. Keep listening volume comfortable. Actual sound depends on the browser, output device and audio hardware.

## Compatibility and storage
Designed for modern browsers on Zorin OS. Browser support varies for formats, Web Audio, Media Session, PWA installation and fullscreen. Music remains in this browser's IndexedDB; browser storage can be cleared, so retain original audio files and export backups.

## License
MIT. See `LICENSE`.


## Sonora 141.16.1 — development release

This development release focuses on more reliable Web Audio startup and a detachable mini-player.

### Included in this source release
- Waits for the Web Audio context and media playback to start together.
- Reports audio startup and decoding errors instead of silently swallowing them.
- Rebuilds the audio graph with persisted EQ, bass and Peak Guard settings.
- Persists the master volume setting.
- Adds a separate mini-player window for Tauri desktop builds.
- Adds a browser pop-out fallback using a separate window.
- Synchronises mini-player play, previous and next controls with the main window through BroadcastChannel.
- Updates application version metadata to 141.16.1.

### Important testing note
This is a development source build, not a certified bug-free release. The native Linux build must be compiled and tested on the target machine. Browser pop-outs may require permission to open pop-up windows.

---
name: audio-playback-io
description: Acceptance criteria and definition of done for audio file decoding, cpal playback streaming, and WAV export. Use whenever modifying Symphonia decoders, Hound WAV writers, or cpal player streams.
---

# Audio Playback & I/O - Acceptance Criteria

## Scope
Files that make this true: `src-tauri/src/audio/**`, `src-tauri/src/commands.rs`.
Out of scope: DSP math (`src-tauri/src/dsp/**`), Svelte UI templates (`src/routes/**`).

## Expected behavior
- GIVEN an audio file in a supported format (WAV, MP3, FLAC) <= 50MB WHEN `load_audio` is called THEN it returns metadata (`duration_secs`, `sample_rate`, `channels`).
- GIVEN a file exceeding 50MB WHEN `load_audio` is called THEN it returns a clear security error rejecting the file.
- GIVEN separated audio in `ProcessedState` WHEN `preview_audio` is invoked with track type ("vocals" or "instrumental") THEN it begins playback via cpal on the default audio output device.
- GIVEN active audio playback WHEN `stop_preview` is invoked THEN playback stops immediately by dropping the active audio stream.
- GIVEN separated audio in `ProcessedState` WHEN `save_audio` is called with an absolute path ending in `.wav` THEN a valid 32-bit float WAV file is created via Hound.
- GIVEN a relative path or non-.wav file extension WHEN `save_audio` is called THEN it rejects the operation with a security error.

## Edge cases (each needs a test)
- File does not exist on disk -> returns explicit I/O error, does not panic.
- Non-audio or corrupt media file -> Symphonia probe returns unsupported format error gracefully.
- Rapid toggle of `preview_audio` and `stop_preview` -> no channel deadlock, stream contention, or memory leak.
- Destination folder does not exist or has write permission issues -> returns clean I/O error.
- Concurrent playback calls -> previous stream is cleanly dropped before starting new stream.

## Required tests
| Level | File | Must cover |
|---|---|---|
| unit | `src-tauri/src/audio/decoder.rs` | 50MB file size security check, metadata extraction |
| unit | `src-tauri/src/commands.rs` | `save_audio` path validation (absolute path, .wav extension) |
| integration | `src-tauri/src/audio/player.rs` | Thread channel command processing (`Play`, `Stop`) |

## Definition of done - ALL must pass
- [ ] Every behavior above has a test that fails without the change.
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml` green, no skipped tests added.
- [ ] `cargo check --manifest-path src-tauri/Cargo.toml` clean.
- [ ] cpal stream handles `!Send` constraints properly on Windows and macOS.
- [ ] No temporary files or dangling file handles left on disk.
- [ ] Security rules strictly preserved: 50MB load limit, absolute path and `.wav` export check.

## Verification commands
```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
```

## Non-negotiables
- Never allow saving outside an absolute path with `.wav` extension.
- Audio playback MUST run in a dedicated background worker thread to prevent blocking the Tauri main thread or violating `!Send`.

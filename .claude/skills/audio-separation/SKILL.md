---
name: audio-separation
description: Acceptance criteria and definition of done for audio separation algorithms. Use whenever modifying phase cancellation, digital filters, frequency gating, or the separation pipeline in Rust.
---

# Audio Separation - Acceptance Criteria

## Scope
Files that make this true: `src-tauri/src/commands.rs`, `src-tauri/src/dsp/**`.
Out of scope: Audio file decoding (`audio/decoder.rs`), playback streams (`audio/player.rs`), UI components (`src/lib/components/**`).

## Expected behavior
- GIVEN a stereo (2-channel) audio file WHEN `process_separation` is called THEN it produces two distinct audio tracks: `vocals` and `instrumental`.
- GIVEN a mono (1-channel) or surround (>2 channels) audio file WHEN `process_separation` is called THEN it immediately returns an Err indicating stereo 2-channel audio is required.
- GIVEN interleaved stereo samples `[L, R, ...]` WHEN instrumental track is generated THEN side channel is computed as `(L - R) / 2.0` maintaining width and canceling center-panned audio.
- GIVEN interleaved stereo samples `[L, R, ...]` WHEN vocal track is generated THEN mid channel `(L + R) / 2.0` is filtered with a 120Hz highpass filter to remove low-end bleed.
- GIVEN successful separation WHEN complete THEN processed audio samples are stored in `ProcessedState` for previewing and export.

## Edge cases (each needs a test)
- Empty or zero-sample audio stream -> handled without panic or division by zero.
- Perfect mono file encoded as 2 identical channels (L == R) -> instrumental yields complete silence `(L - R = 0.0)`.
- Center-panned vocal with wide stereo synths -> center vocal removed from instrumental while retaining wide synths.
- Sample rate variability (44.1kHz, 48kHz, 96kHz) -> RC time constant dynamically adjusts cutoff `alpha_hp` according to `fs`.
- Clipping / sample saturation -> samples remain normalized within IEEE 754 32-bit float limits `[-1.0, 1.0]`.

## Required tests
| Level | File | Must cover |
|---|---|---|
| unit | `src-tauri/src/dsp/phase.rs` | Stereo channel cancellation math and dual-channel validation |
| unit | `src-tauri/src/dsp/filter.rs` | Highpass/bandpass frequency attenuation below cutoff |
| integration | `src-tauri/src/commands.rs` | `process_separation` channel check and `ProcessedState` caching |

## Definition of done - ALL must pass
- [ ] Every behavior above has a test that fails without the change.
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml` green, no skipped tests added.
- [ ] `cargo check --manifest-path src-tauri/Cargo.toml` clean with no warnings.
- [ ] No audio cracking, pop artifacts, or clipping introduced into output buffers.
- [ ] No new `TODO`, commented-out code, or debug logging (`println!`).
- [ ] Evidence collected: test command output + a one-line note per criterion.

## Verification commands
```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
```

## Non-negotiables
- Never use heavy machine learning models (Spleeter, Demucs, Torch); the app must remain instant, offline, and lightweight (<15MB).
- Never modify original audio files on disk.
- Internal DSP must strictly use 32-bit float samples (`f32`).

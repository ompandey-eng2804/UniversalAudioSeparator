# Repository Map

This file provides a curated index of the Universal Audio Separator repository. Consult this map before inspecting code.

## Areas & Ownership

| Directory | What lives here | Depends on | Touch when |
|---|---|---|---|
| `src/routes/` | SvelteKit routes and wizard shell (`+page.svelte`, `+layout.svelte`, `+layout.ts`) | `src/lib/components/`, `@tauri-apps/api` | Modifying the multi-step user flow, page layouts, or top-level UI state |
| `src/lib/components/` | Core UI components: `AudioUploader.svelte`, `ProcessingWizard.svelte`, `ResultsView.svelte` | `@tauri-apps/plugin-dialog`, `@tauri-apps/api/core` | Updating file dropzone, separation progress animation, waveform/playback, or save dialogues |
| `src/` | Root CSS design system (`app.css`) and HTML template (`app.html`) | None | Adjusting dark mode tokens, typography, glassmorphism panel styles, or animations |
| `src-tauri/src/` | Tauri application bootstrap (`main.rs`), plugin setup & handler registration (`lib.rs`), IPC commands (`commands.rs`) | `symphonia`, `cpal`, `hound`, `src-tauri/src/audio/`, `src-tauri/src/dsp/` | Adding or altering Tauri IPC invoke handlers, changing application state, or handling errors |
| `src-tauri/src/audio/` | Audio loading/decoding (`decoder.rs`), playback stream thread (`player.rs`), metadata structs (`mod.rs`) | `symphonia`, `cpal` | Extending audio format support (WAV/MP3/FLAC), tuning buffer sizes, or audio device routing |
| `src-tauri/src/dsp/` | Digital signal processing modules: phase cancellation (`phase.rs`), bandpass EQ (`filter.rs`), noise gate (`gate.rs`), configs (`mod.rs`) | `rustfft`, `dasp` | Tuning center-vocal cancellation, cutoff frequencies, noise threshold, or adding new DSP filters |
| `src-tauri/` | Tauri configuration (`tauri.conf.json`), Cargo manifest (`Cargo.toml`), build script (`build.rs`), app icons | Tauri v2 CLI | Configuring window dimensions, CSP policies, native entitlements, or Rust crate dependencies |

## Architectural Invariants
1. **Zero External AI / Deterministic DSP**: All separation runs in-process via stereo channel matrix math `(L - R) / 2` and highpass filtering.
2. **Audio File Constraints**: Stereo files only (exactly 2 channels). Maximum file size 50MB to prevent memory exhaustion.
3. **Save Security**: Exports only to absolute `.wav` paths using 32-bit float PCM.
4. **Thread Isolation**: Playback streams are contained inside a dedicated thread via `mpsc::channel` (`player.rs`) to prevent thread-safety issues with `cpal`.

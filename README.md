# UniversalAudioSeparator

<!-- Add 1-2 real UI screenshots in /assets/ -->

Offline-first cross-platform desktop audio separation and DSP tool built with Rust, Tauri 2, SvelteKit, and TypeScript.

## Architecture

- **Tauri IPC Commands (`src-tauri/src/commands.rs`):** Exposes `load_audio`, `process_separation`, `save_audio`, `preview_audio`, and `stop_preview` between the frontend and native Rust core.
- **Audio I/O (`src-tauri/src/audio/`):**
  - `decoder.rs` — Audio decoding and metadata extraction via `symphonia` (WAV, MP3, FLAC).
  - `player.rs` — Local audio preview playback via `cpal`.
- **DSP & Separation (`src-tauri/src/dsp/` + `stem-splitter-core`):**
  - Stem separation via `stem-splitter-core` (`1.2.0`).
  - Frequency/time-domain modules: `filter.rs` (`rustfft` / `dasp`), `gate.rs`, and `phase.rs`.
  - WAV export via `hound`.
- **Frontend (`src/`):** SvelteKit 2 + Svelte 5 + TypeScript UI with `AudioUploader.svelte`, `ProcessingWizard.svelte`, and `ResultsView.svelte`.
- **CI/CD (`.github/workflows/`):** `ci.yml`, `release.yml`, and `build-mobile.yml`.

## Tech Stack

- **Desktop & Core:** <img src="https://cdn.simpleicons.org/rust/DEA584" width="16" height="16" align="top" alt="Rust" /> **Rust** (2021), <img src="https://cdn.simpleicons.org/tauri/24C8DB" width="16" height="16" align="top" alt="Tauri" /> **Tauri** 2
- **Audio & DSP Crates:** `stem-splitter-core`, `symphonia`, `cpal`, `rustfft`, `dasp`, `hound`
- **Frontend:** <img src="https://cdn.jsdelivr.net/gh/devicons/devicon@latest/icons/svelte/svelte-original.svg" width="16" height="16" align="top" alt="Svelte" /> **SvelteKit** 2 / **Svelte** 5, <img src="https://cdn.jsdelivr.net/gh/devicons/devicon@latest/icons/typescript/typescript-original.svg" width="16" height="16" align="top" alt="TypeScript" /> **TypeScript**, <img src="https://cdn.jsdelivr.net/gh/devicons/devicon@latest/icons/vitejs/vitejs-original.svg" width="16" height="16" align="top" alt="Vite" /> **Vite** 6
- **CI/CD:** <img src="https://cdn.simpleicons.org/githubactions/2088FF" width="16" height="16" align="top" alt="GitHub Actions" /> **GitHub Actions**

## Run Locally

### Prerequisites
- Node.js 18+
- Rust & Cargo (plus Tauri v2 OS prerequisites)

### Development
```bash
npm install
npm run tauri dev
```

### Type Check & Production Build
```bash
npm run check
npm run tauri build
```

Release profile optimizes binary size (`opt-level = "z"`, `lto = true`, `strip = true`, `codegen-units = 1`, `panic = "abort"`).

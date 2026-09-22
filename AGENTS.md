# Universal Audio Separator - Agent Context
<!-- maintained by /setup - refresh with `bash .claude/context/build-index.sh` -->

## What this is
Universal Audio Separator is a desktop application (Tauri v2) that isolates vocal and instrumental tracks from stereo audio files using traditional DSP phase cancellation and digital filtering. It runs completely offline without heavy machine learning models, ensuring low latency and privacy.

## Architecture
- **Desktop Host & Audio Engine (Rust / Tauri v2)**: Located in `src-tauri/`. Handles file decoding via Symphonia (`src-tauri/src/audio/decoder.rs`), DSP phase cancellation and highpass filtering (`src-tauri/src/commands.rs`, `src-tauri/src/dsp/`), audio buffer playback via cpal (`src-tauri/src/audio/player.rs`), and 32-bit float WAV exporting via Hound.
- **Frontend UI (Svelte 5 / SvelteKit / Vite)**: Located in `src/`. Implements a 3-step reactive wizard (`Upload` -> `Processing` -> `Results`) in `src/routes/+page.svelte` using Svelte 5 runes (`$state`). Communicates with Rust via `@tauri-apps/api/core` `invoke()`.
- **Data Flow**:
  1. User selects audio via file picker or drag-and-drop (`AudioUploader.svelte`).
  2. `load_audio` loads and decodes audio metadata (channels, duration, sample rate).
  3. `process_separation` validates stereo format (2 channels), downmixes mono vocal with 120Hz highpass filter, creates side-channel instrumental `(L - R) / 2.0`, and caches `ProcessedAudio` in Tauri `ProcessedState` mutex.
  4. User previews audio in real-time via `preview_audio` / `stop_preview` through cpal output streams.
  5. User exports tracks as 32-bit float WAV files using `save_audio` with path and extension validation.

## Directory map
| Path | Owns | Touch when |
|---|---|---|
| `src/routes/` | Wizard state, primary page layout (`+page.svelte`, `+layout.svelte`) | Modifying high-level app flow or layout |
| `src/lib/components/` | Svelte UI components (`AudioUploader`, `ProcessingWizard`, `ResultsView`) | Updating upload UI, progress visualizer, audio player controls |
| `src/` | Global styles (`app.css`), HTML shell (`app.html`) | Adjusting design tokens, fonts, glassmorphism styles |
| `src-tauri/src/` | Main entry (`main.rs`), Tauri setup (`lib.rs`), IPC command handlers (`commands.rs`) | Adding/updating IPC command endpoints or state |
| `src-tauri/src/audio/` | Symphonia decoder (`decoder.rs`), cpal audio player stream (`player.rs`) | Changing audio file format support or playback pipeline |
| `src-tauri/src/dsp/` | DSP algorithms (`filter.rs`, `gate.rs`, `phase.rs`, `mod.rs`) | Modifying filter coefficients, gating, or frequency separation |
| `src-tauri/` | Tauri configuration (`tauri.conf.json`), Cargo manifest (`Cargo.toml`) | Tauri window/permission settings, native crate dependencies |

## Entry points
- App frontend start: `src/routes/+page.svelte:1`
- Tauri Rust main: `src-tauri/src/main.rs:4` -> calls `universalaudioseparator_lib::run()` in `src-tauri/src/lib.rs:10`
- IPC commands registered: `src-tauri/src/lib.rs:15-21`
- Audio file decoding: `src-tauri/src/audio/decoder.rs:17` (`load_audio_file`)
- DSP Separation: `src-tauri/src/commands.rs:25` (`process_separation`)
- Audio Playback: `src-tauri/src/audio/player.rs:75` (`play_buffer`)

## Commands
| Task | Command |
|---|---|
| install | `npm ci` |
| dev (full app) | `npm run tauri dev` |
| dev (web UI only) | `npm run dev` |
| test (rust) | `cargo test --manifest-path src-tauri/Cargo.toml` |
| lint + typecheck | `npm run check && cargo check --manifest-path src-tauri/Cargo.toml` |
| build | `npm run build && npm run tauri build` |
| refresh index | `bash .claude/context/build-index.sh` |

## Conventions
- **Svelte 5 Runes**: Use modern runes (`$state`, `$derived`, `$props`) instead of legacy Svelte 3/4 stores or `let` reactivity.
- **IPC Safety**: Keep IPC command arguments typed; return `Result<T, String>` for all fallible Tauri commands.
- **Audio Threading**: Audio streams in `player.rs` run on a dedicated worker thread with `mpsc::channel` to respect thread-safety (`!Send` streams).
- **Zero Heavy ML**: Audio separation must rely exclusively on deterministic DSP algorithms (phase cancellation, EQ filtering, gating), maintaining fast processing and small binary size.

## Invariants - do not violate
- **Stereo requirement**: DSP phase cancellation requires exactly 2 audio channels; reject non-stereo inputs cleanly.
- **Max file size**: Audio files above 50MB must be rejected during load to prevent memory exhaustion (DoS/OOM).
- **Export security**: Export save paths must be absolute and strictly enforce `.wav` extension to avoid overwriting unintended system files.
- **Float sample format**: Internal DSP representation is interleaved 32-bit float (`Vec<f32>`).

## Traps
- `npm run check` runs `svelte-kit sync` first; if types are missing, ensure `.svelte-kit/` is regenerated.
- `cpal` audio streams are `!Send` on Windows; do not try to move `cpal::Stream` across threads.
- Browser preview cannot invoke native Tauri IPC without mocks or the Tauri webview context.

## Retrieval protocol (agents: follow this)
1. Read `.claude/context/repo-map.md` (which directory).
2. Grep `.claude/context/symbols.tsv` for the symbol (which file:line).
3. Read `.claude/context/deps.json` for blast radius (who imports it).
4. Open **only** those files. Do not read the entire tree to get oriented.

## Browser verification loop (Playwright MCP)
Skipped: Desktop Tauri v2 application using native OS audio engine (`cpal`) and IPC commands.
Verification is performed via:
1. `npm run check` for UI types and template validation.
2. `cargo test --manifest-path src-tauri/Cargo.toml` for DSP and decoder integrity.
3. `cargo check --manifest-path src-tauri/Cargo.toml` for Rust compilation.

## Definition of done
Before any task is reported complete, load the matching `.claude/skills/*/SKILL.md`,
run its verification commands, and tick every DoD box with the command output as proof.
If a box cannot be ticked, the task is not done - report what is failing and why. Never
report success on an untested change.

## Orchestration protocol
When a task spans more than one lane:
1. **Plan.** Read the ticket + the acceptance-criteria skill. Write a numbered plan and a file-ownership map: which lane owns which paths. Two lanes must never own the same file.
2. **Split.** Only genuinely independent work is parallel. Anything with a dependency edge is sequenced, not parallelised.
3. **Dispatch.** Launch independent sub-agents in a single message so they run concurrently. Give each one: the goal, its file boundary, acceptance criteria, and exact commands.
4. **Integrate.** The orchestrator merges the work, resolves conflicts, and reconciles the seams.
5. **Verify.** Run the full DoD of every touched acceptance-criteria skill on the merged result.
6. **Report.** One summary: what changed, what was verified, what is open.

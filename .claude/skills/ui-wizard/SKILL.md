---
name: ui-wizard
description: Acceptance criteria and definition of done for the Svelte 5 frontend wizard flow. Use whenever modifying pages, wizard steps, upload components, progress animations, or result controls.
---

# UI Wizard Flow - Acceptance Criteria

## Scope
Files that make this true: `src/routes/+page.svelte`, `src/lib/components/**`, `src/app.css`.
Out of scope: Rust backend audio processing (`src-tauri/src/**`).

## Expected behavior
- GIVEN initial app load WHEN idle THEN application displays "Upload Audio" view with `AudioUploader`.
- GIVEN an audio file selected via native dialog or drag-and-drop WHEN file path is received THEN `handleAudioLoaded` executes, setting `wizardState = 'PROCESSING'`.
- GIVEN `wizardState === 'PROCESSING'` WHEN mounted THEN `ProcessingWizard` invokes `process_separation`, updates progress bar to 100%, and invokes `onComplete()`.
- GIVEN separation completion WHEN `wizardState === 'RESULTS'` THEN `ResultsView` renders both "Vocals" and "Instrumental" audio cards with Preview and Save buttons.
- GIVEN `ResultsView` active WHEN user clicks "Start Over" THEN application state resets to `wizardState = 'UPLOAD'` with cleared path and file name.
- GIVEN preview button clicked on a track WHEN playing THEN button toggles to "Stop" and stops playing if clicked again.

## Edge cases (each needs a test)
- User drops non-audio file -> file dialog / dropzone cancels without crashing or corrupting state.
- Backend `process_separation` returns an error -> wizard displays error feedback and allows user to retry or select another file.
- Window resizing -> layout adapts cleanly within minimum window constraints (800x600).
- Multiple fast clicks on "Save Vocals" or "Save Instrumental" -> button reflects saving state and prevents duplicate save dialogs.

## Required tests
| Level | File | Must cover |
|---|---|---|
| typecheck | `src/routes/+page.svelte` | Svelte 5 runes `$state` types and prop bindings |
| typecheck | `src/lib/components/ResultsView.svelte` | IPC invoke parameter typing and string sanitization |
| lint | `src/lib/components/AudioUploader.svelte` | ARIA roles and accessible drag-and-drop interactions |

## Definition of done - ALL must pass
- [ ] `npm run check` passes with 0 errors.
- [ ] No regression in Svelte 5 reactivity or deprecation warnings.
- [ ] Accessible drag-and-drop and button controls with proper ARIA attributes.
- [ ] No broken CSS styles, overflow issues, or font flickering.
- [ ] UI stays responsive and does not freeze during audio processing.

## Verification commands
```bash
npm run check
```

## Non-negotiables
- Must use Svelte 5 runes syntax (`$state`, `$derived`, `$props`); do not introduce legacy Svelte 3/4 stores.
- All IPC calls to Tauri must use `@tauri-apps/api/core` `invoke`.

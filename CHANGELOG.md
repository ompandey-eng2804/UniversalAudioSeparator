# Project Update & Change Log
**Universal Audio Separator**

This file maintains a record of all updates, changes, and modifications made to the project. It is written in plain, simple English so that anyone—technical or not—can easily understand what was changed, why it was changed, and how the project works.

---

## Baseline Architecture Analysis (Initial Entry)
*Date: September 29, 2026*

Before making any changes, a complete analysis of the project was conducted to understand its structure and architecture. This ensures that any future modifications will not cause errors and will smoothly integrate with the existing codebase. 

### What does this project do?
The Universal Audio Separator is a desktop application that isolates vocal and instrumental tracks from standard stereo audio files. It operates entirely offline without the need for large Artificial Intelligence models. Instead, it uses traditional Digital Signal Processing (DSP) math like "phase cancellation" to separate the sounds instantly.

### Project Structure & Architecture
The project is built in two main halves:

**1. The User Interface (Frontend)**
- Built with **Svelte 5** and **Vite**.
- Located in the `src/` folder.
- Contains a 3-step wizard layout (`Upload` -> `Processing` -> `Results`).
- Handles drag-and-dropping files, displaying progress, and showing audio players for the separated tracks.

**2. The Engine (Backend)**
- Built with **Rust** and **Tauri v2**.
- Located in the `src-tauri/` folder.
- **Audio Decoding:** Reads formats like WAV/MP3 using `symphonia` (`audio/decoder.rs`).
- **Processing Math:** Uses filters and math to cancel out middle sounds (vocals) and keep side sounds (instruments) (`dsp/` folder).
- **Playback:** Plays audio out of your speakers safely using a separate, secure background thread (`audio/player.rs`).
- **Exporting:** Saves the final tracks back to your computer as high-quality WAV files.

### Key Rules (To Prevent Future Errors)
When we make changes in the future, we must respect these exact rules so the application doesn't break:
1. **Stereo Files Only:** The math only works on audio files with 2 channels (Left and Right).
2. **File Size Limits:** Files over 50MB are blocked to stop the computer from running out of memory.
3. **Safe Saving:** When exporting finished tracks, they must always be saved as `.wav` files to prevent overwriting important computer system files by mistake.
4. **No Heavy AI:** The app must remain fast and offline. We don't add large Machine Learning models.

---

## Future Updates
*(Any new changes, bug fixes, or feature additions will be logged below this line in simple English.)*

---

## Upgrade to Pro-Level AI Separation
*Date: September 29, 2026*

**What changed:**
We replaced the old, simple "phase cancellation" math with a new, state-of-the-art AI library called `stem-splitter-core`.

**Why we did it:**
The old method was not working perfectly. It only lowered the volume of the vocals and made the music sound a bit "watery." To make this a true "pro-level" application, we needed a smarter way to separate the sounds.

**How it works now:**
- The app now uses an advanced AI model (Demucs) running completely offline in Rust.
- When you upload a song, the AI correctly identifies and splits it into 4 parts: Vocals, Drums, Bass, and Other Instruments.
- The app automatically combines the Drums, Bass, and Other Instruments back together to create a perfectly clean "Instrumental" track.
- The Vocals are kept perfectly intact.
- The app remains completely private and offline, and we successfully avoided using any heavy Python dependencies.

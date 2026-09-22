# Universal Audio Separator

See [AGENTS.md](file:///Users/jay/Downloads/UniversalAudioSeparator/AGENTS.md) for full project architecture, commands, conventions, invariants, and retrieval protocols.

## Quick Commands
- Dev (Desktop): `npm run tauri dev`
- Dev (Web UI): `npm run dev`
- Test (Rust): `cargo test --manifest-path src-tauri/Cargo.toml`
- Lint & Typecheck: `npm run check && cargo check --manifest-path src-tauri/Cargo.toml`
- Build: `npm run build && npm run tauri build`
- Refresh Index: `bash .claude/context/build-index.sh`

## RTK - Rust Token Killer Integration
- `rtk gain`: Show token savings analytics
- `rtk gain --history`: Show command usage history with savings
- `rtk discover`: Analyze history for missed opportunities
- `rtk proxy <cmd>`: Execute raw command without filtering

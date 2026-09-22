---
name: ship-ticket
description: Take a ticket (GitHub issue, Linear, Jira) from requirement to a tested draft PR with evidence. Use when given an issue number, ticket ID, or URL and asked to implement it.
---

# Ship a Ticket

Input: a ticket id/URL or GitHub issue number. If none given, ask for one.

1. **Pull the requirement.** Fetch the issue via `gh issue view <n>` or ticket tool. Extract:
   - User-facing goal
   - Acceptance criteria
   - Linked designs / PRs
   Quote them back and ask about anything ambiguous before writing code.
2. **Locate the work.** Use the retrieval protocol:
   - Check `.claude/context/repo-map.md`
   - Grep `.claude/context/symbols.tsv`
   - Check `.claude/context/deps.json` for blast radius
   Open only the necessary files.
3. **Write/Update criteria.** Check or update matching `.claude/skills/<area>/SKILL.md` with the behaviors, edge cases, required tests, and DoD from the ticket.
4. **Branch.** `git checkout -b <type>/<ticket-id>-<slug>`.
5. **Orchestrate.** Apply the orchestration protocol: ownership map, parallel lanes (`frontend-dev`, `dsp-audio-dev`, `test-engineer`), integrate yourself.
6. **Verify.** Run the full Definition of Done:
   - `npm run check` (clean typecheck and Svelte check)
   - `cargo test --manifest-path src-tauri/Cargo.toml` (all Rust unit/integration tests green)
   - `cargo check --manifest-path src-tauri/Cargo.toml` (clean compilation)
   Do not proceed while anything is red.
7. **Open a draft PR.**
   `gh pr create --draft --title "<ticket-id>: <goal>" --body-file <evidence file>`
   Body must contain:
   - What changed and why
   - Ticket link
   - Acceptance criteria checklist with proof
   - Command test output
   - Risk and rollback assessment
8. **Watch CI.** `gh pr checks --watch` (or `gh run watch`). If it fails, read the log (`gh run view <id> --log-failed`), fix, push, re-check.
9. **Hand over.** Post the PR link back to the ticket, leave it in **draft**, and stop. A human reviews and merges.

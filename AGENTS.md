<!-- bmad:context -->
<!-- Verified 2026-12-16 against aabdfaa. Managed by bmad-project-context; edits inside this block are replaced on refresh. Keep anything you want preserved outside the markers. -->

## peach-web

Ear-training web app, the web sibling of the iOS app in `../peach-ios`. Rust workspace built to WASM with Trunk: `domain/` (pure Rust, no browser dependencies), `web/` (Leptos 0.8 CSR + browser APIs), `synth-worklet/` (SoundFont AudioWorklet). Planning uses BMad v7 (`bmad` for help and next steps, `bmad-build` to implement a story, `bmad-agent-po` for tickets). The active initiative is `docs/initiative-peach-web/`: PRD, architecture and UX spec in their own folders, epics and stories under `tickets/` (entries in `tickets.toml`, status in each story's `*-plan.md`), v6 sources in `archive-v6/`. `uv run _bmad/method/scripts/tickets.py --project-root . status docs/initiative-peach-web` shows the board.

## Policy

- After any accepted code change, run `/simplify` before calling the task complete — every workflow: BMad builds, quick fixes, refactors.
- After implementing a story or a significant change, run `bmad-code-review`.
- Ignore `.v6-v7-migration-backup-*/` unless asked; it is the pre-upgrade BMad copy, not live config.

## Where things are

- Editing code under `domain/src/`, `web/src/` or `synth-worklet/src/`: read `docs/project-context.md` first — stack rules, Leptos and Web Audio patterns, and the pitfalls table.
- iOS domain blueprint and specs: `docs/ios-reference/`; architecture: `docs/arc42-architecture.md`; deferred ideas: `docs/future-work.md`; known issues: `docs/pre-existing-findings.md`.

## Running and verifying

- After changing Fluent `.ftl` files or `tr!`/`move_tr!` keys, run `sh .claude/skills/checking-i18n-keys/scripts/validate_i18n.sh` — CI fails on missing keys and no local hook runs it.

## Conventions that differ from defaults

- Markdown: strict CommonMark, ATX headers only (`#`), fenced code blocks with a language identifier; active voice, present tense, task-oriented.
- Never write time estimates unless explicitly asked.
- Mermaid diagrams: valid v10+ syntax, 5–10 nodes ideal, 15 at most.

<!-- /bmad:context -->

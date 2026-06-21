# Peach

**Try it:** https://mschuerig.github.io/peach-web/

Peach is a pitch discrimination ear training web app. It helps musicians improve their ability to detect fine pitch differences through rapid, reflexive two-note comparisons.

**Repository:** https://github.com/mschuerig/peach-web

**Author:** Michael Schürig

## Project Status

Peach is in **active early development**. The core training loop, adaptive algorithm, and profile system are implemented and functional.

Known rough edges include a profile visualization that needs redesign, no onboarding for new users, and several UX improvements still in progress. See [future-work.md](docs/implementation-artifacts/future-work.md) for the full list of planned improvements.

## Philosophy

**Training, not testing.** Unlike traditional ear training apps that use test-and-score paradigms with gamification, Peach builds a perceptual profile of the user's hearing across their pitch range and adaptively targets weak spots. No scoring, no sessions, no guilt mechanics — every comparison makes you better.

## Features

- **Adaptive difficulty** — narrows intervals after correct answers, widens after incorrect ones, using Kazez convergence formulas
- **Weak-spot targeting** — concentrates training on notes where pitch discrimination is weakest
- **Perceptual profile** — piano keyboard visualization showing detection thresholds and confidence bands
- **Natural/Mechanical balance** — slider to control whether comparisons stay in nearby pitch regions or jump to target weak spots globally
- **Immediate feedback** — visual feedback after each comparison
- **Touch-friendly** — large tap targets, responsive layout for mobile and desktop
- **Localization** — English and German
- **Accessibility** — ARIA labels, adequate color contrast, minimum tap target sizes

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) 1.85+ (edition 2024)
- `wasm32-unknown-unknown` target — `rustup target add wasm32-unknown-unknown`
- [Trunk](https://trunkrs.dev/) — `cargo install trunk`
- A modern web browser with Web Audio API support

## Building

For development with live reload:

```bash
trunk serve
```

For a release build:

```bash
trunk build --release
```

The output goes to `dist/`.

## Feature Flags

| Feature | Crate | Description |
|---------|-------|-------------|
| `training-log` | `domain` | Logs every comparison and answer result to the browser console via the `log` crate. Enabled by default in the `web` crate. Disable by removing the feature from `web/Cargo.toml` when no longer needed. |

## Running Tests

```bash
# Domain crate (pure Rust, runs natively)
cargo test -p domain
```

### Browser UI Testing (Playwright MCP)

The repository ships a project-scoped [Playwright MCP](https://github.com/microsoft/playwright-mcp) server in `.mcp.json` so Claude Code can drive a real browser to exercise UI flows that unit tests cannot reach (Web Audio, MIDI, IndexedDB). It uses the installed Google Chrome (`--browser chrome`) with an ephemeral, in-memory profile (`--isolated`), and runs **headed** by default so audio playback and user gestures behave naturally.

To run the browser without a visible window — for example in CI or a headless environment — add `--headless` to the server arguments in `.mcp.json`:

```json
{
  "mcpServers": {
    "playwright": {
      "command": "npx",
      "args": ["@playwright/mcp@latest", "--browser", "chrome", "--isolated", "--headless"]
    }
  }
}
```

## Author's Note

This project has three purposes

- The obvious: Provide an app for ear training
- The ambitious: For me to gain experience with agentic software development. I'm using [Claude Code](https://code.claude.com/docs/) and the [BMad method](https://docs.bmad-method.org/) for development.
- The optimistic: Learn about Rust for web development.

## Installing & Updating BMad

This project is developed with the [BMad method](https://docs.bmad-method.org/). BMad lives under `_bmad/` and deploys its agent skills to `.claude/skills/`; both are git-ignored **except** the manifest (`_bmad/_config/manifest.yaml`) and module configs, which are committed so the installed module set is reproducible.

One **custom agent** is maintained in a separate repository — [mschuerig/claude-plugins](https://github.com/mschuerig/claude-plugins) — and installed here as a BMad custom module:

- **Gernot** — arc42 Documentation Architect (`/agent-arc42-documentation-architect`), for creating and maintaining architecture documentation.

All commands below run from the project root.

### Install BMad (first time)

```bash
npx bmad-method install
```

Select the modules to install when prompted. This populates `_bmad/` and deploys the agent skills into `.claude/skills/`.

### Update BMad

⚠️ **Use Quick Update, not "Modify".** Run the installer and choose **Quick Update** (the first menu option), or run it non-interactively:

```bash
npx bmad-method install --action quick-update
```

Do **not** use the "Modify BMAD Installation" flow (`--action update`) for a routine update: it removes any module you don't re-select, and the external modules (`bmb`, `cis`, `tea`) and the custom agent **cannot** be re-selected from the menu — so they get wiped. Quick Update preserves every installed module and only refreshes them.

### Install or update the custom agent

The custom agent is installed from the `claude-plugins` repo. Use this after a fresh BMad install, or to pull a new version of Gernot:

```bash
npx bmad-method install --action update --yes \
  --custom-source "https://github.com/mschuerig/claude-plugins/tree/main/bmad/arc42-documentation-architect"
```

⚠️ **`--yes` is required.** Without it, `--custom-source` clears the module selection and drops every other module. With `--yes`, the installer keeps all installed modules and adds the custom agent on top. Swap `/tree/main/` for `/tree/v1.0.0/` (or another tag) to pin a specific release instead of tracking the latest commit.

Restart the Claude Code session afterward so the new skills load, then verify with `/bmad-help` or by activating an agent.

## License

Source code is licensed under the [MIT License](LICENSE).

Audio samples and other media assets that may be added in the future could be covered by separate licenses. See [NOTICE](NOTICE) for third-party attribution details.

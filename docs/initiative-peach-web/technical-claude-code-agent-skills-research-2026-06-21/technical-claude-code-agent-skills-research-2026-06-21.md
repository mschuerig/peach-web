---
type: research
title: "Research Report: Claude Code Agent Skills for Rust/Leptos/Trunk/WASM development"
created: "2026-06-21"
stepsCompleted: [1, 2, 3, 4, 5, 6]
inputDocuments: []
workflowType: 'research'
lastStep: 6
research_type: 'technical'
research_topic: 'Claude Code Agent Skills for Rust/Leptos/Trunk/WASM development (peach-web)'
research_goals: 'Find specific installable or authorable Claude Code Agent Skills, plugins, MCP servers, and slash-commands that accelerate this CSR Leptos/Trunk/WASM project — including skills that wrap concrete tooling like leptosfmt and twiggy.'
user_name: 'Michael'
date: '2026-06-21'
web_research_enabled: true
source_verification: true
---

# Research Report: technical

**Date:** 2026-06-21
**Author:** Michael
**Research Type:** technical

---

## Research Overview

This report investigates which **Claude Code Agent Skills, plugins, and MCP servers** would most accelerate development of **peach-web** — a CSR Leptos 0.8 / Trunk / WASM ear-training app — and which are worth **authoring** for the repo. It was produced through the BMAD technical-research workflow (scope → landscape → integration → architecture → implementation → synthesis), grounded in the repo's actual `Cargo.toml`, `Trunk.toml`, and `.claude/settings.json`, with claims verified against current public sources (June 2026).

The central finding: the repo **already has rust-analyzer LSP coverage** (native `LSP` tool + the official `rust-analyzer-lsp` plugin) and a rustfmt format-gate hook, so the real opportunity lies in the gaps that coverage leaves — `view!`-macro formatting, WASM size, i18n-key integrity, and browser-level UI testing. Most high-value additions are **extensions of automation the project already runs** (the existing `PreToolUse` hook, the Trunk `pre_build` hook), not new infrastructure.

The recommended path is four incremental, independently-shippable items in priority order: (1) a **leptosfmt** format gate, (2) the **Playwright MCP** server for UI testing, (3) an authored **`auditing-wasm-size`** skill (twiggy + wasm-opt), and (4) an authored **`checking-i18n-keys`** skill for `leptos-fluent`. Full details, copy-pasteable setup, and the prioritized roadmap are in the **Research Synthesis & Recommendations** section at the end.

---

<!-- Content will be appended sequentially through research workflow steps -->

## Technical Research Scope Confirmation

**Research Topic:** Claude Code Agent Skills for Rust/Leptos/Trunk/WASM development (peach-web)
**Research Goals:** Find specific installable or authorable Claude Code Agent Skills, plugins, MCP servers, and slash-commands that accelerate this CSR Leptos/Trunk/WASM project — including skills that wrap concrete tooling like leptosfmt and twiggy.

**Technical Research Scope:**

- Existing Claude Code Skills & plugins — official + community, Rust/Leptos-specific
- MCP servers relevant to the stack — LSP/rust-analyzer, crates.io/docs.rs, browser-driving for WASM UI tests
- Authorable skill opportunities (gap analysis) — leptosfmt gate, twiggy/wasm-opt size audit, wasm-bindgen-test runner, leptos-fluent i18n checker, Leptos component scaffolder
- Authoring mechanics & best practices — current SKILL.md format, .claude/skills/ layout, allowed-tools, hooks vs skills
- Fit & verification — CSR + Trunk suitability, rule out SSR-only tooling

**Research Methodology:**

- Current web data with rigorous source verification
- Multi-source validation for critical technical claims
- Confidence level framework for uncertain information
- Comprehensive technical coverage with skill-authoring-specific insights

**Scope Confirmed:** 2026-06-21

## Skill & Tooling Landscape Analysis

_Adapted from the generic "technology stack" template to fit the actual research topic: the Claude Code skill/plugin/MCP ecosystem and the stack-specific tooling worth wrapping. All claims verified against current public sources (June 2026)._

### Skill Authoring Format (the "language")

Claude Code Agent Skills are folders containing a `SKILL.md` file with YAML frontmatter plus Markdown instructions. Frontmatter fields are all optional except `description` (recommended so the model knows when to auto-invoke). Relevant fields:

- `name`, `description` — discovery + auto-invocation trigger
- `disable-model-invocation: true` — make it explicit-only (slash-command style), no auto-trigger
- `allowed-tools` — grants the named tools without per-use approval **while the skill is active**

**Confidence: High.** **Caveat to record:** `allowed-tools` is honored by the **Claude Code CLI** but **not** by the Agent SDK — a documented inconsistency (GitHub issue #18737). For a CLI-driven repo like peach-web this is fine, but skills meant to be portable shouldn't rely on it.
_Sources: https://code.claude.com/docs/en/skills · https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices · https://github.com/anthropics/claude-code/issues/18737_

### Distribution & Discovery (the "ecosystem")

- **Official + community marketplaces** — Anthropic maintains `claude-plugins-official` (curated) and `claude-plugins-community` (public submissions after review). Installed via `/plugin marketplace add` then `/plugin install`.
- **Canonical awesome-lists** — `hesreallyhim/awesome-claude-code`, `travisvn/awesome-claude-skills`, `ComposioHQ/awesome-claude-skills` for hand-curated discovery.
- **`obra/superpowers`** — the most-cited general skills *framework* (TDD RED-GREEN-REFACTOR, `/brainstorm`, `/write-plan`, `/execute-plan`, subagent-driven dev, code-review skills). Installed via `/plugin marketplace add obra/superpowers-marketplace`. Process/methodology, not Rust-specific — overlaps somewhat with your existing BMAD setup, so adopt selectively.

_Sources: https://github.com/travisvn/awesome-claude-skills · https://github.com/obra/superpowers · https://claudemarketplaces.com/_

### Stack-Specific Building Blocks (what skills would orchestrate)

**Rust LSP / code intelligence**
- **`zircote/rust-lsp`** — Claude Code plugin wrapping rust-analyzer LSP + 16 quality/security hooks + a `/setup` wizard, and integrations for clippy, rustfmt, cargo-audit/deny/outdated/machete/udeps/semver-checks/geiger/expand/**bloat**/mutants. **No mention of custom formatters (leptosfmt) or WASM targets** — a gap for your project.
- **`dexwritescode/rust-mcp`** — an MCP server exposing rust-analyzer over LSP with ~19 tools (symbol nav, diagnostics, refactoring, struct/enum/test generation, type hierarchy). Useful as the backend a skill calls.

**Formatting** — **`leptosfmt`** (bram209) is the dedicated `view!` macro formatter; configurable via `leptosfmt.toml` (`max_width`, `tab_spaces`, `macro_names`, etc.), runs as CLI with `-r` for rustfmt integration, and integrates with rust-analyzer via a `rust-analyzer.toml`. Confirmed actively the standard solution. **No existing Claude skill wraps it → authoring opportunity.**

**WASM size** — **`twiggy`** (AlexEne) is the call-graph code-size profiler (retained size, "why is this here"); **`wasm-opt`** (Binaryen) is the post-build optimizer (often 50%+ reduction at `opt-level="z"`); **`cargo-bloat`** for crate/function attribution. Trunk can run `wasm-opt` natively. **No existing Claude skill ties these into a size-audit loop → authoring opportunity.**

**Browser testing for the UI** — the official **Playwright MCP** (`@playwright/mcp`, Microsoft) gives Claude real browser control (chromium/firefox/webkit, headless-capable) via the accessibility tree. This is the practical path to exercising your IndexedDB/audio/MIDI UI that `cargo test` can't reach — complementary to your existing `wasm-bindgen-test`.

_Sources: https://github.com/zircote/rust-lsp · https://github.com/dexwritescode/rust-mcp · https://github.com/bram209/leptosfmt · https://github.com/AlexEne/twiggy · https://rustwasm.github.io/book/reference/code-size.html · https://playwright.dev/docs/getting-started-mcp_

### Already Present in This Repo (verified in `.claude/settings.json`)

Before recommending anything, the repo's existing config was inspected. peach-web **already has**:

- **Built-in LSP tool enabled** — `"env": { "ENABLE_LSP_TOOL": "1" }` activates Claude Code's native `LSP` tool.
- **Official rust-analyzer LSP plugin enabled** — `"enabledPlugins": { "rust-analyzer-lsp@claude-plugins-official": true }`. This is exactly the "installable today" rust-analyzer item — **already covered, do not re-recommend**.
- **rustfmt format-gate hook** — a `PreToolUse`/Bash hook runs `rustfmt` on staged `*.rs` files and re-stages them. This is the precise pattern a `leptosfmt` gate would extend (rustfmt skips `view!` macro bodies).
- **cargo-husky** git hooks (from `Cargo.toml` dev-deps) as a second safety net.

**Implication:** rust-analyzer LSP coverage is solved. Net-new value lies in the gaps the LSP plugin explicitly does *not* cover — `view!`-macro formatting, WASM size, i18n keys, and browser-level UI testing.

### Landscape Assessment

- **Already in place — exclude from recommendations:** built-in LSP tool + official rust-analyzer LSP plugin, rustfmt pre-Bash format hook, cargo-husky hooks.
- **Mature & installable, not yet present:** Playwright MCP (browser UI testing), the marketplace/awesome-list discovery path.
- **Strong tools, no skill wrapper yet (gaps to author):** `leptosfmt` formatter-gate, `twiggy`/`wasm-opt` size-audit, `leptos-fluent` i18n-key checker — these are the highest-leverage custom skills for *this* repo and the focus of later synthesis steps.
- **Rule out:** SSR-only build orchestration (`cargo-leptos`) — does not fit your CSR + Trunk setup.

**Overall confidence: High** on format/ecosystem/tooling existence; **Medium** on exact current versions and plugin maintenance status (to spot-check during deeper steps).

## Integration Patterns Analysis

_Reinterpreted for this topic: not network APIs, but how each candidate integrates into peach-web's existing automation surfaces — Claude **skills**, Claude **hooks**, **MCP** servers, **Trunk** pre-build hooks, and **git/cargo-husky** hooks._

### The Surface-Selection Rule (skill vs hook vs MCP)

The decisive distinction from current docs: **hooks fire on lifecycle events deterministically and can block (exit code 2); skills fire probabilistically when the model judges them relevant and can be skipped.**

- **Must always happen (formatting, safety gates) → hook.** Cannot be skipped.
- **Judgement-based procedure the model invokes when relevant (audit, scaffold, diagnose) → skill.**
- **External capability / live data / stateful tool (rust-analyzer, a browser) → MCP server**, which a skill or the model then drives.
- **Best setups combine them:** a skill gathers/decides, a hook enforces the floor.

_Sources: https://code.claude.com/docs/en/skills · https://www.mindstudio.ai/blog/claude-code-skills-vs-hooks-difference · https://dev.to/rikuq/claude-code-hooks-vs-skills-when-to-use-which-ple_

### MCP Integration Mechanics (for this repo)

MCP servers attach at three scopes; precedence **local > project > user**:

- **Project scope → `.mcp.json` at repo root, committed** — team-standard tooling. Best fit for anything the whole project should share (e.g. Playwright MCP, a rust-analyzer MCP if adopted).
- **Local scope** — `~/.claude.json` under the project path, private/experimental.
- **User scope** — global across all your projects.

peach-web currently has **no `.mcp.json`** (the file is empty), so project-scoped MCP servers are an unused surface. The rust-analyzer capability is already provided via the *plugin* path instead (`enabledPlugins`), which is a valid alternative to an MCP server.
_Source: https://code.claude.com/docs/en/mcp_

### Per-Candidate Integration Mapping

| Candidate | Right surface | How it wires into peach-web |
|---|---|---|
| **rust-analyzer LSP** | Plugin (✅ already enabled) + native `LSP` tool | No action — already integrated via `enabledPlugins` + `ENABLE_LSP_TOOL=1`. |
| **`leptosfmt` format gate** | **Hook (enforce) + rust-analyzer integration (author DX)** | Extend the **existing** `PreToolUse` rustfmt hook to also run `leptosfmt` on staged `*.rs`; add `rust-analyzer.toml` with `overrideCommand = ["leptosfmt","--stdin","--rustfmt"]` for in-editor formatting; `leptosfmt --check` in CI. |
| **`twiggy`/`wasm-opt` size audit** | **Skill (judgement-based)** | A `/wasm-size-audit` skill that builds release WASM, runs `twiggy top`/`wasm-opt`, and reports regressions. Not a hook — too slow/contextual to run on every event. Optional: a CI size-budget check. |
| **`leptos-fluent` i18n key checker** | **Hook (fast, deterministic) or Skill** | Validate that every fluent key referenced in code exists in the JSON locale files (and flag orphans). Deterministic → could be a lightweight pre-commit/cargo-husky check; richer cross-locale diffing → skill. |
| **Playwright MCP (UI testing)** | **MCP server, project scope (`.mcp.json`)** | Add `@playwright/mcp` to a committed `.mcp.json`; a skill drives it to exercise IndexedDB/audio/MIDI flows `wasm-bindgen-test` can't reach end-to-end. |
| **`obra/superpowers`** | Plugin marketplace | Optional; overlaps BMAD. Cherry-pick individual skills rather than wholesale install. |

### Integration with Existing Pipeline

peach-web already has three relevant automation layers the above must cooperate with:

1. **Claude `PreToolUse` Bash hook** → rustfmt on staged `*.rs` (the natural host for the leptosfmt gate).
2. **Trunk `[[hooks]]` pre_build** → builds `synth-worklet` WASM + conditional copy (the natural host for a `wasm-opt` size step).
3. **cargo-husky** user-hooks → git-level safety net (alternative host for the i18n check).

**Key insight:** most high-value additions are **extensions of hooks you already run**, not new infrastructure. The leptosfmt gate slots into surface (1); a `wasm-opt` pass slots into surface (2). Only Playwright MCP introduces a genuinely new surface (`.mcp.json`).

**Confidence: High** on surface-selection and the leptosfmt/MCP mechanics (verified against docs + the leptosfmt README, which confirms `--check` exits 1 on diff). **Medium** on the exact shape of the i18n checker (depends on how `leptos-fluent` resolves keys in this repo — to inspect during implementation).

## Architectural Patterns and Design

_Reinterpreted for this topic: the architecture of a well-built Claude Code skill, and how that anatomy maps onto peach-web's candidate skills. Verified against Anthropic's official skill-authoring best-practices doc._

### Skill Architecture Patterns

**Progressive disclosure is the central pattern.** Only `name` + `description` are pre-loaded into the system prompt; `SKILL.md` is read when the skill triggers; bundled files are read only when referenced. Design implications:

- **`description` is the trigger surface** — it must state *what it does AND when to use it*, in third person, with concrete keywords. This is what makes auto-invocation fire (or not).
- **Keep `SKILL.md` body < 500 lines.** Overflow → split into sibling files linked **one level deep** (Claude partial-reads deeply-nested references and gets incomplete info).
- **Reference files > 100 lines need a table of contents** so partial reads still reveal scope.
- **No token penalty for bundled files** until read — bundle generously, link selectively.

_Source: https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices_

### Design Principles and Best Practices

- **Concise is key** — "the context window is a public good." Don't explain what Claude already knows (e.g. what WASM is); only add project-specific context.
- **Degrees of freedom match task fragility** — high freedom (prose steps) for judgement tasks like a size audit; **low freedom (run exactly this script, don't add flags)** for fragile/deterministic ops like a format gate or a release build.
- **Prefer scripts for deterministic operations** — ship `validate_i18n.sh` rather than asking Claude to regenerate the logic each time: more reliable, token-saving, consistent. Make execution intent explicit ("Run X" vs "Read X for reference").
- **Gerund naming** — `formatting-leptos-views`, `auditing-wasm-size`, `checking-i18n-keys`. **`name` cannot contain "claude"/"anthropic"** or uppercase.
- **MCP tool references must be fully qualified** — `playwright:browser_navigate`, not `browser_navigate`.
- **Avoid time-sensitive content** and offering too many options (give one default + escape hatch).

### Applied Anatomy — peach-web Candidate Skills

```text
.claude/skills/
├── formatting-leptos-views/
│   └── SKILL.md           # low-freedom: "run leptosfmt --check", points at hook
├── auditing-wasm-size/
│   ├── SKILL.md           # workflow + checklist: build → twiggy → wasm-opt → report
│   └── scripts/
│       └── wasm_size.sh   # deterministic: release build + twiggy top + wasm-opt -Oz
└── checking-i18n-keys/
    ├── SKILL.md           # plan-validate pattern
    └── scripts/
        └── validate_i18n.sh   # diff code-referenced keys vs fluent JSON, exit 1 on orphans
```

- **`formatting-leptos-views`** — *low freedom*. Body is short: invoke `leptosfmt --check`, explain it complements (not replaces) rustfmt, note the hook/`rust-analyzer.toml` integration. No bundled scripts needed.
- **`auditing-wasm-size`** — *medium/high freedom + workflow pattern*. Use the **checklist workflow** (build → `twiggy top` → `wasm-opt` → compare to budget → report). Ship `scripts/wasm_size.sh` as a deterministic helper so the audit is reproducible; SKILL.md interprets the output.
- **`checking-i18n-keys`** — *plan-validate-execute*. A verbose `validate_i18n.sh` (specific error messages: "key X referenced in src/… missing from en.json") gives a machine-verifiable feedback loop.

### Evaluation & Iteration Architecture

The doc prescribes **evaluation-driven development**: before writing prose, (1) run the task *without* a skill and capture failures, (2) build ~3 eval scenarios, (3) baseline, (4) write minimal instructions, (5) iterate. And the **Claude-A/Claude-B loop**: one instance authors the skill, a fresh instance uses it; refine from observed gaps. Test across Haiku/Sonnet/Opus if portability matters.

**For peach-web:** the highest-value skills (`auditing-wasm-size`, `checking-i18n-keys`) are exactly the kind with a **deterministic verifier**, so they fit the plan-validate pattern cleanly and are easy to eval (does the script catch a deliberately broken key / a size regression?).

**Confidence: High** — sourced directly from the official authoring best-practices doc; the applied anatomy is a design proposal to validate during implementation (Step 5).

## Implementation Approaches and Technology Adoption

_Concrete, repo-tied setup for each recommendation. Commands and config verified against current sources (June 2026). Snippets are starting points to validate, not blind-paste._

### Adoption Strategy

**Incremental, not big-bang.** Each item is independently shippable and reversible; adopt in priority order (see Step 6 roadmap). The two off-the-shelf installs (leptosfmt tooling, Playwright MCP) come first because they're low-risk; the authored skills follow. No item blocks another.

### Tooling Installation

```bash
# Formatter for view! macros (CLI + rust-analyzer integration)
cargo install leptosfmt

# WASM code-size profiler
cargo install twiggy

# wasm-opt (Binaryen) — Trunk runs it automatically on the main bundle in --release;
# install standalone only if you also want to optimize the synth-worklet wasm:
#   macOS:  brew install binaryen
```

_Sources: https://github.com/bram209/leptosfmt · https://github.com/AlexEne/twiggy · https://trunk-rs.github.io/trunk/guide/assets/index.html_

### Item 1 — leptosfmt format gate (extends existing rustfmt hook)

`leptosfmt.toml` at repo root (align with the project's rustfmt defaults):

```toml
max_width = 100
tab_spaces = 4
```

`rust-analyzer.toml` at repo root — make in-editor format run leptosfmt then rustfmt:

```toml
[rustfmt]
overrideCommand = ["leptosfmt", "--stdin", "--rustfmt"]
```

Extend the **existing** `PreToolUse` hook in `.claude/settings.json` (currently rustfmt-only) to also run leptosfmt on the same staged files:

```sh
staged=$(git diff --cached --name-only --diff-filter=d -- '*.rs')
if [ -n "$staged" ]; then
  echo "$staged" | xargs rustfmt
  echo "$staged" | xargs leptosfmt        # formats view! macro bodies rustfmt skips
  echo "$staged" | xargs git add
fi
```

CI gate (non-mutating): `leptosfmt --check .` (exits 1 on diff — confirmed in README).

### Item 2 — Playwright MCP (browser UI testing)

```bash
claude mcp add playwright npx @playwright/mcp@latest --scope project
```

This writes a **project-scoped** entry to `.mcp.json` (currently empty), committed for the team. A driving skill references tools as `playwright:browser_navigate` (fully-qualified). Use it to exercise IndexedDB/audio/MIDI flows end-to-end that `wasm-bindgen-test` can't.
_Source: https://www.npmjs.com/package/@playwright/mcp_

### Item 3 — `auditing-wasm-size` skill (twiggy + wasm-opt)

`scripts/wasm_size.sh` (deterministic helper, low "voodoo constant" risk):

```sh
#!/bin/sh
# Build the app's release wasm via Trunk, then profile + size-check.
set -e
trunk build --release
WASM=$(ls dist/*_bg.wasm | head -n1)
echo "== size =="; ls -lh "$WASM"
echo "== twiggy top =="; twiggy top -n 20 "$WASM"
echo "== twiggy monos (generic bloat) =="; twiggy monos "$WASM" | head -n 20
```

SKILL.md uses the **checklist workflow** (build → `twiggy top` → identify culprits → consider `wasm-opt -Oz` / code change → report). Trunk already applies `wasm-opt` to the main bundle in release; the `synth-worklet` (built manually in `Trunk.toml`'s `pre_build` hook) is the candidate for an explicit `wasm-opt -Oz` step if its size matters.

### Item 4 — `checking-i18n-keys` skill (leptos-fluent)

`scripts/validate_i18n.sh` — verbose, machine-verifiable (plan-validate pattern). Diffs fluent keys referenced in `src/**` against the JSON locale files used by `leptos-fluent`, reporting both missing keys (used-but-undefined) and orphans (defined-but-unused) with file/line context. Exact key-extraction depends on how this repo calls the `leptos-fluent` macros — **inspect `web/src` + the locale JSON layout during implementation** before finalizing the grep/extraction logic.

### Testing & Quality Assurance

- **leptosfmt gate** — verifiable by deliberately mis-indenting a `view!` and confirming the hook reformats / `--check` fails.
- **wasm-size skill** — eval: does it surface a deliberately-added fat dependency in `twiggy top`?
- **i18n skill** — eval: does `validate_i18n.sh` catch a deliberately-removed key and a deliberately-orphaned one?
- All three fit the **eval-driven, Claude-A/Claude-B** loop from Step 4.

### Risk Assessment and Mitigation

| Risk | Mitigation |
|---|---|
| `allowed-tools` not honored under SDK | Repo is CLI-driven; acceptable. Don't rely on it for portable skills. |
| leptosfmt reformats unexpectedly / churns diffs | Land formatting in one isolated commit; pin `leptosfmt.toml` to rustfmt-aligned values. |
| Playwright MCP network/sandbox friction | `.claude/settings.json` sandbox already gates network; add only needed hosts; run headless in CI. |
| i18n extraction brittle vs macro usage | Inspect actual `leptos-fluent` call sites first; start as a warn-only check before making it blocking. |
| Tool/version drift | Pin tool versions; treat install commands as current-as-of 2026-06. |

**Confidence: High** on install commands and the hook/MCP/leptosfmt mechanics (verified). **Medium** on the i18n extraction specifics and exact synth-worklet wasm-opt payoff (both require inspecting repo internals during implementation).

---

# Skills That Fit peach-web: A Targeted Claude Code Skill & Tooling Strategy

## Executive Summary

peach-web is a single-developer, CSR Leptos/Trunk/WASM project with mature build hygiene (size-optimized release profile, rustfmt format-gate, cargo-husky hooks) and — as this research surfaced — **rust-analyzer LSP already wired in two ways**: the native Claude Code `LSP` tool (`ENABLE_LSP_TOOL=1`) and the official `rust-analyzer-lsp` plugin. That changes the question from "what should I install" to "what do those layers *not* cover." The answer is four things: formatting inside the `view\!` macro (rustfmt structurally skips it), WASM binary size, i18n-key integrity across `leptos-fluent` locales, and end-to-end browser testing of audio/MIDI/IndexedDB flows that `wasm-bindgen-test` can't fully reach.

The strategic insight is that the **right surface differs per need**, and most needs attach to automation peach-web already runs. Formatting and i18n checks are deterministic and must-always-run → **hooks**. Size auditing is judgement-based and periodic → an **authored skill**. Browser control is an external capability → an **MCP server** (the one genuinely new surface, since `.mcp.json` is currently empty). Only two off-the-shelf installs are needed (leptosfmt tooling, Playwright MCP); the two highest-leverage custom skills both have **deterministic verifiers**, making them easy to build and evaluate via Anthropic's recommended eval-driven, Claude-A/Claude-B authoring loop.

The result is a low-risk, incremental adoption path — four independent items, none blocking another, each reversible — that closes the exact gaps the existing tooling leaves open.

## Table of Contents

1. Research scope and methodology — *see "Technical Research Scope Confirmation"*
2. Skill & tooling landscape; what's already present — *see "Skill & Tooling Landscape Analysis"*
3. Integration patterns: skill vs hook vs MCP — *see "Integration Patterns Analysis"*
4. Skill-authoring architecture — *see "Architectural Patterns and Design"*
5. Concrete implementation & install — *see "Implementation Approaches and Technology Adoption"*
6. Synthesis: prioritized roadmap and recommendations *(this section)*
7. Source documentation and confidence
8. Conclusion and next steps

## Prioritized Roadmap

| # | Item | Surface | Effort | Value | Off-the-shelf? |
|---|------|---------|--------|-------|----------------|
| **P0** | **leptosfmt format gate** | Hook + rust-analyzer | Low | High (daily) | Tool yes, wiring no |
| **P1** | **Playwright MCP** UI testing | MCP (`.mcp.json`) | Low | High (unlocks audio/MIDI/IndexedDB e2e) | Yes |
| **P2** | **`auditing-wasm-size`** skill | Authored skill + script | Medium | Medium (periodic) | No (author) |
| **P3** | **`checking-i18n-keys`** skill | Authored hook/skill + script | Medium | Medium (prevents i18n regressions) | No (author; inspect repo first) |
| **opt** | Cherry-pick `obra/superpowers` skills | Plugin | Low | Situational (overlaps BMAD) | Yes |

**Sequencing rationale:** P0 first — smallest change, highest daily payoff, and it simply extends the rustfmt hook you already run. P1 next — a single `claude mcp add` command unlocks a whole testing capability your current setup lacks. P2 and P3 are authored skills (more effort) delivering periodic rather than per-edit value; P3 is last because it requires inspecting the actual `leptos-fluent` call sites before the extraction logic can be finalized.

## Strategic Recommendations

1. **Adopt the leptosfmt gate now (P0).** Install `leptosfmt`, add `leptosfmt.toml` + `rust-analyzer.toml`, extend the existing `PreToolUse` hook, and add `leptosfmt --check .` to CI. Land the initial reformat as one isolated commit to avoid diff churn.
2. **Add Playwright MCP at project scope (P1).** `claude mcp add playwright npx @playwright/mcp@latest --scope project`, committed in `.mcp.json`. This is your path to testing the browser-only behaviour (Web Audio, MIDI, IndexedDB) that unit tests can't exercise.
3. **Author `auditing-wasm-size` (P2)** as a checklist-workflow skill wrapping a deterministic `wasm_size.sh` (trunk build → twiggy → wasm-opt). It directly serves the size-consciousness already evident in your release profile.
4. **Author `checking-i18n-keys` (P3)** after inspecting `web/src` + locale JSON; start warn-only, then make it a blocking pre-commit check once stable.
5. **Do not re-install rust-analyzer or adopt `cargo-leptos`.** The former is already covered; the latter is SSR-only and wrong for your CSR+Trunk build.
6. **Build skills the recommended way:** eval-first (3 scenarios per skill), Claude-A authors / Claude-B tests, gerund names (`formatting-leptos-views`, etc.), `SKILL.md` < 500 lines, references one level deep.

## Source Documentation and Confidence

**Primary sources (verified June 2026):**

- Claude Code skills & authoring: https://code.claude.com/docs/en/skills · https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices
- `allowed-tools` CLI/SDK inconsistency: https://github.com/anthropics/claude-code/issues/18737
- MCP setup & scopes: https://code.claude.com/docs/en/mcp
- Skill/plugin ecosystem: https://github.com/travisvn/awesome-claude-skills · https://github.com/obra/superpowers · https://claudemarketplaces.com/
- Rust LSP options: https://github.com/zircote/rust-lsp · https://github.com/dexwritescode/rust-mcp
- leptosfmt (incl. `--check`, rust-analyzer integration): https://github.com/bram209/leptosfmt
- WASM size tooling: https://github.com/AlexEne/twiggy · https://rustwasm.github.io/book/reference/code-size.html
- Trunk asset/wasm-opt config: https://trunk-rs.github.io/trunk/guide/assets/index.html
- Playwright MCP: https://playwright.dev/docs/getting-started-mcp · https://www.npmjs.com/package/@playwright/mcp
- Hooks vs skills: https://www.mindstudio.ai/blog/claude-code-skills-vs-hooks-difference

**Confidence levels:**

- **High:** skill/hook/MCP format and surface-selection; rust-analyzer already present in this repo (verified in `.claude/settings.json`); leptosfmt `--check` behaviour and rust-analyzer integration; install commands; the existence/role of twiggy, wasm-opt, Playwright MCP.
- **Medium:** exact maintenance status/versions of third-party plugins (`zircote/rust-lsp`, `dexwritescode/rust-mcp`); the precise i18n key-extraction logic (depends on this repo's `leptos-fluent` usage); the size payoff of an explicit wasm-opt pass on the synth-worklet.

**Limitations:** Web search is US-region and point-in-time; plugin ecosystems move fast — re-verify versions at adoption. The two authored skills require reading repo internals (`web/src`, locale JSON, synth-worklet build output) before their scripts are finalized.

## Conclusion and Next Steps

The most useful outcome of this research was a correction: peach-web is further along than a generic "add Rust tooling" recommendation assumes — rust-analyzer LSP and a rustfmt gate are already in place. The genuine, high-leverage opportunities are narrow and specific, and three of the four attach to automation surfaces the project already operates.

**Immediate next step:** implement **P0 (the leptosfmt gate)** — it's a small, reversible change with daily payoff and an obvious home in the existing hook. If desired, this can be driven via `/bmad-quick-dev` or a dedicated story, followed by `/simplify` per project convention. **P1 (Playwright MCP)** is a one-command follow-up. The two authored skills (P2/P3) are natural candidates for a short skill-authoring session using the eval-driven loop documented above.

---

**Technical Research Completion Date:** 2026-06-21
**Research Type:** technical
**Source Verification:** all claims cited with current (June 2026) sources
**Overall Confidence:** High on format/ecosystem/integration mechanics; Medium on third-party plugin maintenance and repo-specific i18n details

_This document is an authoritative reference for selecting and authoring Claude Code skills tailored to peach-web's Rust/Leptos/Trunk/WASM stack._

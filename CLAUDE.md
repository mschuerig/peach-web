# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**peach-web** is a Rust/Leptos ear-training web app using BMAD v6.8.0 for AI-orchestrated development. The codebase is a Cargo workspace with two crates (`domain/` for pure Rust logic, `web/` for Leptos CSR + browser APIs) built via Trunk to WASM. BMAD agents, workflows, and structured artifact generation drive the planning and implementation process.

User: Michael | Language: English | Skill level: intermediate

## Architecture

### Module Structure

```
_bmad/
├── _config/          # Installer-managed manifest + assembled CSVs
├── _memory/          # Persistent context sidecars (tech-writer, storyteller)
├── custom/           # Project-local config + customization overrides
├── core/             # Framework core: BMad Master agent, party-mode, workflow executor
├── bmm/              # Build Master Module: project lifecycle agents + dev workflows
├── bmb/              # Builder Module: meta-system for creating new agents/workflows/modules
├── cis/              # Creative Intelligence Suite: brainstorming, design thinking, innovation
└── tea/              # Test Architecture Enterprise: test design, automation, CI/CD, ATDD
```

### Output Structure

- `_bmad-output/` — generated planning + implementation artifacts (current default since 6.6.0)
- `docs/` — project knowledge base read by BMAD agents:
  - `arc42-architecture.md`, `project-context.md`, `pre-existing-findings.md`, `future-work.md`
  - `planning-artifacts/`, `implementation-artifacts/`, `ios-reference/` (legacy artifact dirs from v6.0.x)

### Configuration

- Module configs: `_bmad/<module>/config.yaml` (loaded at agent activation, MANDATORY step 2)
- Manifest: `_bmad/_config/manifest.yaml` (installer-managed; never hand-edit unless intentionally bypassing the installer)
- Assembled CSVs: `_bmad/_config/*-manifest.csv` (regenerated on every install)
- Local overrides: `_bmad/custom/config.toml` (team, committed) and `_bmad/custom/config.user.toml` (personal, gitignored)

## Workflow Execution Model

Workflows are executed via `_bmad/core/tasks/workflow.xml`:

1. **Load**: Read workflow.yaml, resolve variables from config, load instructions
2. **Execute**: Process each step in exact numerical order — never skip steps
3. **Output**: At `template-output` tags, save content and wait for user confirmation before proceeding
4. **YOLO mode**: Skips confirmations, auto-simulates expert discussions

Critical rules:
- Always read COMPLETE workflow files (never use offset/limit)
- Steps are MANDATORY and execute in exact order
- Save to output file after every `template-output` tag
- `[a] Advanced Elicitation` is available at template-output checkpoints

## Interacting with BMAD

All BMAD functionality is accessible via slash commands (skills) in `.claude/skills/`. Key workflows by phase:

**Analysis**: `/bmad-product-brief`, `/bmad-domain-research`, `/bmad-market-research`, `/bmad-technical-research`
**Planning**: `/bmad-create-prd`, `/bmad-create-ux-design`, `/bmad-create-architecture`, `/bmad-create-epics-and-stories`, `/bmad-validate-prd`, `/bmad-check-implementation-readiness`
**Implementation**: `/bmad-create-story`, `/bmad-dev-story`, `/bmad-sprint-planning`, `/bmad-sprint-status`, `/bmad-quick-dev`, `/bmad-correct-course`, `/bmad-retrospective`
**Quality**: `/bmad-code-review`, `/bmad-testarch-test-design`, `/bmad-testarch-atdd`, `/bmad-testarch-ci`, `/bmad-testarch-automate`, `/bmad-testarch-framework`, `/bmad-testarch-nfr`, `/bmad-testarch-trace`, `/bmad-testarch-test-review`
**Utilities**: `/bmad-help` (context-aware next steps), `/bmad-party-mode` (multi-agent discussions), `/bmad-document-project`, `/bmad-generate-project-context`, `/bmad-checkpoint-preview`

## Development Skills

Use these skills at the appropriate moments during development:

- `/bmad-code-review` — Run after implementing stories or significant changes for multi-layer adversarial review (Blind Hunter, Edge Case Hunter, Acceptance Auditor)

## Agent Conventions

- Agents have persona-driven identities with specific roles and communication styles
- Menu-based interfaces with numbered items and fuzzy command matching
- Agents must load module config at activation (step 2, non-negotiable)
- Resources are loaded at runtime, never pre-loaded

### Code Quality

- `/simplify` — **Mandatory.** After any code changes are accepted, always run `/simplify` before considering the task complete. This applies to every workflow: BMAD stories, quick dev, ad-hoc fixes, refactors.

## Documentation Standards

- Strict CommonMark specification compliance
- ATX-style headers only (`#`), fenced code blocks with language identifiers
- Active voice, present tense, task-oriented
- NO time estimates unless explicitly requested
- Mermaid diagrams: valid v10+ syntax, 5-10 nodes ideal, max 15

---
type: migration
title: "BMad Method v6 → v7: peach-web planning and implementation artifacts"
status: done
created: 2026-12-16
---

# BMad Method v6 → v7 migration — peach-web

Migration file: `.claude/skills/bmod-method/migration-1.toml` (method 7.2.1).
Backup: `.v6-v7-migration-backup-20261216-1957/` — `_bmad/` from the `bmad setup` cleanup plus the whole `docs/` tree (131 files, verified with `diff -rq`); its `.gitignore` holds `*`, never staged.
Source folders, read from the backup's v6 config (setup had already removed the keys): `core.output_folder = docs`, `planning_artifacts = docs/planning-artifacts`, `implementation_artifacts = docs/implementation-artifacts`.

## Questions and answers

| Question | Answer | Reason |
|---|---|---|
| Planning content is `docs/planning-artifacts/` (PRD, architecture, UX spec, `epics.md`, readiness report, 6 research reports); implementation content is `docs/implementation-artifacts/` (`sprint-status.yaml`, 87 story files, the epic 8 retro, `deferred-work.md`, 18 standalone quick-flow specs). Right, and any elsewhere? | Yes; none elsewhere | Default accepted 2026-12-16 |
| Other repositories, or a separate history for the planning files? (`workspace`) | No | `repo_topology = monorepo`; peach-ios keeps its own v6 planning |
| Fold unstarted stories' files into their entries? | Yes | 20-1 and 20-2 (`backlog`, files say `pending`); never started, still valid (see Notes) |
| Stories in review: finish in v6 first? | No — 9-1 becomes `done` | Implemented 2026-03-07 (9f087e1), shipped; the deployed app works (decision B) |
| Epics 19, 21, 23: all stories done, epic still `in-progress` | `done` | Decision A |
| Story 8-8 (abandoned; tracking `done  # abandoned — issues addressed in 8-9`, file `review`) | `dropped` | Decision C |
| Cross-reference epic 20 / story 20-1 and PEF-052 | Yes | Decision D: same duplicated session-driver scaffold |
| 18 standalone quick-flow specs (all finished) | Move unchanged to `archive-v6/` | Decision E (a): build history, no future build input |
| Epic 23 has no `epics.md` section | Envelope written from story 23-1 and its tracking line | Default |
| Epic `Done when` lines | Written from each epic's requirements; reviewed in bulk at the end | Default |
| Commits | One per step 7–14 on `main`; backup never staged; never pushed | Repo convention |

## Git history check (asked by the user)

- `sprint-status.yaml` and `epics.md` were last changed 2026-03-27. All 85 stories outside epic 20 have commits naming them (create / implement / review), last 22.4 and 23.1 on 2026-03-27. Every story file's `Status:` matches the tracking except 8-8 (above) and 20-1/20-2 (`pending` = backlog).
- 62 later commits are not stories: ~13 code changes (most with a quick-flow spec), the July findings catalog, tooling, CI, the iOS 87.1 port. None implements a planned story.
- Epic 20 was never started: 20-1 is still open (= PEF-052); 20-2 is still open (`WelfordAccumulator::update()` and `MetricPoint::new()` guard with `debug_assert!` only).

## Inventory and destinations

`detect` signals matched: `epics.md` in the planning folder; `sprint-status.yaml` in the implementation folder; classic v6 story files `<N>-<M>-<slug>.md` (`Status:` line); one `spec-<slug>.md` with `route:` frontmatter (a loose 6.x build record). No dated run folders, no `specs/`, no pre-release spec folders, no `stories.yaml`.

| Source | Destination |
|---|---|
| `docs/planning-artifacts/` (folder) | renamed to `docs/initiative-peach-web/` |
| `prd.md` | `initiative-peach-web/prd-peach-web/prd-peach-web.md` |
| `architecture.md` | `initiative-peach-web/architecture-peach-web/architecture-peach-web.md` |
| `ux-design-specification.md` | `initiative-peach-web/ux-design-specification/ux-design-specification.md` |
| `implementation-readiness-report-2026-03-03.md` | `initiative-peach-web/implementation-readiness-report-2026-03-03/` (same file name) |
| `research/<stem>.md` (6 reports) | `initiative-peach-web/<stem>/<stem>.md` each; empty `research/` removed |
| `epics.md` | read → ticket tree; then `initiative-peach-web/archive-v6/epics.md` |
| `sprint-status.yaml` | read → statuses; then `initiative-peach-web/archive-v6/sprint-status.yaml` (no `action_items`) |
| 87 story files | 85 plans in their epic's `tickets/` folder; 20-1, 20-2 folded, files to `archive-v6/` |
| `epic-8-retro-2026-03-07.md` | `tickets/epic-fixes-improvements/epic-fixes-improvements-retrospective.md`; epic 8 Notes gets a `Retrospective:` line |
| `deferred-work.md` | `initiative-peach-web/deferred-work.md` unchanged |
| 17 `tech-spec-*.md` + `spec-readme-deployed-app-link.md` | `initiative-peach-web/archive-v6/` unchanged |
| `docs/implementation-artifacts/` | removed once empty |

Main files gain `type`, `title`, `created` frontmatter where missing (`created` from the document's own date, else its first commit date). No dated duplicates, so nothing goes to `archive/`. `backlog/` and `archive/` are created with `.gitkeep`.

## Ticket tree

Initiative envelope `initiative-peach-web/initiative-peach-web.md` from `bmad-agent-po/assets/ticket-template.md`: Description and Outcome from the PRD Executive Summary; Requirements `R1 (FR1)` … `R52 (FR52)`, one line per PRD FR in its words (so `R<n>` = `FR<n>`); Constraints from the PRD's NFRs and web requirements; Done when from the PRD Success Criteria; `sources:` the PRD; `companions:` architecture and UX spec.

Epic slugs are the titles in kebab-case without the number. `covers` comes from the `epics.md` FR coverage map (FR1–FR49, epics 1–6). FR50–FR52 (MIDI) are in no coverage map; epic 22's goal and story 22.4 name them, so epic 22 covers them. Epics 7–23 have no PRD FR otherwise; their Requirements lines come from each epic goal (`R<n> (parent —)`). Epic `after` only where `epics.md` states a prerequisite: 15 → 14; 16 → 15; 17 → 16; 18 → 17 (needs story 17.2); 19 → 17, 18; 20 → 17, 18; 21 → 18; 22 → 18, 21. All named epics are done, so none holds anything.

| id | epic folder | v6 status | v7 status | covers |
|---|---|---|---|---|
| 1 | `epic-core-comparison-training` — Core Comparison Training | done | done | R1, R3, R4, R5, R6, R7, R8, R21, R30, R31, R32, R34, R35, R36, R38, R41, R42, R43, R48 |
| 2 | `epic-training-customization` — Training Customization | done | done | R22, R23, R24, R25, R26, R27, R28, R29, R49 |
| 3 | `epic-perceptual-profile-visualization` — Perceptual Profile & Visualization | done | done | R16, R17, R18, R19, R20 |
| 4 | `epic-pitch-matching-training` — Pitch Matching Training | done | done | R9, R11, R12, R13, R14, R15, R33, R37, R44, R45 |
| 5 | `epic-interval-training-sound-quality` — Interval Training & Sound Quality | done | done | R2, R10 |
| 6 | `epic-offline-support-accessibility-polish-data-portability` — Offline Support, Accessibility Polish & Data Portability | done | done | R39, R40, R46, R47 |
| 7 | `epic-ios-parity-profile-ui-refresh` — iOS Parity — Profile & UI Refresh | done | done | — |
| 8 | `epic-fixes-improvements` — Fixes & Improvements | done | done | — |
| 9 | `epic-mobile-compatibility` — Mobile Compatibility | in-progress | done | — |
| 10 | `epic-ci-cd-pipeline-github-pages-deployment` — CI/CD Pipeline & GitHub Pages Deployment | done | done | — |
| 11 | `epic-ui-polish-sound-level` — UI Polish & Sound Level | done | done | — |
| 12 | `epic-profile-progress-charts` — Profile Progress Charts | done | done | — |
| 13 | `epic-chart-exploration-help` — Chart Exploration & Help | done | done | — |
| 14 | `epic-ios-terminology-alignment` — iOS Terminology Alignment | done | done | — |
| 15 | `epic-rhythm-discipline-foundation` — Rhythm Discipline Foundation | done | done | — |
| 16 | `epic-statistics-generalization` — Statistics Generalization | done | done | — |
| 17 | `epic-rhythm-offset-detection` — Rhythm Offset Detection | done | done | — |
| 18 | `epic-continuous-rhythm-matching` — Continuous Rhythm Matching | done | done | — |
| 19 | `epic-csv-v3-data-portability` — CSV V3 & Data Portability | in-progress | done | — |
| 20 | `epic-training-view-refactoring` — Training View Refactoring | backlog | (none) | — |
| 21 | `epic-rhythm-tap-latency-audio-doubling` — Rhythm Tap Latency & Audio Doubling | in-progress | done | — |
| 22 | `epic-midi-input-for-rhythm-training` — MIDI Input for Rhythm Training | done | done | R50, R51, R52 (from epic text; not in coverage map) |
| 23 | `epic-help-text-documentation-updates` — Help Text & Documentation Updates | in-progress | done | — |

### Entries and plans

Each story becomes an `[[entry]]` (`id` = story number, `type = "story"`, `hitl = false`, `risk = "low"`, `v6_key`); each build record becomes `story-<slug>-plan.md` beside its epic's `tickets.toml`, with the `epics.md` criteria merged in. Plan frontmatter: `ticket`, mapped `status`, build `type` (`feature` unless the story is a fix → `bugfix`, refactor → `refactor`, docs/CI → `chore`). No `baseline_revision`: v6 story files record none, and the migration never infers one from git.

¹ No `### Story` section in `epics.md`; the entry is written from the story file and flagged.

| v6 key | epic.entry | v6 status | v7 | file |
|---|---|---|---|---|
| `1-1-project-scaffold` | 1.1 | done | `done` | `story-project-scaffold-plan.md` |
| `1-2-domain-value-types-and-tuning-system` | 1.2 | done | `done` | `story-domain-value-types-and-tuning-system-plan.md` |
| `1-3-perceptual-profile-and-adaptive-algorithm` | 1.3 | done | `done` | `story-perceptual-profile-and-adaptive-algorithm-plan.md` |
| `1-4-app-shell-and-routing` | 1.4 | done | `done` | `story-app-shell-and-routing-plan.md` |
| `1-5-audio-engine-oscillator` | 1.5 | done | `done` | `story-audio-engine-oscillator-plan.md` |
| `1-6-comparison-session-state-machine` | 1.6 | done | `done` | `story-comparison-session-state-machine-plan.md` |
| `1-7-comparison-training-ui` | 1.7 | done | `done` | `story-comparison-training-ui-plan.md` |
| `1-8-persistence-and-profile-hydration` | 1.8 | done | `done` | `story-persistence-and-profile-hydration-plan.md` |
| `1-9-interruption-handling` | 1.9 | done | `done` | `story-interruption-handling-plan.md` |
| `1-10-code-quality-review` ¹ | 1.10 | done | `done` | `story-code-quality-review-plan.md` |
| `2-1-settings-view-core-training-parameters` | 2.1 | done | `done` | `story-settings-view-core-training-parameters-plan.md` |
| `2-2-interval-selection` | 2.2 | done | `done` | `story-interval-selection-plan.md` |
| `2-3-reset-training-data` | 2.3 | done | `done` | `story-reset-training-data-plan.md` |
| `3-1-profile-view-with-summary-statistics` | 3.1 | done | `done` | `story-profile-view-with-summary-statistics-plan.md` |
| `3-2-perceptual-profile-visualization` | 3.2 | done | `done` | `story-perceptual-profile-visualization-plan.md` |
| `3-3-profile-preview-on-start-page` | 3.3 | done | `done` | `story-profile-preview-on-start-page-plan.md` |
| `4-1-pitch-matching-session-state-machine` | 4.1 | done | `done` | `story-pitch-matching-session-state-machine-plan.md` |
| `4-2-vertical-pitch-slider` | 4.2 | done | `done` | `story-vertical-pitch-slider-plan.md` |
| `4-3-pitch-matching-training-ui` | 4.3 | done | `done` | `story-pitch-matching-training-ui-plan.md` |
| `4-4-pitch-matching-persistence` | 4.4 | done | `done` | `story-pitch-matching-persistence-plan.md` |
| `5-1-interval-training-mode` | 5.1 | done | `done` | `story-interval-training-mode-plan.md` |
| `5-2-soundfont-audio` | 5.2 | done | `done` | `story-soundfont-audio-plan.md` |
| `6-1-info-view-and-complete-navigation` | 6.1 | done | `done` | `story-info-view-and-complete-navigation-plan.md` |
| `6-2-screen-reader-accessibility-polish` | 6.2 | done | `done` | `story-screen-reader-accessibility-polish-plan.md` |
| `6-3-data-export-and-import` | 6.3 | done | `done` | `story-data-export-and-import-plan.md` |
| `6-4-service-worker-and-offline-support` | 6.4 | done | `done` | `story-service-worker-and-offline-support-plan.md` |
| `7-0a-rename-comparison-to-pitch-comparison` | 7.0a | done | `done` | `story-rename-comparison-to-pitch-comparison-plan.md` |
| `7-0b-extract-constants-and-domain-types` | 7.0b | done | `done` | `story-extract-constants-and-domain-types-plan.md` |
| `7-1-training-mode-enum-and-config` | 7.1 | done | `done` | `story-training-mode-enum-and-config-plan.md` |
| `7-2-progress-timeline-ewma-adaptive-bucketing` | 7.2 | done | `done` | `story-progress-timeline-ewma-adaptive-bucketing-plan.md` |
| `7-3-start-screen-redesign` | 7.3 | done | `done` | `story-start-screen-redesign-plan.md` |
| `7-4-profile-screen-progress-charts` | 7.4 | done | `done` | `story-profile-screen-progress-charts-plan.md` |
| `7-5-training-stats-trend-arrows` | 7.5 | done | `done` | `story-training-stats-trend-arrows-plan.md` |
| `7-6-start-page-sparklines` | 7.6 | done | `done` | `story-start-page-sparklines-plan.md` |
| `7-7-help-content` | 7.7 | done | `done` | `story-help-content-plan.md` |
| `8-1-audio-playback-reliability-research` | 8.1 | done | `done` | `story-audio-playback-reliability-research-plan.md` |
| `8-2-audio-playback-reliability-fix` | 8.2 | done | `done` | `story-audio-playback-reliability-fix-plan.md` |
| `8-3-soundfont-loading-ux` | 8.3 | done | `done` | `story-soundfont-loading-ux-plan.md` |
| `8-4-ios-ui-alignment` | 8.4 | done | `done` | `story-ios-ui-alignment-plan.md` |
| `8-5-settings-page-ios-alignment` | 8.5 | done | `done` | `story-settings-page-ios-alignment-plan.md` |
| `8-6-pitch-comparison-feedback-icons` | 8.6 | done | `done` | `story-pitch-comparison-feedback-icons-plan.md` |
| `8-7-extract-settings-view-logic` | 8.7 | done | `done` | `story-extract-settings-view-logic-plan.md` |
| `8-8-clean-up-export-import-architecture` | 8.8 | done | `dropped` (abandoned; issues addressed in 8-9) | `story-clean-up-export-import-architecture-plan.md` |
| `8-9-keyboard-interaction-fixes` ¹ | 8.9 | done | `done` | `story-keyboard-interaction-fixes-plan.md` |
| `8-10-settings-sound-source-preview` ¹ | 8.10 | done | `done` | `story-settings-sound-source-preview-plan.md` |
| `9-1-mobile-soundfont-playback` | 9.1 | review | `done` (decision B: shipped 2026-03-07, app works) | `story-mobile-soundfont-playback-plan.md` |
| `10-1-ci-quality-gate` | 10.1 | done | `done` | `story-ci-quality-gate-plan.md` |
| `10-2-build-and-deploy-to-github-pages` | 10.2 | done | `done` | `story-build-and-deploy-to-github-pages-plan.md` |
| `11-1-ui-consistency-and-sound-level` | 11.1 | done | `done` | `story-ui-consistency-and-sound-level-plan.md` |
| `11-2-headline-layout-and-modal-consistency` | 11.2 | done | `done` | `story-headline-layout-and-modal-consistency-plan.md` |
| `12-1-progress-data-pipeline` | 12.1 | done | `done` | `story-progress-data-pipeline-plan.md` |
| `12-2-profile-screen-layout-and-chart-cards` | 12.2 | done | `done` | `story-profile-screen-layout-and-chart-cards-plan.md` |
| `12-3-chart-rendering` | 12.3 | done | `done` | `story-chart-rendering-plan.md` |
| `12-4-chart-scrolling` | 12.4 | done | `done` | `story-chart-scrolling-plan.md` |
| `13-1-chart-tap-annotation` | 13.1 | done | `done` | `story-chart-tap-annotation-plan.md` |
| `13-2-profile-help-overlay` | 13.2 | done | `done` | `story-profile-help-overlay-plan.md` |
| `14-1-domain-terminology-rename` | 14.1 | done | `done` | `story-domain-terminology-rename-plan.md` |
| `14-2-web-terminology-rename` | 14.2 | done | `done` | `story-web-terminology-rename-plan.md` |
| `14-3-update-living-docs` | 14.3 | done | `done` | `story-update-living-docs-plan.md` |
| `15-1-rhythm-discipline-enum-and-domain-types` | 15.1 | done | `done` | `story-rhythm-discipline-enum-and-domain-types-plan.md` |
| `15-2-start-screen-three-section-layout` | 15.2 | done | `done` | `story-start-screen-three-section-layout-plan.md` |
| `15-3-placeholder-rhythm-screens` | 15.3 | done | `done` | `story-placeholder-rhythm-screens-plan.md` |
| `15-4-rhythm-settings` | 15.4 | done | `done` | `story-rhythm-settings-plan.md` |
| `16-1-generalize-statistics-from-cents-to-f64` | 16.1 | done | `done` | `story-generalize-statistics-from-cents-to-f64-plan.md` |
| `16-2-statistics-key-and-profile-redesign` | 16.2 | done | `done` | `story-statistics-key-and-profile-redesign-plan.md` |
| `16-3-decouple-observers-with-port-traits` | 16.3 | done | `done` | `story-decouple-observers-with-port-traits-plan.md` |
| `16-4-generalize-store-and-hydration` | 16.4 | done | `done` | `story-generalize-store-and-hydration-plan.md` |
| `17-1-rhythm-domain-types-and-records` | 17.1 | done | `done` | `story-rhythm-domain-types-and-records-plan.md` |
| `17-2-click-synthesis-and-rhythm-scheduler` | 17.2 | done | `done` | `story-click-synthesis-and-rhythm-scheduler-plan.md` |
| `17-3-rhythm-offset-detection-session` | 17.3 | done | `done` | `story-rhythm-offset-detection-session-plan.md` |
| `17-4-rhythm-offset-detection-screen` | 17.4 | done | `done` | `story-rhythm-offset-detection-screen-plan.md` |
| `18-1-continuous-rhythm-matching-session` | 18.1 | done | `done` | `story-continuous-rhythm-matching-session-plan.md` |
| `18-2-continuous-rhythm-matching-screen` | 18.2 | done | `done` | `story-continuous-rhythm-matching-screen-plan.md` |
| `19-1-csv-v3-format-alignment` | 19.1 | done | `done` | `story-csv-v3-format-alignment-plan.md` |
| `19-2-rhythm-profile-visualization` | 19.2 | done | `done` | `story-rhythm-profile-visualization-plan.md` |
| `19-3-rhythm-spectrogram-visualization` | 19.3 | done | `done` | `story-rhythm-spectrogram-visualization-plan.md` |
| `20-1-extract-shared-training-session-lifecycle` | 20.1 | backlog | entry only (folded) | → `archive-v6/` |
| `20-2-harden-numerical-guards-in-statistics-pipeline` | 20.2 | backlog | entry only (folded) | → `archive-v6/` |
| `21-1-audiocontext-latencyhint-and-tap-click-overlap-suppression` | 21.1 | done | `done` | `story-audiocontext-latencyhint-and-tap-click-overlap-suppression-plan.md` |
| `21-2-tap-timestamp-bridging-via-getoutputtimestamp` | 21.2 | done | `done` | `story-tap-timestamp-bridging-via-getoutputtimestamp-plan.md` |
| `21-3-output-latency-compensation-in-tap-evaluation` | 21.3 | done | `done` | `story-output-latency-compensation-in-tap-evaluation-plan.md` |
| `21-4-immediate-tap-click-playback-with-start-0` | 21.4 | done | `done` | `story-immediate-tap-click-playback-with-start-0-plan.md` |
| `22-1-midi-adapter-module-with-note-on-detection` | 22.1 | done | `done` | `story-midi-adapter-module-with-note-on-detection-plan.md` |
| `22-2-wire-midi-input-into-continuous-rhythm-matching-view` | 22.2 | done | `done` | `story-wire-midi-input-into-continuous-rhythm-matching-view-plan.md` |
| `22-3-midi-pitch-bend-for-pitch-matching` | 22.3 | done | `done` | `story-midi-pitch-bend-for-pitch-matching-plan.md` |
| `22-4-update-planning-docs-for-midi-features` | 22.4 | done | `done` | `story-update-planning-docs-for-midi-features-plan.md` |
| `23-1-help-text-updates-for-rhythm-and-midi` ¹ | 23.1 | done | `done` | `story-help-text-updates-for-rhythm-and-midi-plan.md` |

## Notes for the tree

- Epic 20 Notes and entry 20.1: cross-reference PEF-052 (same session-driver duplication). PEF-052 gets a line naming `epic-training-view-refactoring` entry 1 (decision D).
- Entry 20.2 keeps its full criteria (ARV-003) in its description.

## What stays in place

| Path | Reason |
|---|---|
| `docs/project-context.md` | `bmad-project-context` already handled it (`AGENTS.md` points to it) |
| `docs/arc42-architecture.md`, `docs/future-work.md`, `docs/pre-existing-findings*.md`, `docs/rust-reading-guide.md` | not BMad artifacts |
| `docs/ios-reference/` | iOS reference material, not BMad artifacts |
| `docs/test-artifacts/` | TEA's configured `test_artifacts` folder, outside the planning folder (empty) |

## Path rewrites

Inside the moved files: every live `docs/planning-artifacts/…` / `docs/implementation-artifacts/…` reference (`inputDocuments:`, `[Source: …]`, prose links) is rewritten to the new path, and each moved file's relative links are recomputed. Files in `archive-v6/` stay unchanged.

Outside the moved files — listed for the user, never edited by the migration:

- `AGENTS.md:6` — Orientation names the v6 folders (refresh with `bmad-project-context` after the migration)
- `README.md:15` — links `docs/implementation-artifacts/future-work.md`, already dead in v6 (the file is `docs/future-work.md`)
- `docs/project-context.md`, `docs/arc42-architecture.md`, `docs/ios-reference/domain-blueprint.md`, `docs/ios-reference/peach-web-ux-spec.md` — name the old folders (lines listed in the report)
- Claude memory `project_bmad_v7.md` — names the v6 layout

## Configuration

- `_bmad/custom/config.user.toml`: `[core] active_initiative = "initiative-peach-web"`.
- `core.output_folder` stays `{project-root}/docs`.
- No `_bmad/custom/` override names a moved path; `modules.tea.test_artifacts` (`docs/test-artifacts`) lies outside the planning folder.

## Execution

Commits on `main` (not pushed): b19421a plan; d9a51d7 step 7 (documents); 166096c step 8 (ticket tree, plans); 52ba3b8 step 11 (loose implementation files); 0fcc2f5 step 13 (path rewrites); e6e4a35 step 14 (backlog/, archive/); this record and the PEF-052 cross-reference in the final commit. Steps 6 (workspace), 9 (spec folders with `stories.yaml`), 10 (pre-release spec folders) and 12 (what stays in place, listed above) changed nothing.

Notes from execution:

- Two research reports had the generic title "Research Report: technical"; their new `title:` frontmatter uses their `research_topic` instead.
- Entry `description` lines carry the v6 "I want" sentence (`Intent (v6): …`); `verify` lines are the first When/Then of the `epics.md` criteria, else the first acceptance criterion of the story file. Both are mechanical; the plans hold the full criteria.
- Six foundation entries cite no PRD FR and have empty `covers`: 1.1 project scaffold, 1.2 domain value types, 1.4 app shell, 1.10 code quality review, 5.2 SoundFont audio, 6.4 service worker (they serve constraints C1–C16, not an FR). FR8 (adaptive algorithm) is cited by no story's criteria; it is assigned to 1.3 "Perceptual Profile & Adaptive Algorithm" by hand. Epic 22's entries cover R1–R3 (FR50–FR52) by hand, from their titles.
- Story 7.0a and 7.0b keep their letter ids (`id = "0a"`, `"0b"`).
- Plan build types: 70 feature, 9 refactor, 3 bugfix, 3 chore, inferred from each story's slug and title.
- `docs/implementation-artifacts/` holds no files and is no longer tracked; it remains on disk only because Claude Code's untracked `.claude/.cc-writes/` folder sits inside it (as in `docs/` and the initiative). Delete it by hand if you like.
- `tickets.py status` lists the 6 research reports, the readiness report and `archive-v6/epics.md` under `unadopted_runs`: documents moved in whole, adopted by no ticket. Expected.
- Decision D: PEF-052 in `docs/pre-existing-findings.md` gained a **Ticket:** line naming story 20.1.

Missing baselines: every plan. No v6 story file recorded a `baseline_revision`, and none was inferred from git.

Paths already dead in v6 (left as they were, not counted as failures): `docs/implementation-artifacts/tech-spec-rename-comparison-to-pitch-comparison.md` and `docs/../tech-spec-settings-sound-source-preview.md` (both name files in the peach-ios repo); `docs/arc42.md`, `docs/domain-blueprint.md`, `docs/peach-web-prd.md`, `docs/peach-web-ux-spec.md` (peach-ios paths); and URL fragments the path search also matched (MDN `docs/Web/API/…`, Anthropic `docs/en/…`, workbox, wasm-bindgen).

References outside the store, for the user to update: `AGENTS.md:6`; `README.md:15` (link already dead in v6; the file is `docs/future-work.md`); `docs/project-context.md:324` and `:352` (`docs/planning-artifacts/architecture.md`); `docs/arc42-architecture.md:30` (`docs/planning-artifacts/prd.md`). `docs/ios-reference/domain-blueprint.md:7` and `docs/ios-reference/peach-web-ux-spec.md:6` name peach-ios paths and stay.

## Checklist results

| # | Item | Result |
|---|---|---|
| 1 | Every v6 source file is under the initiative, `backlog/` or `archive/`, or listed as left in place | Pass — 119 source files, each traced through a git rename to an existing path |
| 2 | Moved document folders keep their names and files, each with a main file; `initiative-peach-web/`, `backlog/`, `archive/` exist | Pass — 10 document folders, each with `<folder>.md`; `backlog/.gitkeep`, `archive/.gitkeep` |
| 3 | Dated or numbered versions all present | Pass — no versioned duplicates existed |
| 4 | `tickets.py status` exits 0; counts match the archived tracking | Pass — exit 0, no problems; 87 entries (84 done, 1 dropped, 2 planned) = 87 v6 story keys, 2 backlog |
| 5 | One entry per story, one plan per build record, no epic story files; `find` returns each plan | Pass — 87 entries, 85 plans each joined by `ticket`, 20.1/20.2 folded with files in `archive-v6/`; no other files in any `tickets/` folder |
| 6 | Plans have a build type and mapped status; done stays done, review stays in-review unless decided; baselines disclosed; retrospective has `epic`, only an evidenced verdict, no ticket type | Pass — 9.1 `done` and 8.8 `dropped` by decisions B and C; no baselines (disclosed above); retrospective frontmatter `epic`, `date`, no verdict |
| 7 | Epic `covers` ⊂ initiative Requirements; entry `covers` ⊂ epic Requirements; every coverage-map FR has an entry | Pass — no stray ids; FR1–FR49 each covered (FR8 by hand), FR50–FR52 by epic 22 |
| 8 | No `spec-<slug>/` folder with `spec-<slug>.md` remains; no stray `CAP-` ids | Pass — none existed |
| 9 | Every live path resolves from its folder; archived and in-place files unchanged | Pass — 73 files rewritten plus 5 hand fixes; the remaining dead paths were dead in v6 (listed above) |
| 10 | `config.user.toml` names the active initiative; `core.output_folder` resolves to the store | Pass — `initiative-peach-web`, `{project-root}/docs` |
| 11 | Module config keys whose folder moved name the new location | Pass — none moved (`modules.tea.test_artifacts` is `docs/test-artifacts`, outside the planning folder) |
| 12 | Store under git as answered; no file in two repositories | Pass — single repository (`workspace`: no) |
| 13 | Backup holds every pre-migration file; no commit includes it | Pass — 131 files under `docs/` plus `_bmad/`; `git log --all` names no backup path |
| 14 | The plan records every question, answer, reason, the backup path and each result | Pass — this document |

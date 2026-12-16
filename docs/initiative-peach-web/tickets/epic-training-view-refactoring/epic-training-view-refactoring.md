---
type: epic
title: "Training View Refactoring"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-rhythm-offset-detection", "epic-continuous-rhythm-matching"]
refined: true
risk: low
---

# Training View Refactoring

## Description

Extract shared infrastructure from the four training view components to eliminate ~600 lines of duplicated code. Modeled after the iOS app's `SessionLifecycle` + observer/adapter architecture (see `peach-ios/docs/arc42.md` sections 5-8).

**Motivation:** Adversarial codebase review (2025-03-25) identified ARV-001/ARV-002 as highest-impact findings — each training view is a 700-854 line monolith that copy-pastes AudioContext state handlers, visibility-change handlers, error auto-dismiss Effects, help-modal coordination, and cancellation/termination flag logic. A bug fix in one view must be manually replicated in three others.

## Outcome

Extract shared infrastructure from the four training view components to eliminate ~600 lines of duplicated code. Modeled after the iOS app's `SessionLifecycle` + observer/adapter architecture (see `peach-ios/docs/arc42.md` sections 5-8).

## Requirements

- R1 (parent —): Extract shared infrastructure from the four training view components to eliminate ~600 lines of duplicated code. Modeled after the iOS app's `SessionLifecycle` + observer/adapter architecture (see `peach-ios/docs/arc42.md` sections 5-8).

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (2 stories).
- R1 holds in the deployed app.
- The four discipline views share one session-lifecycle component instead of duplicating the session-driver scaffold (PEF-052).
- The statistics pipeline rejects NaN, infinite and negative values in release builds, not only behind `debug_assert!`.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 20

## Notes

- Waits on epic-rhythm-offset-detection because: it needs all four training views exist (met; that epic is done).
- Waits on epic-continuous-rhythm-matching because: it needs all four training views exist (met; that epic is done).
- Source conflict: story 1 overlaps PEF-052 in docs/pre-existing-findings.md (the four discipline views duplicate the session-driver scaffold) — one fix closes both.
- Decision: 2026-12-16 — never started and not blocked; kept as backlog. Story files folded into the entries, originals in archive-v6/.

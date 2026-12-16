---
type: epic
title: "Rhythm Discipline Foundation"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-ios-terminology-alignment"]
status: done
refined: true
risk: low
---

# Rhythm Discipline Foundation

## Description

Extend `TrainingDiscipline` with two rhythm cases (Rhythm Offset Detection, Continuous Rhythm Matching), add a three-section layout to the start screen, placeholder rhythm training screens, and rhythm settings (tempo BPM, gap step positions).

## Outcome

Extend `TrainingDiscipline` with rhythm cases, add rhythm sections to start screen, placeholder rhythm training screens, and rhythm settings (tempo, gap positions).

## Requirements

- R1 (parent —): Extend `TrainingDiscipline` with two rhythm cases (Rhythm Offset Detection, Continuous Rhythm Matching), add a three-section layout to the start screen, placeholder rhythm training screens, and rhythm settings (tempo BPM, gap step positions).

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 15

## Notes

- Waits on epic-ios-terminology-alignment because: it needs terminology rename complete (met; that epic is done).

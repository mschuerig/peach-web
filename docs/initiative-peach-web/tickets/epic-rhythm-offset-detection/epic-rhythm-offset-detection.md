---
type: epic
title: "Rhythm Offset Detection"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-statistics-generalization"]
status: done
refined: true
risk: low
---

# Rhythm Offset Detection

## Description

Full implementation of the rhythm offset detection training mode: domain types and records, click synthesis with a Web Audio lookahead scheduler, session state machine, and training screen UI with visual metronome.

## Outcome

Rhythm domain types and records, click synthesis with lookahead scheduler, rhythm offset detection session state machine, and full training screen UI with visual metronome.

## Requirements

- R1 (parent —): Full implementation of the rhythm offset detection training mode: domain types and records, click synthesis with a Web Audio lookahead scheduler, session state machine, and training screen UI with visual metronome.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 17

## Notes

- Waits on epic-statistics-generalization because: it needs architecture refactoring complete (met; that epic is done).

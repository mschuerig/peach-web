---
type: epic
title: "Continuous Rhythm Matching"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-rhythm-offset-detection"]
status: done
refined: true
risk: low
---

# Continuous Rhythm Matching

## Description

Full implementation of the continuous rhythm matching ("Fill the Gap") training mode: session state machine with step sequencer, and training screen UI with looping beat and tap interaction.

## Outcome

Session state machine and step sequencer for continuous rhythm matching ("Fill the Gap"), plus full training screen UI with looping beat and tap interaction.

## Requirements

- R1 (parent —): Full implementation of the continuous rhythm matching ("Fill the Gap") training mode: session state machine with step sequencer, and training screen UI with looping beat and tap interaction.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (2 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 18

## Notes

- Waits on epic-rhythm-offset-detection because: it needs story 17.2: rhythm scheduler with loop mode (met; that epic is done).

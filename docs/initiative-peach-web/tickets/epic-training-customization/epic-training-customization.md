---
type: epic
title: "Training Customization"
parent: initiative-peach-web
covers: ["R22", "R23", "R24", "R25", "R26", "R27", "R28", "R29", "R49"]
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Training Customization

## Description

User can configure their training experience — note range, note duration, reference pitch, sound source, loudness variation, tuning system — and reset all training data if desired. Settings accessible from within training views.

## Outcome

User can configure their training experience — note range, note duration, reference pitch, sound source, loudness variation, tuning system — and reset all training data if desired. Settings accessible from within training views.

## Requirements

- R1 (parent R22): User can configure the training note range (lower and upper MIDI note bounds)
- R2 (parent R23): User can configure note duration
- R3 (parent R24): User can configure reference pitch
- R4 (parent R25): User can select a sound source
- R5 (parent R26): User can configure loudness variation amount
- R6 (parent R27): User can select which directed intervals to train
- R7 (parent R28): User can select the tuning system (equal temperament or just intonation)
- R8 (parent R29): User can reset all training data with a confirmation step
- R9 (parent R49): User can access settings and profile from within training views (which stops training)

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (3 stories).
- Each of R1–R9 is met by at least one done story.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- prd — docs/initiative-peach-web/prd-peach-web/prd-peach-web.md, §Functional Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 2

## Notes

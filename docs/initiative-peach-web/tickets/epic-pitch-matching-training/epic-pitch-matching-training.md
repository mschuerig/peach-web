---
type: epic
title: "Pitch Matching Training"
parent: initiative-peach-web
covers: ["R9", "R11", "R12", "R13", "R14", "R15", "R33", "R37", "R44", "R45"]
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Pitch Matching Training

## Description

User can do pitch matching training — hear a reference note, tune a note by ear using a vertical slider with real-time pitch adjustment, see directional feedback with cent accuracy. Matching data persists and feeds into the profile.

## Outcome

User can do pitch matching training — hear a reference note, tune a note by ear using a vertical slider with real-time pitch adjustment, see directional feedback with cent accuracy. Matching data persists and feeds into the profile.

## Requirements

- R1 (parent R9): User can start pitch matching training in unison mode from the start page
- R2 (parent R11): User can hear a reference note followed by a tunable note at a random pitch offset
- R3 (parent R12): User can adjust the tunable note's pitch in real time by dragging a vertical slider
- R4 (parent R13): User can commit their pitch answer by releasing the slider
- R5 (parent R14): User can see directional feedback (sharp/flat/center) with signed cent offset after each attempt
- R6 (parent R15): User can stop pitch matching training at any time by navigating away
- R7 (parent R33): System can adjust the frequency of a playing note in real time
- R8 (parent R37): System persists all pitch matching training records in browser storage
- R9 (parent R44): User can fine-adjust the pitch slider via keyboard (Arrow Up/Down)
- R10 (parent R45): User can commit pitch via keyboard (Enter/Space)

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- Each of R1–R10 is met by at least one done story.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- prd — docs/initiative-peach-web/prd-peach-web/prd-peach-web.md, §Functional Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 4

## Notes

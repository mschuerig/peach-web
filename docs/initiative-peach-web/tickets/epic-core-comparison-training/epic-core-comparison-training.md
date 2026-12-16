---
type: epic
title: "Core Comparison Training"
parent: initiative-peach-web
covers: ["R1", "R3", "R4", "R5", "R6", "R7", "R8", "R21", "R30", "R31", "R32", "R34", "R35", "R36", "R38", "R41", "R42", "R43", "R48"]
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Core Comparison Training

## Description

User can open Peach, click "Comparison," hear two notes via oscillator, answer higher/lower via click or keyboard, see feedback, and keep training. Data persists across sessions. The adaptive algorithm targets weak spots from the start.

## Outcome

User can open Peach, click "Comparison," hear two notes via oscillator, answer higher/lower via click or keyboard, see feedback, and keep training. Data persists across sessions. The adaptive algorithm targets weak spots from the start.

## Requirements

- R1 (parent R1): User can start pitch discrimination training in unison mode from the start page
- R2 (parent R3): User can hear two sequential notes played at the configured duration and loudness variation
- R3 (parent R4): User can answer "higher" or "lower" as soon as the second note begins playing (early answer)
- R4 (parent R5): User can see brief visual feedback (correct/incorrect) after each answer
- R5 (parent R6): User can stop pitch discrimination training at any time by navigating away
- R6 (parent R7): System discards incomplete trials silently when training stops
- R7 (parent R8): System selects the next trial using the adaptive algorithm based on user's perceptual profile and last answer
- R8 (parent R21): System rebuilds the perceptual profile from stored training records on every app launch
- R9 (parent R30): System auto-saves all settings changes to browser storage
- R10 (parent R31): System can play notes at arbitrary frequencies with sub-semitone precision
- R11 (parent R32): System can play timed notes (fixed duration) and indefinite notes (until explicitly stopped)
- R12 (parent R34): System can vary playback amplitude in decibels
- R13 (parent R35): System activates the audio context on the user's first training interaction
- R14 (parent R36): System persists all pitch discrimination training records in browser storage
- R15 (parent R38): System persists user settings across page refreshes and browser restarts
- R16 (parent R41): User can answer pitch discrimination trials via keyboard shortcuts (Arrow Up/H for higher, Arrow Down/L for lower)
- R17 (parent R42): User can start training via keyboard (Enter/Space)
- R18 (parent R43): User can stop training via keyboard (Escape)
- R19 (parent R48): System returns to start page after any training interruption (tab hidden, AudioContext suspended)

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (10 stories).
- Each of R1–R19 is met by at least one done story.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- prd — docs/initiative-peach-web/prd-peach-web/prd-peach-web.md, §Functional Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 1

## Notes

---
type: epic
title: "Perceptual Profile & Visualization"
parent: initiative-peach-web
covers: ["R16", "R17", "R18", "R19", "R20"]
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Perceptual Profile & Visualization

## Description

User can see their pitch discrimination ability visualized on a piano keyboard with confidence band, view summary statistics (mean threshold, standard deviation, trend), and see a compact profile preview on the start page.

## Outcome

User can see their pitch discrimination ability visualized on a piano keyboard with confidence band, view summary statistics (mean threshold, standard deviation, trend), and see a compact profile preview on the start page.

## Requirements

- R1 (parent R16): User can view a perceptual profile visualization showing pitch discrimination ability across the training range
- R2 (parent R17): User can view summary statistics: overall mean detection threshold, standard deviation, and trend indicator
- R3 (parent R18): User can view pitch matching statistics: mean absolute error, standard deviation, and sample count
- R4 (parent R19): User can see a compact profile preview on the start page
- R5 (parent R20): User can click the profile preview to navigate to the full profile view

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (3 stories).
- Each of R1–R5 is met by at least one done story.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- prd — docs/initiative-peach-web/prd-peach-web/prd-peach-web.md, §Functional Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 3

## Notes

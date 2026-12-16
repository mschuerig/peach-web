---
type: epic
title: "iOS Terminology Alignment"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# iOS Terminology Alignment

## Description

Rename domain types and web crate terminology to match iOS/psychoacoustic standards. The iOS sibling app renamed types for music pedagogy and psychoacoustic accuracy: `TrainingMode` → `TrainingDiscipline`, `PitchComparison` → `PitchDiscriminationTrial`, `PitchMatchingChallenge` → `PitchMatchingTrial`, settings drop "Training" suffix. This epic cascades those changes through the web codebase and living documentation.

**Source reference:** `docs/ios-reference/ios-changes-since-f70e3f.md`, section 1

## Outcome

Rename domain types and web crate terminology to match iOS/psychoacoustic standards: `TrainingMode` → `TrainingDiscipline`, `PitchComparison` → `PitchDiscriminationTrial`, settings drop "Training" suffix. Cascade through living documentation.

## Requirements

- R1 (parent —): Rename domain types and web crate terminology to match iOS/psychoacoustic standards. The iOS sibling app renamed types for music pedagogy and psychoacoustic accuracy: `TrainingMode` → `TrainingDiscipline`, `PitchComparison` → `PitchDiscriminationTrial`, `PitchMatchingChallenge` → `PitchMatchingTrial`, settings drop "Training" suffix. This epic cascades those changes through the web codebase and living documentation.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (3 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 14

## Notes

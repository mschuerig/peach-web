---
type: epic
title: "Statistics Generalization"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-rhythm-discipline-foundation"]
status: done
refined: true
risk: low
---

# Statistics Generalization

## Description

Refactor the statistics and storage architecture so that adding new training disciplines (rhythm) doesn't require new observer traits, store methods, or hydration loops. Generalizes statistics from cents to f64, introduces `StatisticsKey` for multi-key expansion, decouples observers with generic port traits, and generalizes the IndexedDB store.

## Outcome

Generalize statistics from cents to f64, introduce `StatisticsKey` for multi-key expansion (tempo range x direction), decouple observers with generic port traits, and generalize IndexedDB store and hydration.

## Requirements

- R1 (parent —): Refactor the statistics and storage architecture so that adding new training disciplines (rhythm) doesn't require new observer traits, store methods, or hydration loops. Generalizes statistics from cents to f64, introduces `StatisticsKey` for multi-key expansion, decouples observers with generic port traits, and generalizes the IndexedDB store.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 16

## Notes

- Waits on epic-rhythm-discipline-foundation because: it needs rhythm types exist (met; that epic is done).

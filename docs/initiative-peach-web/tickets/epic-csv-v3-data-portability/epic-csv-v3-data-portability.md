---
type: epic
title: "CSV V3 & Data Portability"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-rhythm-offset-detection", "epic-continuous-rhythm-matching"]
status: done
refined: true
risk: low
---

# CSV V3 & Data Portability

## Description

CSV export/import using the V3 format compatible with the iOS app (19 columns covering all 4 training types), plus rhythm profile visualization on the profile screen.

## Outcome

CSV export/import using V3 format compatible with the iOS app (19 columns, all 4 training types). Rhythm profile visualization on the profile screen.

## Requirements

- R1 (parent —): CSV export/import using the V3 format compatible with the iOS app (19 columns covering all 4 training types), plus rhythm profile visualization on the profile screen.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (3 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 19

## Notes

- Waits on epic-rhythm-offset-detection because: it needs all rhythm record types exist (met; that epic is done).
- Waits on epic-continuous-rhythm-matching because: it needs all rhythm record types exist (met; that epic is done).
- Decision: 2026-12-16 — closed as done at the v6→v7 migration; every story was done, the v6 epic status was stale.

---
type: epic
title: "iOS Parity — Profile & UI Refresh"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# iOS Parity — Profile & UI Refresh

## Description

Port improvements from the sibling iOS app (peach) that have accumulated since the web version reached feature completeness. The iOS app introduced four distinct training modes tracked independently, EWMA-based progress visualization with adaptive time bucketing, redesigned start screen with sparklines, and help content. This epic brings peach-web to parity with those changes.

**Source reference:** iOS repo `mschuerig/peach`, commits from `a1d7320b` onward.

## Outcome

Redesigned start screen, profile progress charts with EWMA adaptive bucketing, training stats with trend arrows, sparklines on start page, and help content for all views.

## Requirements

- R1 (parent —): Port improvements from the sibling iOS app (peach) that have accumulated since the web version reached feature completeness. The iOS app introduced four distinct training modes tracked independently, EWMA-based progress visualization with adaptive time bucketing, redesigned start screen with sparklines, and help content. This epic brings peach-web to parity with those changes.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (9 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 7

## Notes

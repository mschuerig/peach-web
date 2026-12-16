---
type: epic
title: "Chart Exploration & Help"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Chart Exploration & Help

## Description

Users can tap chart data points to see detailed annotations (date, mean, stddev, record count) and access a help overlay explaining what each chart element means. Standalone — the charts from Epic 12 are fully functional without this.

**Source reference:** `docs/ios-reference/profile-screen-specification.md` (authoritative)

**Profile Screen FRs covered:** PFR15, PFR17

## Outcome

Tap/click annotations on chart data points with date, mean, stddev, and record count. Help overlay explaining chart elements (trend line, variability band, target baseline, time zones).

## Requirements

- R1 (parent —): Users can tap chart data points to see detailed annotations (date, mean, stddev, record count) and access a help overlay explaining what each chart element means. Standalone — the charts from Epic 12 are fully functional without this.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (2 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 13

## Notes

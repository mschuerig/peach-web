---
type: epic
title: "Mobile Compatibility"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Mobile Compatibility

## Description

Bug fixes for mobile browser compatibility issues discovered during real-device testing.

## Outcome

Fix SoundFont playback on mobile Safari and other mobile browsers where AudioWorklet behavior differs.

## Requirements

- R1 (parent —): Bug fixes for mobile browser compatibility issues discovered during real-device testing.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (1 story).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 9

## Notes

- Decision: 2026-12-16 — closed as done at the v6→v7 migration; story 9.1 shipped 2026-03-07 and the deployed app works.

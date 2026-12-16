---
type: epic
title: "Offline Support, Accessibility Polish & Data Portability"
parent: initiative-peach-web
covers: ["R39", "R40", "R46", "R47"]
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Offline Support, Accessibility Polish & Data Portability

## Description

App works fully offline after initial load via Service Worker. Complete screen reader support for all feedback events. Info view. User can export and import training data in JSON format.

## Outcome

App works fully offline after initial load via Service Worker. Complete screen reader support for all feedback events. Info view. User can export and import training data in JSON format.

## Requirements

- R1 (parent R39): User can export training records and settings to a file
- R2 (parent R40): User can import training records and settings from a file
- R3 (parent R46): System provides screen reader announcements for training feedback events
- R4 (parent R47): User can navigate between start page, training views, profile, settings, and info

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- Each of R1–R4 is met by at least one done story.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- prd — docs/initiative-peach-web/prd-peach-web/prd-peach-web.md, §Functional Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 6

## Notes

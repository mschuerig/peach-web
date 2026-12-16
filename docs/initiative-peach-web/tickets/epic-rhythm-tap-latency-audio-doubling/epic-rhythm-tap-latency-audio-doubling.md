---
type: epic
title: "Rhythm Tap Latency & Audio Doubling"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-continuous-rhythm-matching"]
status: done
refined: true
risk: low
---

# Rhythm Tap Latency & Audio Doubling

## Description

Improve the "Fill the Gap" training experience by reducing tap-to-sound latency and eliminating audio doubling when user taps coincide with scheduled beats. Based on technical research in `docs/initiative-peach-web/domain-web-audio-tap-latency-research-2026-03-25/domain-web-audio-tap-latency-research-2026-03-25.md`.

**Scope constraint:** Bluetooth keyboards/trackpads are out of scope — their 40-200ms input latency makes rhythm training unviable. Optimizations target mobile touchscreens and wired/built-in input devices.

## Outcome

Improve the "Fill the Gap" training experience by reducing tap-to-sound latency and eliminating audio doubling when user taps coincide with scheduled beats. Based on technical research in `docs/initiative-peach-web/domain-web-audio-tap-latency-research-2026-03-25/domain-web-audio-tap-latency-research-2026-03-25.md`.

## Requirements

- R1 (parent —): Improve the "Fill the Gap" training experience by reducing tap-to-sound latency and eliminating audio doubling when user taps coincide with scheduled beats. Based on technical research in `docs/initiative-peach-web/domain-web-audio-tap-latency-research-2026-03-25/domain-web-audio-tap-latency-research-2026-03-25.md`.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 21

## Notes

- Waits on epic-continuous-rhythm-matching because: it needs continuous rhythm matching exists (met; that epic is done).
- Decision: 2026-12-16 — closed as done at the v6→v7 migration; every story was done, the v6 epic status was stale.

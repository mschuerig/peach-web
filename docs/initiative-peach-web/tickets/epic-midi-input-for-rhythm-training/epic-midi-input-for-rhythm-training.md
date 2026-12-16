---
type: epic
title: "MIDI Input for Rhythm Training"
parent: initiative-peach-web
covers: ["R50", "R51", "R52"]
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: ["epic-continuous-rhythm-matching", "epic-rhythm-tap-latency-audio-doubling"]
status: done
refined: true
risk: low
---

# MIDI Input for Rhythm Training

## Description

Users with a connected MIDI controller can tap rhythm training beats using any MIDI note-on event, automatically and alongside existing pointer/keyboard input. Progressive enhancement — the app works identically when MIDI is unavailable. Based on technical research in `docs/initiative-peach-web/technical-web-midi-input-research-2026-03-26/technical-web-midi-input-research-2026-03-26.md`.

## Outcome

Users with a connected MIDI controller can tap rhythm training beats using any MIDI note-on event, automatically and alongside existing pointer/keyboard input. Progressive enhancement — the app works identically when MIDI is unavailable. Based on technical research in `docs/initiative-peach-web/technical-web-midi-input-research-2026-03-26/technical-web-midi-input-research-2026-03-26.md`.

## Requirements

- R1 (parent R50): User can tap rhythm training beats via MIDI note-on events from any connected MIDI controller (progressive enhancement — pointer/keyboard input always available)
- R2 (parent R51): User can control the pitch matching slider via MIDI pitch bend wheel, with auto-start on first deflection and commit on return-to-center (progressive enhancement)
- R3 (parent R52): System detects Web MIDI API availability and silently falls back to pointer/keyboard when MIDI is unavailable or permission is denied

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- Each of R1–R3 is met by at least one done story.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- prd — docs/initiative-peach-web/prd-peach-web/prd-peach-web.md, §Functional Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 22

## Notes

- Waits on epic-continuous-rhythm-matching because: it needs continuous rhythm matching exists (met; that epic is done).
- Waits on epic-rhythm-tap-latency-audio-doubling because: it needs tap latency pipeline with `bridge_event_to_audio_time` (met; that epic is done).
- Decision: 2026-12-16 — covers R50–R52 (FR50–FR52), which the v6 coverage map omitted.

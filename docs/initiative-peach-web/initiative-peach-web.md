---
type: initiative
title: "peach-web — browser ear training, the web sibling of Peach for iOS"
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md", "docs/initiative-peach-web/ux-design-specification/ux-design-specification.md"]
status: in-progress
risk: low
---

# peach-web — browser ear training, the web sibling of Peach for iOS

## Description

Peach is a browser-based ear training application that builds a perceptual profile of the user's pitch discrimination ability through adaptive pitch discrimination training. Built with Rust compiled to WebAssembly, it reimplements the existing Peach iOS app for the web platform, making the same training approach accessible to anyone with a modern browser — desktop or mobile, any operating system. It runs entirely offline after the first load, with no backend and no accounts; training data stays in the browser. Disciplines: pitch discrimination, pitch matching (each in unison and interval modes) and rhythm training, with MIDI input as progressive enhancement. See the PRD in `sources:`.

## Outcome

A musician trains pitch discrimination, pitch matching and rhythm in any modern browser without installing anything, and the perceptual profile reflects their training history exactly; for the developer, the project builds hands-on proficiency with Rust, WebAssembly and browser-native APIs.

## Requirements

- R1 (FR1): User can start pitch discrimination training in unison mode from the start page
- R2 (FR2): User can start pitch discrimination training in interval mode from the start page
- R3 (FR3): User can hear two sequential notes played at the configured duration and loudness variation
- R4 (FR4): User can answer "higher" or "lower" as soon as the second note begins playing (early answer)
- R5 (FR5): User can see brief visual feedback (correct/incorrect) after each answer
- R6 (FR6): User can stop pitch discrimination training at any time by navigating away
- R7 (FR7): System discards incomplete trials silently when training stops
- R8 (FR8): System selects the next trial using the adaptive algorithm based on user's perceptual profile and last answer
- R9 (FR9): User can start pitch matching training in unison mode from the start page
- R10 (FR10): User can start pitch matching training in interval mode from the start page
- R11 (FR11): User can hear a reference note followed by a tunable note at a random pitch offset
- R12 (FR12): User can adjust the tunable note's pitch in real time by dragging a vertical slider
- R13 (FR13): User can commit their pitch answer by releasing the slider
- R14 (FR14): User can see directional feedback (sharp/flat/center) with signed cent offset after each attempt
- R15 (FR15): User can stop pitch matching training at any time by navigating away
- R16 (FR16): User can view a perceptual profile visualization showing pitch discrimination ability across the training range
- R17 (FR17): User can view summary statistics: overall mean detection threshold, standard deviation, and trend indicator
- R18 (FR18): User can view pitch matching statistics: mean absolute error, standard deviation, and sample count
- R19 (FR19): User can see a compact profile preview on the start page
- R20 (FR20): User can click the profile preview to navigate to the full profile view
- R21 (FR21): System rebuilds the perceptual profile from stored training records on every app launch
- R22 (FR22): User can configure the training note range (lower and upper MIDI note bounds)
- R23 (FR23): User can configure note duration
- R24 (FR24): User can configure reference pitch
- R25 (FR25): User can select a sound source
- R26 (FR26): User can configure loudness variation amount
- R27 (FR27): User can select which directed intervals to train
- R28 (FR28): User can select the tuning system (equal temperament or just intonation)
- R29 (FR29): User can reset all training data with a confirmation step
- R30 (FR30): System auto-saves all settings changes to browser storage
- R31 (FR31): System can play notes at arbitrary frequencies with sub-semitone precision
- R32 (FR32): System can play timed notes (fixed duration) and indefinite notes (until explicitly stopped)
- R33 (FR33): System can adjust the frequency of a playing note in real time
- R34 (FR34): System can vary playback amplitude in decibels
- R35 (FR35): System activates the audio context on the user's first training interaction
- R36 (FR36): System persists all pitch discrimination training records in browser storage
- R37 (FR37): System persists all pitch matching training records in browser storage
- R38 (FR38): System persists user settings across page refreshes and browser restarts
- R39 (FR39): User can export training records and settings to a file
- R40 (FR40): User can import training records and settings from a file
- R41 (FR41): User can answer pitch discrimination trials via keyboard shortcuts (Arrow Up/H for higher, Arrow Down/L for lower)
- R42 (FR42): User can start training via keyboard (Enter/Space)
- R43 (FR43): User can stop training via keyboard (Escape)
- R44 (FR44): User can fine-adjust the pitch slider via keyboard (Arrow Up/Down)
- R45 (FR45): User can commit pitch via keyboard (Enter/Space)
- R46 (FR46): System provides screen reader announcements for training feedback events
- R47 (FR47): User can navigate between start page, training views, profile, settings, and info
- R48 (FR48): System returns to start page after any training interruption (tab hidden, AudioContext suspended)
- R49 (FR49): User can access settings and profile from within training views (which stops training)
- R50 (FR50): User can tap rhythm training beats via MIDI note-on events from any connected MIDI controller (progressive enhancement — pointer/keyboard input always available)
- R51 (FR51): User can control the pitch matching slider via MIDI pitch bend wheel, with auto-start on first deflection and commit on return-to-center (progressive enhancement)
- R52 (FR52): System detects Web MIDI API availability and silently falls back to pointer/keyboard when MIDI is unavailable or permission is denied

## Constraints

- C1 (NFR1): Audio playback onset within 50ms of trigger. Degradation beyond 100ms noticeably harms training quality.
- C2 (NFR2): Frequency generation accurate to within 0.1 cent of target frequency (mathematical precision, not hardware output).
- C3 (NFR3): State machine transitions, observer notifications, and profile updates complete within a single frame (16ms).
- C4 (NFR4): Profile hydration (replaying all stored records) completes in under 1 second for up to 10,000 records.
- C5 (NFR5): Real-time pitch adjustment on the tunable note has no perceptible lag between slider input and audible frequency change.
- C6 (NFR6): Training records survive page refresh, browser crash, and device restart.
- C7 (NFR7): Storage writes are as atomic as the browser platform allows — no partial writes that corrupt data.
- C8 (NFR8): If a storage write fails, the user is informed. No silent data loss.
- C9 (NFR9): Profile rebuilt from stored records produces identical results on every launch given the same record set.
- C10 (NFR10): After initial page load, the app functions with zero network requests.
- C11 (NFR11): All assets (WASM, JS, CSS, audio data) cached via Service Worker for offline access.
- C12 (NFR12): WASM binary plus all assets under 2 MB gzipped (soft target — learning takes priority over optimization).
- C13 (NFR13): Full functionality in current versions of Chrome, Firefox, Safari, and Edge.
- C14 (NFR14): Graceful handling of browser-specific AudioContext policies (autoplay restrictions, tab suspension).
- C15 (NFR15): Functional at 200% browser zoom without layout breakage.
- C16: All domain algorithms produce identical results to the iOS implementation given the same inputs (Kazez formulas, Welford's statistics, tuning system conversions); the domain crate has no browser dependencies — prd-peach-web §Measurable Outcomes, architecture-peach-web

## Done when

- A musician opens Peach in Chrome, Firefox, Safari or Edge and trains without installing anything (C13).
- Audio onset stays within 50 ms and generated frequencies within 0.1 cent of target (C1, C2).
- Training data survives refreshes, browser restarts and device reboots, and the profile rebuilds identically on every launch (C6, C9).
- The app works fully offline after the first load (C10, C11).
- Every training discipline of the iOS app works in the browser, with keyboard shortcuts for hands-free pitch discrimination.

## References

- prd — docs/initiative-peach-web/prd-peach-web/prd-peach-web.md, §Functional Requirements, §Non-Functional Requirements, §Success Criteria
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- design — docs/initiative-peach-web/ux-design-specification/ux-design-specification.md
- glossary — docs/ios-reference/domain-blueprint.md (iOS domain blueprint)
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, docs/initiative-peach-web/archive-v6/sprint-status.yaml

## Notes

- Decision: 2026-12-16 — migrated from BMad v6; epics 19, 21 and 23 closed as done (all stories done), story 9.1 done (shipped 2026-03-07, deployed app works), story 8.8 dropped (abandoned, issues addressed in 8.9). See docs/migration-v6-v7/migration-v6-v7.md.
- Decision: 2026-12-16 — FR50–FR52 (MIDI) assigned to epic-midi-input-for-rhythm-training; the v6 coverage map stopped at FR49.
- Work after 2026-03-27 ran outside the epics as standalone quick-flow specs, archived unchanged in `archive-v6/` (tech-spec-*.md, spec-readme-deployed-app-link.md).

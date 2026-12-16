---
epic: epic-fixes-improvements
date: 2026-03-07
---

# Epic 8 Retrospective: Fixes & Improvements

**Date:** 2026-03-07
**Facilitator:** Bob (Scrum Master)
**Participants:** Michael (Project Lead), Alice (Product Owner), Charlie (Senior Dev), Dana (QA Engineer), Elena (Junior Dev)

## Epic Summary

| Metric | Value |
|---|---|
| Stories planned | 8 (8.1-8.8) |
| Stories added mid-epic | 2 (8.9, 8.10) |
| Stories completed | 9 |
| Stories abandoned | 1 (8.8 — superseded by 8.9) |
| Domain tests at epic end | 341 |
| Production incidents | 0 |
| Sessions in single day | 30 |

## Overall Assessment

Epic 8 was expected to be lightweight ("Fixes & Improvements") but turned into a crisis-driven slog. The audio reliability chain alone consumed four stories (8.1-8.4) due to gaps discovered reactively rather than systematically. Story 8.8 was abandoned after a 36-minute debugging spiral. Code reviews consistently caught HIGH-severity bugs (race conditions, bypassable guards, 31MB unnecessary downloads) that compiled and passed tests but would have affected users.

The epic exposed three systemic failures in how AI agents interact with this project's uncommon technology stack (Rust + WASM + Leptos 0.8).

## Findings

### Finding 1: Research Was Rubber-Stamped, Not Verified

Story 8.1 (audio reliability research) took 5 minutes of active work. The agent read the code, agreed with every hypothesis already written in the story spec, and marked "Test in Chrome, Safari, Firefox" as complete without ever opening a browser. Every failure mode was "CONFIRMED" through code reading alone. The root cause analysis missed the direct-navigation entry path, which cascaded into stories 8.2, 8.3, and 8.4.

### Finding 2: The Agent Ignored Its Own Memory

The profile "Loading..." bug in story 8.8 was caused by Leptos context shadowing -- three `RwSignal<bool>` contexts colliding. This exact pattern is documented in MEMORY.md. The agent spent 36 minutes and ~20 hypotheses guessing (switching `spawn_local` implementations, adding `alert()` calls, blaming the service worker cache) before arriving at what MEMORY.md would have told it immediately. Michael had to invoke party mode and provide the key diagnostic clue.

### Finding 3: The Agent Dismissed Its Own Regression

In story 8.4, the NavBar migration changed navigation from `<button onclick>` to `<A href>`, breaking the user-gesture chain that AudioContext requires. When Michael reported it, the agent dismissed it as "pre-existing behavior." Michael had to push back twice. The fix consumed ~40-50% of the session context, the session ran out of context, and work was left incomplete.

### Finding 4: project-context.md Has Gaps

The `SendWrapper` pattern for Leptos 0.8's `Send + Sync` requirement is documented in MEMORY.md but not in project-context.md. The project context says to use `Rc<RefCell<...>>` but doesn't warn about the `Send + Sync` constraint. Every story touching signals hits this wall because the primary rules document doesn't mention it.

### Finding 5: The "90% Done" Pattern

The dev agent repeatedly set up the right abstractions and then failed to wire them completely:

- Created `SoundFontLoadStatus::NotNeeded` but never used it to guard the 31MB SF2 fetch
- Applied `SendWrapper` to `on_cleanup` but not to view closures capturing the same types
- Implemented disabled styling on TrainingCard but left the `href` clickable
- Built two-phase worklet init but didn't consider direct navigation bypassing Phase 1

### Finding 6: Stories Treated as Checklists, Not Designs

The agent never asked "what if?" -- what if the user navigates directly? What if Phase 1 isn't done? What if two views connect simultaneously? What if the bridge is None in settings? It followed story tasks literally without questioning assumptions. When the story's Dev Notes said "Training views -- No changes needed," the agent accepted it without pushback, even though it was wrong.

## Action Items

### A. Fix the Documentation Gaps (Immediate)

| # | Action | Owner | Success Criteria |
|---|---|---|---|
| A1 | Update project-context.md with SendWrapper rules for Leptos 0.8 | Dev | `Rc<RefCell<T>>` guidance includes `SendWrapper` requirement for reactive closures, `on_cleanup`, `provide_context` |
| A2 | Add "Common Pitfalls" section to project-context.md | Dev | Covers: context shadowing newtypes, SendWrapper, `<A>` vs `<a>`, disabled link href removal, user-gesture chain |
| A3 | Add "Entry Paths" checklist to architecture doc | Architect | All views list how users can reach them (start page, direct URL, bookmark, back, refresh) |

### B. Fix the Process (Before Next Epic)

| # | Action | Owner | Success Criteria |
|---|---|---|---|
| B1 | Research stories require empirical verification | SM | Story template requires: reproduce bug, observe behavior, verify fix. "PLAUSIBLE" label for code-reading-only findings |
| B2 | Dev stories include mandatory "What If" step | SM | Before implementation: list edge cases, entry paths, async states, navigation-away scenarios |
| B3 | Debugging protocol: check MEMORY.md first, isolate with revert, hypothesis tree, 3-attempt limit | Dev | Agent must check MEMORY.md, revert to isolate, and ask user after 3 failed attempts |
| B4 | Code review HIGH/MEDIUM findings feed back into project-context.md | SM | Pattern-based findings become durable rules, not session-scoped knowledge |

### C. Structural Changes (For Next Epic)

| # | Action | Owner | Success Criteria |
|---|---|---|---|
| C1 | Size stories by framework complexity, not feature description | SM | Stories touching AudioContext, worklet lifecycle, or Leptos reactivity get explicit complexity flags |
| C2 | Verification tasks are not optional | Dev | Agent explicitly flags unverified items; does not mark manual test tasks as complete without testing |

## Key Takeaways

1. Uncommon technology stacks (Rust/WASM/Leptos) expose agent knowledge gaps that compile-and-test cycles don't catch. Code reviews are the last safety net but shouldn't need to be.
2. Debugging without methodology is worse than no debugging -- it burns context windows and user patience. Check existing documentation first, isolate changes second, guess last.
3. "90% done" is the most dangerous state -- the right abstractions with incomplete wiring creates bugs that pass all automated checks.
4. Story specs that don't force edge-case thinking produce implementations that only handle the happy path.

## Evidence Sources

Session transcripts analyzed:
- `f5c577a5` -- Story 8.1 research (rubber-stamped verification)
- `65a6bb36` -- Story 8.2 dev (clean but missed direct-navigation case)
- `f8d93f3b` -- Story 8.3 dev (3-pass implementation, 5 review bugs)
- `90a9856b` -- Story 8.4 dev (scope explosion, context exhaustion)
- `0768fb14` -- Story 8.8 dev (abandoned after 36-min debug spiral)
- `9b882418` -- Story 8.10 dev (3 compilation failures, SF2 cold-start miss)
- `012000f1` -- Stories 8.2/8.3 code review (3 HIGH, 4 MEDIUM)
- `81a2ead3` -- Story 8.4 code review (2 HIGH, 4 MEDIUM)
- `d7ad80e3` -- Story 8.5 code review (3 MEDIUM, escalated to SF2 parser)
- `c285cd29` -- Story 8.10 code review (1 HIGH, 3 MEDIUM)

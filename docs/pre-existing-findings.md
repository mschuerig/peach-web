# Pre-Existing Findings Catalog

Single source of truth for all known pre-existing issues. Every finding has a unique ID and a disposition.

**Dispositions:** OPEN — needs fixing or a story. WONT-FIX — accepted risk with rationale. Closed findings are removed; see git history for details.

## Findings

### PEF-005: merged_statistics rebuilds from scratch on every query

- **Status:** WONT-FIX — premature optimization; no user-visible perf issue yet. Revisit when rhythm data volume grows.
- **Surfaced:** Story 16.2 code review (2026-03-24)
- **Location:** `domain/src/profile.rs` — `merged_statistics()`
- **Description:** `merged_statistics()` collects all metrics from requested keys, sorts O(n log n), and rebuilds Welford/EWMA/trend from scratch on every call. `trend()`, `current_ewma()`, and `discipline_statistics()` all invoke it for multi-key (rhythm) disciplines. No caching.
- **Recommendation:** Cache merged results and invalidate on `add_point`. Matters once rhythm disciplines are actively recording data.

### PEF-007: New statistics types lack Serialize/Deserialize

- **Status:** WONT-FIX — no persistence story requires it yet. Add serde derives when one does.
- **Surfaced:** Story 16.2 code review (2026-03-24)
- **Location:** `domain/src/statistics_key.rs`, `domain/src/types/tempo_range.rs`, `domain/src/types/rhythm_direction.rs`
- **Description:** `StatisticsKey`, `TempoRange`, and `RhythmDirection` have no serde derives. Not needed today (profile is rebuilt from records at hydration), but constrains future persistence strategies. `StatisticsKey` as a HashMap key would need a custom `Serialize` impl or string-based representation.
- **Recommendation:** Add serde derives when a persistence story requires it. No action needed now.

### PEF-014: bridge_event_to_audio_time fallback may over-correct with output latency

- **Status:** OPEN — narrow transient window, low practical impact.
- **Surfaced:** Story 21.3 code review (2026-03-26)
- **Location:** `web/src/components/continuous_rhythm_matching_view.rs` — tap handler fallback path
- **Description:** When `bridge_event_to_audio_time` returns `None` (e.g., during AudioContext startup when `contextTime` or `performanceTime` is 0), the tap time falls back to `AudioContext.currentTime()` (render clock). If `outputLatency` is simultaneously available and non-zero (Chrome/Firefox), the offset calculation subtracts output latency from a time that already reflects the render clock position — effectively double-counting the latency. On Safari, `outputLatency` returns `undefined` → `0.0`, so the two errors cancel. The window where this can occur is extremely narrow (AudioContext startup before `getOutputTimestamp` is populated) and unlikely to coincide with real user taps.
- **Recommendation:** Guard the output latency read: only pass non-zero `output_latency` when `bridge_event_to_audio_time` succeeded (returned `Some`). When the fallback fires, pass `0.0`.

### PEF-015: AudioContext RefCell borrow held across Web Audio API calls

- **Status:** WONT-FIX — safe in single-threaded WASM; no re-entrant borrow paths exist today. Revisit if AudioContext usage becomes async or multi-threaded.
- **Surfaced:** Story 21.4 code review (2026-03-26)
- **Location:** `web/src/adapters/rhythm_scheduler.rs` — `play_click_immediate()`, `schedule_click_at()`, `schedule_click()`
- **Description:** These functions call `ctx.borrow()` and hold the `Ref<AudioContext>` for their entire scope, including through multiple Web Audio JS interop calls (`create_buffer_source`, `create_gain`, `connect_with_audio_node`, `start`). If any of those JS calls ever triggered a synchronous re-entrant Rust callback that attempted to borrow the same `Rc<RefCell<AudioContext>>`, it would panic at runtime. In practice this is safe: WASM is single-threaded, the Web Audio calls are synchronous, and no event callbacks re-enter these paths.
- **Recommendation:** No action needed unless the architecture changes. If AudioContext is ever shared across async tasks or event listeners that could nest, consider extracting a raw `&AudioContext` reference before the interop calls.

### PEF-016: MIDI hot-plug not supported — devices connected after training starts are ignored

- **Status:** OPEN — future enhancement, not blocking.
- **Surfaced:** Story 22.2 code review (2026-03-26)
- **Location:** `web/src/adapters/midi_input.rs` — `setup_midi_listeners()`
- **Description:** `setup_midi_listeners` iterates connected MIDI inputs at call time but does not attach a `statechange` listener on `MidiAccess`. Devices plugged in after training starts are never registered. The user gets no MIDI input and no indication why.
- **Recommendation:** Add a `statechange` listener on `MidiAccess` that attaches `midimessage` handlers to newly connected inputs and removes them from disconnected ones.

### PEF-017: MIDI event.data() errors silently swallowed

- **Status:** OPEN — observability gap, low practical impact.
- **Surfaced:** Story 22.2 code review (2026-03-26)
- **Location:** `web/src/adapters/midi_input.rs` — `setup_midi_listeners()` closure (line ~116)
- **Description:** If `MidiMessageEvent.data()` returns `Err`, the event is silently skipped with no log. If a device systematically returns errors, all MIDI input silently stops working with no diagnostic trace.
- **Recommendation:** Add `log::warn!` on `event.data()` failure for observability.

### PEF-018: Fluent help text uses fragile Unicode escape for paragraph breaks

- **Status:** OPEN — cosmetic risk, low practical impact.
- **Surfaced:** Story 23.1 code review (2026-03-27)
- **Location:** `web/locales/en/main.ftl`, `web/locales/de/main.ftl` — all `help-*-body` keys
- **Description:** Help text strings use `{"\u000A\u000A"}` inline Unicode escapes for paragraph breaks. This is a valid Fluent pattern but fragile — if the rendering layer ever strips or normalizes whitespace, paragraph formatting silently breaks. Fluent supports multiline strings natively, but migrating would touch every help key in both locales.
- **Recommendation:** Consider migrating to Fluent multiline string syntax in a dedicated cleanup story. Low priority since the current pattern works and is consistently applied.

### PEF-013: Merge import dedup uses timestamp-only key, losing sub-second records

- **Status:** WONT-FIX — the training loop physically cannot produce two records of the same type within one second (each round involves listening, thinking, answering). The coarse timestamp key correctly deduplicates re-imports without needing field-by-field matching.
- **Surfaced:** Story 19.1 code review (2026-03-25)
- **Location:** `web/src/adapters/csv_export_import.rs` — `import_merge()`
- **Description:** Merge deduplication keys on `truncate_timestamp_to_second(&timestamp)` only. Two distinct records of the same training type within the same calendar second share a key, so the second is silently skipped as a duplicate. Affects all 4 record types.
- **Recommendation:** Use a composite dedup key including distinguishing fields (e.g., reference_note, target_note for pitch; tempo_bpm, offset_ms for rhythm).

### PEF-019: MIDI ceiling 127 hardcoded across checks written in inconsistent styles

- **Status:** OPEN — maintainability cleanup, no behavioral bug.
- **Surfaced:** Code read-through (2026-06-21)
- **Location:** `domain/src/types/midi.rs` — `MIDINote::try_new`, `MIDINote::transposed`, `MIDIVelocity::try_new`
- **Description:** The MIDI 7-bit ceiling (127) is restated in three runtime range checks, each written a different way: `MIDINote::try_new` uses `raw_value > 127`; `MIDINote::transposed` uses `!(0..=127).contains(&new_value)`; `MIDIVelocity::try_new` uses `!(1..=127).contains(&raw_value)`. The literal `127` also appears in the panic strings (`"0-127"` / `"1-127"`) and doc comments. The two `MIDINote` checks express the same `0..=127` condition in different forms. Note (`0..=127`) and velocity (`1..=127`) share the upper bound but differ at the lower bound (velocity 0 is reserved as note-off), so they are not a single shared condition.
- **Recommendation:** Introduce a named constant for the ceiling (e.g. `MAX_DATA_VALUE: u8 = 127`) and give each newtype an associated `VALID_RANGE` const (`MIDINote` `0..=127`, `MIDIVelocity` `1..=127`) used uniformly by `try_new`; have `transposed` reuse `MIDINote::VALID_RANGE` instead of its own literal. Removes every bare `127` and unifies the check form while preserving the 0-vs-1 distinction. Contained to `midi.rs` + tests; `cargo test -p domain` covers it.

### PEF-020: Duplicated hand-rolled calendar math with inconsistent leap-year handling and magic literals

- **Status:** OPEN — maintainability + divergence risk; no behavioral bug (logic is currently correct).
- **Surfaced:** Code read-through (2026-06-21)
- **Location:** `domain/src/progress_timeline.rs` — `epoch_to_year_month`, `year_month_to_epoch`, `parse_iso8601_to_epoch` (and `is_leap`)
- **Description:** Three functions implement calendar math by hand with substantial duplication and inconsistent style:
  - **Leap February handled two ways.** `epoch_to_year_month` swaps between two literal month-length arrays (`[0,31,29,…]` vs `[0,31,28,…]`). `year_month_to_epoch` and `parse_iso8601_to_epoch` instead use only the 28-day array and add a day via `if m == 2 && is_leap(year) { days += 1 }`. Both are correct, but the same concept is expressed differently, so a future edit can fix one and miss the other.
  - **Repeated literal arrays.** The month-length array appears 4× in production (3× the 28-day form, 1× the 29-day form) plus more copies in the tests.
  - **Near-duplicate loops.** `year_month_to_epoch` and `parse_iso8601_to_epoch` share an almost identical years-loop + months-loop + Feb-adjustment; the latter only additionally adds `day - 1`.
  - **Magic literals.** `86400` is hardcoded at lines 442, 483, 515 even though a named `SECS_PER_DAY` constant exists and is used at line 430. `1970`, `365`/`366`, `3600`, `60` are likewise bare.
  - `is_leap` (the actual Gregorian rule) is, to its credit, defined once and reused.
- **Recommendation:** Extract a single 1-indexed `MONTH_DAYS: [i64; 13]` constant and a `days_in_month(year, month)` helper (`MONTH_DAYS[month] + (month == 2 && is_leap(year)) as i64`); route all three functions through it so leap handling has one definition. Replace bare `86400` with `SECS_PER_DAY` and add named consts for the epoch year and the other time factors. Factor the shared years/months accumulation so `year_month_to_epoch` and `parse_iso8601_to_epoch` stop duplicating it. Contained to `progress_timeline.rs` + tests; `cargo test -p domain` covers it. (Longer term, a vetted date crate would remove this code entirely, but that is a larger dependency decision.)

### PEF-021: Session state-machine event methods are named inconsistently across (and within) sessions

- **Status:** OPEN — naming consistency / API clarity; no behavioral impact. Touches public API, so a rename ripples into the `web/` callers.
- **Surfaced:** Code read-through (2026-06-21)
- **Location:** `domain/src/session/pitch_matching_session.rs`, `pitch_discrimination_session.rs`, `rhythm_offset_detection_session.rs`, `continuous_rhythm_matching_session.rs`
- **Description:** Each session is a state machine whose public methods are driven by external events the UI reports (audio segment finished, user submitted input, feedback display ended, etc.). The names do not consistently express "this handles an external event," and the same event category is named differently across sessions:
  - **Audio/segment finished:** `on_reference_finished` / `on_reference_note_finished` / `on_target_note_finished` (`on_*_finished`) vs. `pattern_finished` (no `on_` prefix).
  - **User input/answer:** `commit_pitch` vs. `handle_answer` vs. `submit_answer` vs. `handle_tap`.
  - **Feedback display ended:** `on_feedback_finished` (pitch matching, pitch discrimination) vs. `feedback_complete` (rhythm offset) — `finished` vs. `complete`, with/without `on_`.
  - **Start:** `start` in three sessions vs. `start_trial` in rhythm offset.
  - Within `pitch_matching_session.rs` specifically, the genuine event handlers split between plain-verb (`adjust_pitch`, `commit_pitch`) and `on_*` (`on_reference_finished`, `on_feedback_finished`) styles. (Note: `show_feedback` there is a `-> bool` getter, not a transition.)
- **Recommendation:** Adopt one convention for externally-triggered transition methods across all four sessions — e.g. an `on_<event>` prefix (`on_reference_finished`, `on_pattern_finished`, `on_answer(...)`, `on_tap(...)`, `on_feedback_finished`, `on_started`/`start`) — and keep plain verbs only for direct imperative commands (`stop`, `reset_training_data`) and `-> T` getters. Apply consistently so a reader can tell event-handlers from commands and queries by name. Mechanical rename, but it crosses the domain/web boundary, so update the session-driver call sites in `web/src` together; `cargo test -p domain` plus a build cover it.

### PEF-022: Boolean getter `show_feedback()` is named as an imperative command

- **Status:** OPEN — naming clarity; no behavioral impact. Touches public API (6 `web/` call sites).
- **Surfaced:** Code read-through (2026-06-21)
- **Location:** `domain/src/session/pitch_matching_session.rs:120`, `pitch_discrimination_session.rs:115`, `rhythm_offset_detection_session.rs:162`
- **Description:** `show_feedback(&self) -> bool` is a query, but its name reads as an imperative command ("show the feedback"), so at a call site `if session.show_feedback()` looks like it performs an action. It is the only getter in these sessions named with an imperative verb — sibling boolean getters use the `is_` convention (`is_last_answer_correct`) and the other getters are nouns (`current_*`, `last_*`, `session_best_*`). Consistent across the three sessions, just consistently mis-shaped.
- **Recommendation:** Rename to a query form matching the existing `is_*` boolean convention, e.g. `is_showing_feedback()` (or `feedback_visible()`). Crosses the domain/web boundary — update the 6 `web/src` call sites with the rename; `cargo test -p domain` plus a build cover it. Related to PEF-021 (both are "name should reveal whether a method is a command, a query, or an event handler"); fixing them together would be natural.

### PEF-023: Long methods with section comments — codebase-wide extract-method / single-level-of-abstraction opportunities

- **Status:** OPEN — pervasive readability/maintainability pattern, not a bug. Codebase-wide; address incrementally, not in one PR.
- **Surfaced:** Code read-through (2026-06-21)
- **Location:** Codebase-wide. Worst in `domain/src/session/*_session.rs` and `web/src/components/*_view.rs`. Quantified scan (in-function imperative "section comment" lines): ~87 total — 37 in `domain/src`, 50 in `web/src`. Top files: `pitch_discrimination_session.rs` (10), `pitch_matching_view.rs` (8), `pitch_matching_session.rs` (8), `continuous_rhythm_matching_view.rs` (7), `rhythm_offset_detection_view.rs` (6), `pitch_discrimination_view.rs` (6), `rhythm_offset_detection_session.rs` (6). Exemplar: `pitch_matching_session.rs::commit_pitch`.
- **Description:** A recurring style pattern in which methods grow long because they do several things at mixed levels of abstraction, signposted by inline imperative comments (`// Update profile`, `// Persist record`, `// Map trial result…`) that label sub-operations. Three linked signals:
  - **Section comments = missed Extract Function opportunities** — the comment is effectively the extracted method's name.
  - **Mixed abstraction within one method** (Single Level of Abstraction violation) — high-level intent interleaved with low-level mechanics (e.g. in `commit_pitch`, "record a completed trial / advance state" sits next to `target_note.abs_diff(ref_note)` and `interval == 0` discipline classification).
  - **Unbundled context** — related values threaded as loose locals (`ref_note`, `target_note`, `interval`, `discipline`, `key`, `metric`) drive an imperative style; behavior that belongs on a data type, or in a pure derivation, spills into the method body instead.
  - Method length itself is a **symptom, not the cause**: long `match` arms and verbose struct construction are fine; length that comes from multiple responsibilities + mixed altitude is the issue. (Not lint-enforced — `clippy::too_many_lines` is pedantic and off in this project.)
- **Recommendation:** Treat as an incremental, codebase-wide cleanup (scan, then refactor slice by slice):
  - Where an inline comment labels a step, extract a named method/function so the name carries the intent.
  - Move derivations onto the data type they concern (e.g. `discipline()`/`statistics_key()`/`metric()` onto `Completed*Trial`) — behavior on data.
  - Separate pure derivation from effects (functional core / imperative shell); keep state-machine transition skeletons short and inline.
  - Bundle related locals into a small struct instead of threading them. In Rust this is zero-cost (statically dispatched, inlined) and additionally reduces borrow-checker friction, since helpers that take the bundled value by reference do not re-borrow `self`.
  - Target one level of abstraction per method. Do **not** mechanically extract every comment — avoid a swarm of single-use `&mut self` privates ("method soup"), which fragments logic and can reintroduce borrow conflicts.
  - **For Leptos view bodies specifically (the `*_view.rs` hotspots):** extract `view!` fragments into named component functions (or plain `fn(...) -> impl IntoView`) whose parameter list documents the fragment's inputs — the pattern already established by `SettingsRow`, `NavItem`, `ProgressCard`. Type any *time-varying* input as `Signal<T>` / `Memo<T>` / `impl Fn() -> T`, not a plain `T`. Refactoring hazard: when lifting an inline reactive interpolation (`{move || sig.get()}`) into a parameter, thread the **signal** through, not a `.get()` snapshot — the snapshot form compiles and reads cleaner but silently freezes the fragment (renders once, never updates). The signature is the safeguard: it forces the reactive-vs-constant decision to be explicit. Same "don't over-extract" caution as above — cut at meaningful seams (a card, a row, a control), not every `<div>`.
  - Applies to both domain logic and Leptos view components. No behavioral change; `cargo test -p domain` + a build cover each slice.

### PEF-024: `App()` mixes context wiring, side-effect kickoff, and pure domain logic in one component body

- **Status:** OPEN — readability/testability cleanup, no behavioral bug. Instance of the PEF-023 pattern, but with a domain-logic-in-the-view angle worth its own entry.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/app.rs` — `App()` (L.125–343), specifically the post-setup section L.167–291.
- **Description:** `App()` does five separable jobs in one body: (1) create + `provide_context` the app-wide signals/managers (L.129–161); (2) an async hydration `spawn_local` (L.167–247); (3) a worklet-asset prefetch `spawn_local` (L.249–267); (4) install a `popstate` listener + `on_cleanup` (L.269–291); (5) render the router `view!` (L.293–342). Jobs 2–4 are each self-contained "fire a side effect after mount" blocks signposted by section comments — the PEF-023 shape. The sharpest sub-issue: the record-grouping logic *inside* the hydration closure (L.183–228) is pure data transformation — given `&[TrainingRecord]`, produce a `HashMap<StatisticsKey, Vec<MetricPoint>>` with the incorrect-record skips, the non-finite-timestamp guard, and the per-key timestamp sort — with no Leptos, async, or signals. It currently lives inside a component's async closure, so it is not unit-testable without a browser despite being ordinary domain logic.
- **Recommendation:** Two-level extraction. (a) Move the L.183–228 grouping into `domain` as a pure `fn` (e.g. `group_metric_points(records: &[TrainingRecord]) -> HashMap<StatisticsKey, Vec<MetricPoint>>`), next to `StatisticsKey`/`MetricPoint`, so it is covered by `cargo test -p domain`. (b) In `app.rs`, extract three private helpers — `spawn_hydration(...)`, `spawn_worklet_prefetch(...)`, `install_popstate_listener(...)` — so `App()` reads as build → provide → kick off effects → `view!`. Constraint for the reader: these must be plain `fn`s called *inline within `App()`*, not from a detached context, because the `on_cleanup` (L.286) and the `_popstate_closure` `StoredValue` (L.285) depend on the component's reactive owner scope. No behavioral change; the domain `fn` gets unit tests, the `app.rs` helpers are covered by a build.
  - **On extracting the `view!` (the optional step b variant):** the same view-fragment extraction technique as PEF-023 applies — a param'd component/function typed with `Signal<T>` for reactive inputs. But note `App()`'s own view is a *weak* showcase for it: its inputs are almost entirely `provide_context` values, not locals, so an extracted `AppShell` would have a near-empty parameter list. Its real interface is "which contexts it reads" — which a parameter list cannot express (this is the separate implicit-context-interface concern affecting all the top-level views, which each pull up to ~11 `use_context` calls with zero props). The parameter-list-as-interface payoff is largest in the training views (the PEF-023 hotspots), where many locals are computed then interpolated. So for `App()`, prioritize the effect/domain extractions above; treat lifting the router markup into `AppShell` as cosmetic.

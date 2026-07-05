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

### PEF-025: User-facing storage-error string is a hardcoded English literal that bypasses i18n (and the i18n CI gate)

- **Status:** OPEN — localization gap + a blind spot in the new i18n CI gate; no behavioral bug.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/bridge.rs:72–74` — `RecordPort::save_record`. Rendered by all four training views (`if let Some(msg) = storage_error.get()`): `pitch_matching_view.rs:949`, `pitch_discrimination_view.rs:911`, `continuous_rhythm_matching_view.rs:862`, `rhythm_offset_detection_view.rs:837`.
- **Description:** On a storage write failure, `save_record` sets `error_signal` to the raw literal `"Training data may not have been saved. Training continues."`. Every other user-facing string in the app is resolved through Fluent (`move_tr!` / `tr!`); this one is a bare Rust `String` rendered verbatim in the views. Two problems: (1) German users see it in English; (2) it is invisible to the i18n key-integrity CI gate — that gate checks locale parity and that literal `tr!`/`move_tr!` keys exist, so a string that never becomes a key slips past it. The guard rail structurally cannot catch this class of miss.
- **Recommendation:** Route the message through Fluent. `RecordPort` is a plain struct in `bridge.rs` with no reactive/i18n scope, so it cannot call `move_tr!` itself. Two options: (a) have the port set an error *key* (e.g. `error_signal: RwSignal<Option<&'static str>>` holding a Fluent key like `"storage-write-failed"`) that each view resolves via `move_tr!` at render time — cleanest, and keeps the CI gate effective; or (b) pass a pre-resolved localized string into `RecordPort::new` at construction (the view has i18n context there). Add the `storage-write-failed` key to both `en` and `de` `main.ftl`. Related to PEF-026 (same method, same "may not have been saved" wording). Covered by a build + the i18n gate once the key exists.

### PEF-026: `save_record` reports write failures to the user but silently drops records when the store isn't ready

- **Status:** OPEN — asymmetric failure reporting; low likelihood, real gap. Companion to PEF-025.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/bridge.rs:58–77` — `RecordPort::save_record`.
- **Description:** The method has two failure paths that are handled inconsistently. When the async IndexedDB write fails (L.70–75), it logs and sets the user-facing `error_signal`. But when the store isn't yet available (`store_signal.get_untracked()` is `None`, L.59–65), it drops the record with only a `log::warn!` and no user signal. Both outcomes mean "this record may not have been saved," yet only one informs the user — and the message text in the other path (PEF-025) literally promises to say so. A trial completed before IndexedDB hydration finishes is silently lost. Likelihood is low (hydration is fast and the user must complete at least one trial first), but the inconsistency is real and the silent-drop path is the more surprising of the two.
- **Recommendation:** Make both paths report consistently — set the same user-facing error signal (the localized key from PEF-025) on the store-not-available path too, or, if early-record loss is deemed acceptable, add a comment stating that explicitly so the asymmetry reads as intentional rather than an oversight. Fixing alongside PEF-025 is natural (same method, same message). Covered by a build.

### PEF-027: `vary_loudness` threaded as raw `f64` despite an existing `UnitInterval` newtype (the lone untyped getter in `UserSettings`)

- **Status:** OPEN — newtype-consistency / make-illegal-states-unrepresentable gap; latent invariant not enforced, no current behavioral bug.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `domain/src/ports.rs:66` (`UserSettings::vary_loudness`). Value threaded raw through: `domain/src/session/pitch_matching_session.rs` (`session_vary_loudness` field :71, snapshot :165, use :319, `calculate_target_amplitude` param :385), `pitch_discrimination_session.rs` (:65, :168, :353, :398), and the adapters `web/src/adapters/default_settings.rs:28`, `localstorage_settings.rs:145`. Consumed as integer percent in `web/src/components/settings_view.rs:184`.
- **Description:** `UserSettings::vary_loudness(&self) -> f64` is the only raw-primitive getter in the `UserSettings` port; its seven siblings all return domain newtypes (`NoteRange`, `NoteDuration`, `Frequency`, `TuningSystem`, `Duration`, `TempoBPM`, `HashSet<StepPosition>`). The value is a 0.0–1.0 knob — exactly the `UnitInterval` newtype that already exists (`domain/src/types/amplitude.rs`, clamps to `0.0..=1.0`) and is even named in the port's own comment (`// 0.0-1.0 (UnitInterval range)`). So the type exists and is referenced but not used. The raw `f64` is carried through ~8 signatures (port → both sessions' `session_vary_loudness` field + settings snapshot → `calculate_target_amplitude` → the two adapters) and only becomes a type at the output end, where `calculate_target_amplitude` already correctly returns `AmplitudeDB`. Note the distinction: the *input* wants `UnitInterval`; the *output* (`AmplitudeDB`) is already typed. Latent-correctness angle: `calculate_target_amplitude` computes `range = vary_loudness * AMPLITUDE_VARY_SCALING` with only a `<= 0.0` early return and no upper bound — the `[0,1]` invariant is assumed mid-pipeline rather than enforced at the boundary (the final `AmplitudeDB::new` clamp bounds the dB result, not the knob).
- **Recommendation:** Change `UserSettings::vary_loudness` to return `UnitInterval` (or a dedicated `VaryLoudness` newtype if the concept deserves its own domain name; `UnitInterval` is the ready-made fit). Thread `UnitInterval` through the session fields and the `calculate_target_amplitude` parameter, calling `.raw_value()` only at the final multiply. Have the adapters wrap at read (`UnitInterval::new(...)` in `default_settings`/`localstorage_settings`), which also moves the clamp to the boundary. `settings_view` already works in integer percent, so it constructs the value on write. Crosses the domain/web boundary — the port change ripples into 2 adapters + 2 sessions + their tests; `cargo test -p domain` plus a build cover it. Same newtype discipline the codebase otherwise follows everywhere (see the Stage 1 newtypes); this is the one getter that escaped it. Part of the broader theme catalogued in PEF-028.

### PEF-028: Domain quantities carried as raw primitives despite an existing newtype (theme; largest cluster is cents)

- **Status:** OPEN — codebase-wide newtype-consistency theme, not a bug. Address incrementally; the persisted layer is gated on a serde change (see below). PEF-027 (`vary_loudness`) is one instance of this theme.
- **Surfaced:** Code read-through (2026-07-05, sweep prompted by PEF-027)
- **Location:** Multiple. Grouped by the newtype that already exists but is bypassed:
  - **`Cents` (the largest cluster).** Cents are represented as raw `f64` across the whole pitch pipeline: `domain/src/tuning.rs` (`cent_offset()`, `total_cent_offset()`, `just_intonation_cents()` all `-> f64`); `domain/src/training/pitch_matching.rs` (`initial_cent_offset`, `user_cent_error` — fields, `new` params, and getters on both `PitchMatchingTrial` and the completed type); `domain/src/session/pitch_discrimination_session.rs` (`session_best_cent_difference: Option<f64>`, `last_cent_difference() -> Option<f64>`); the pitch-matching slider inputs `adjust_pitch(value: f64)` / `commit_pitch(value: f64)` / `calculate_adjusted_frequency(value: f64)` and `PITCH_SLIDER_CENTS_RANGE: f64` (`pitch_matching_session.rs`); `domain/src/records.rs` (`cent_offset`, `initial_cent_offset`, `user_cent_error` — **persisted**); and the adapter math `web/src/adapters/audio_soundfont.rs` (`cents_to_pitch_bend(cents: f64)`).
  - **`MIDIVelocity`.** Velocity constants declared as raw `u8`: `domain/src/session/pitch_matching_session.rs:22` `PITCH_MATCHING_VELOCITY: u8 = 63`; `web/src/adapters/rhythm_scheduler.rs:39,42` `ACCENT_VELOCITY: u8 = 127`, `NORMAL_VELOCITY: u8 = 80`.
  - **`RhythmOffset` (partially adopted).** The newtype *is* used at some boundaries (`rhythm_offset.ms()`, `RhythmDirection::from_offset_ms(...)`), but raw `offset_ms: f64` persists in `domain/src/records.rs`, `domain/src/training/continuous_rhythm_matching.rs` (`mean_offset_ms: f64`), the session math (`rhythm_offset_detection_session.rs`), and the view signal `continuous_rhythm_matching_view.rs:114` (`tap_offset_ms`).
  - **`note_gap` — missing sibling newtype (no type exists yet).** Unlike the other clusters, this is not a bypassed newtype but an *inconsistent* one: `UserSettings::note_duration` returns the `NoteDuration` newtype, which owns its `0.3..=3.0` clamp — but its sibling `UserSettings::note_gap` returns a raw std `Duration` with the `0.0..=5.0` bound as a magic literal in the adapter (`web/src/adapters/localstorage_settings.rs:150`). The invariant lives in the adapter for one of a pair of otherwise-parallel duration settings. (The adapter-side clamp itself is *correct* — `Duration::from_secs_f64` panics on negative/NaN — the issue is only that the bound isn't owned by a type the way `NoteDuration`'s is.) A `NoteGap` (or shared duration) newtype would put the `0.0..=5.0` invariant next to `NoteDuration`'s, making the pair symmetric.
- **Description:** The codebase's Stage-1 discipline is to wrap named quantities in newtypes, and it does so consistently for `Frequency`, `MIDINote`, `TempoBPM`, `Duration`, etc. But several quantities that *have* a matching newtype are still threaded as raw primitives, so signatures don't reveal their unit and unrelated `f64`s can be mixed freely. `Cents` is the worst case — a `Cents` type exists yet cents flow as bare `f64` from the tuning math through the trial/record data model into the session getters and out to the UI. Two important qualifiers:
  - **`Cents` (and `RhythmOffset`) are not `#[serde(transparent)]`** — `Cents` has a `pub raw_value: f64` field and serializes as `{"raw_value": ...}`, not a bare number. So replacing raw `f64` with the newtype in the **persisted** `records.rs` types (and anything CSV-exported for iOS compat) would change the wire format and break existing stored data unless `#[serde(transparent)]` is added to the newtype first.
  - **`Cents` has a public field and no invariant** ("unrestricted f64"), so its payoff here is *semantic labeling and unit-safety in signatures*, not value validation. Worthwhile, but a weaker win than the validating newtypes; if adopting it, consider also privatizing the field and adding constructors to match the sibling types.
- **Explicitly not part of this finding (legitimately raw):** percentages (`difficulty_pct`, spectrogram `*_percent` — no `Percentage`/`UnitInterval` fit and no type exists); audio-clock times and epoch seconds (`tap_time`, `gap_scheduled_time`, timestamp secs — no time newtype exists); the generic `value: f64` in the profile/timeline metric ports (deliberately polymorphic across disciplines); and scalar tuning factors/durations that are genuinely unitless constants.
- **Recommendation:** Treat as incremental, and split by layer:
  - **Safe now (no wire format):** adopt `Cents` in the domain-logic + in-memory layer — `tuning.rs` returns, the in-memory `PitchMatchingTrial`/completed fields and getters, the session cent getters, and the slider `value` params — calling `.raw_value` only at arithmetic. This is where most of the readability win lives.
  - **Gated:** before touching the **persisted** `records.rs` fields (or CSV), add `#[serde(transparent)]` to `Cents`/`RhythmOffset` so the newtype serializes identically to the current `f64`; verify against a stored-data round-trip and the CSV import/export tests. Only then migrate the record structs.
  - **Quick win:** the velocity constants (`PITCH_MATCHING_VELOCITY`, `ACCENT_VELOCITY`, `NORMAL_VELOCITY`) → `MIDIVelocity` consts are small, self-contained, and touch no wire format — a good standalone first slice.
  - Finish `RhythmOffset` adoption in the same spirit once the serde-transparent change lands.
  - Related: PEF-027 (the `vary_loudness`/`UnitInterval` instance) and PEF-019 (MIDI constants) are the same "use the domain newtype the codebase already established" discipline. `cargo test -p domain` + the CSV/round-trip tests + a build cover each slice.

### PEF-029: Default settings duplicated between an unused `DefaultSettings` and inline literals in `LocalStorageSettings` (already drifting)

- **Status:** OPEN — duplication with active divergence risk; one latent inconsistency already present. No user-visible bug today.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/adapters/default_settings.rs` (the whole `DefaultSettings` impl) and `web/src/adapters/localstorage_settings.rs` (the `UserSettings` impl fallbacks + `get_*` default arguments, `:121–159`).
- **Description:** `DefaultSettings` is a full `UserSettings` implementation whose entire purpose is to be the canonical default values — and it is `#[allow(dead_code)]`, never wired in (comment: "Planned fallback for Settings view (Epic 2, story 2.1)", a stale reference given current epics are in the 23.x range). Meanwhile `LocalStorageSettings` re-hardcodes every default inline as fallback literals, several more than once: the note-range bounds `36`/`84` appear ~5× (the two `get_u8` default args, the two `MIDINote::new` unwrap fallbacks, and the `NoteRange` unwrap fallback). Two independent sources of truth for the same defaults, free to drift — and one already has:
  - `tempo_bpm()` reads `get_u16("peach.tempo_bpm", 80)` (literal `80` when the key is **absent**) but on a **parse failure** falls back to `.unwrap_or_default()` = `TempoBPM::DEFAULT`. If `TempoBPM::DEFAULT != 80`, a missing key and an unparseable value yield *different* tempos, and neither path agrees with `DefaultSettings::tempo_bpm()` (which returns `TempoBPM::default()`). The literal `80` should be `TempoBPM::DEFAULT`.
- **Recommendation:** Establish one source of truth for defaults. Cleanest: have `LocalStorageSettings` delegate each per-key default to `DefaultSettings` (e.g. read the stored value, fall back to `DefaultSettings.<getter>()`), which removes every duplicated literal, makes the absent-vs-invalid paths agree, and lets the `#[allow(dead_code)]` come off. Alternatively, extract the default values into shared `const`s both impls reference. Either way, replace the bare `80` / `36` / `84` / `440.0` literals with the named constants the domain types already expose (`TempoBPM::DEFAULT`, etc.). Contained to the two adapter files; covered by a build + settings round-trip tests.

### PEF-030: `StepPosition` ⇄ index mapping hand-rolled twice (inversely) in the adapter instead of on the type

- **Status:** OPEN — duplicated bidirectional mapping with drift risk; no behavioral bug. Related to PEF-021 (naming/mapping consistency) and the `Interval::csv_code`/`from_csv_code` precedent.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/adapters/localstorage_settings.rs` — `set_enabled_gap_positions` (`:69–86`, variant → `0..3`) and `get_enabled_gap_positions_static` (`:89–104`, `"0".."3"` → variant). Type: `domain/src/types/step_position.rs`.
- **Description:** The `StepPosition` ⇄ integer-index correspondence is encoded three times: `set_enabled_gap_positions` maps each variant to `0..3` via a `match`, `get_enabled_gap_positions_static` maps the string indices back via the inverse `match`, and `StepPosition::ALL` already implies the same ordering (`First=0 … Fourth=3`). The two adapter `match`es are hand-maintained inverses of each other; adding or reordering a variant (e.g. a `Fifth`) requires editing both in sync, and neither is checked against `ALL`. The domain type owns no `index()`/`from_index()`, so the persistence encoding lives in the web adapter rather than next to the type it encodes — unlike `Interval`, which keeps `csv_code()`/`from_csv_code()` on the type.
- **Recommendation:** Move the mapping onto `StepPosition`: an `index(&self) -> u8` and `from_index(u8) -> Option<StepPosition>` (or derive both from `ALL`, e.g. `ALL.iter().position(...)` / `ALL.get(i)`), then have both adapter methods call them. One source of truth, adjacent to the enum, and reused by any future serializer. Contained to `step_position.rs` (+ its tests) and the two adapter methods; `cargo test -p domain` + a build cover it.

### PEF-031: A single un-deserializable record silently wipes all training history from the UI

- **Status:** OPEN — latent data-visibility bug; low frequency today but the likelihood rises with every record-schema change. No corruption (data stays on disk), but the user's whole history disappears from the app.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/adapters/indexeddb_store.rs` — `fetch_all_records` (`:132–169`, the four `serde_wasm_bindgen::from_value(...).map_err(...)?` calls). Caller: `web/src/app.rs:172–181`.
- **Description:** `fetch_all_records` propagates any single deserialization failure with `?`, so one malformed entry in *any* store makes the whole method return `Err`. The hydration caller (`app.rs:177–180`) turns that `Err` into `Vec::new()`, so the profile and progress timeline hydrate from nothing — the user's entire training history vanishes from the UI (the records remain in IndexedDB, but nothing loads, on every launch, until the offending entry is gone). The risk is structural: training records have **no schema versioning**. `DB_VERSION` guards object-*store* creation, but the record *shapes* evolve freely (e.g. iOS-alignment field additions). By standard serde semantics, adding a new non-`Option` field without `#[serde(default)]` causes every pre-existing record to fail `from_value` — so a routine change to a record struct silently erases all prior history on the next load. One bad row poisons the entire batch, across all four stores.
- **Recommendation:** Make hydration resilient to per-record failure. In each fetch block (or in the DRY'd helper from PEF-032), handle a `from_value` error by `log::warn!`-ing and skipping that record rather than `?`-aborting the batch — hydrate every record that *does* parse. Optionally count skipped records and surface a non-fatal notice. Separately, consider adding a version/`#[serde(default)]` discipline to the record types so schema evolution degrades gracefully by design. Covered by `cargo test`-style adapter tests seeding a store with one bad + several good records and asserting the good ones still load.

### PEF-032: `fetch_all_records` is manually maintained, non-exhaustive, and duplicated per variant (and `STORE_NAMES` silently depends on `DB_VERSION`)

- **Status:** OPEN — maintainability footgun with silent-failure mode; the file's own doc comment flags it. No behavioral bug today.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/adapters/indexeddb_store.rs` — `fetch_all_records` (`:132–169`); registry `STORE_NAMES` (`:20–25`) and `DB_VERSION` (`:14`) / `onupgradeneeded` (`:51–80`).
- **Description:** `save_record` and `TrainingRecord::store_name()` dispatch through exhaustive `match`es, so the compiler forces them to cover every variant. `fetch_all_records` does not: it is four hand-written, near-identical blocks (`fetch_jsvalues_from_store` → `from_value` → wrap in the matching `TrainingRecord` variant), differing only in the store constant, the concrete record type, and the variant constructor. The method's own doc comment admits the gap: "The compiler enforces exhaustive matches in `save_record` and `store_name`, but this method must be updated manually." Forget to add a block when introducing a discipline and that discipline's records simply never hydrate — no compile error, no runtime error, just missing data.
- **Recommendation:** DRY the four blocks into a generic helper, e.g. `async fn fetch_and_wrap<T: DeserializeOwned>(&self, store: &str, wrap: impl Fn(T) -> TrainingRecord) -> Result<Vec<TrainingRecord>, StorageError>`, and (this is the key part) add a guard test that iterates `STORE_NAMES` and asserts each is covered by a fetch — turning the silent gap into a CI failure. The generic helper is also the natural home for PEF-031's skip-and-log-per-record behavior, so fix the two together.
- **Related (folded in — C): `STORE_NAMES` silently depends on a `DB_VERSION` bump.** `STORE_NAMES`' doc calls it "a single source of truth" from which "all store creation, deletion, and iteration derive." But store creation happens only inside `onupgradeneeded`, which the browser fires only when `DB_VERSION` increases. So adding an entry to `STORE_NAMES` *without* bumping `DB_VERSION` means existing users' databases never gain the new store, and every save/fetch against it fails with a missing-store error — while a fresh install works fine, making it easy to miss in testing. The registry centralizes the *name* but not its *activation*. Recommendation: document the coupling directly on `STORE_NAMES` ("adding an entry requires bumping `DB_VERSION`"), or restructure so the version derives from / is checked against the registry so the two cannot drift.

### PEF-033: `.get()` used in an imperative poll loop where the convention is `.get_untracked()`

- **Status:** OPEN — cleanup / convention consistency; functionally a no-op today, no bug.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/adapters/audio_context.rs:101` — the gesture-wait loop in `ensure_audio_ready` (`while audio_needs_gesture.get()`).
- **Description:** The loop polls `audio_needs_gesture.get()` every 100ms inside a plain async task (spawned from the training view), i.e. an imperative context with no active reactive Observer. The project's documented convention (and `MEMORY.md`) is to use `.get_untracked()` in imperative code and reserve `.get()` for reactive scopes. It is harmless here — `audio_needs_gesture` is a root-owned context signal created in `App()` (never disposed on navigation), and with no tracking scope active `.get()` behaves identically to `.get_untracked()` — so this is purely stylistic drift from the codebase's own rule, not a correctness issue.
- **Recommendation:** Change to `audio_needs_gesture.get_untracked()` to match the convention and make the intent (imperative poll, no subscription) explicit. Trivial, contained to one line. Optional follow-up: a codebase-wide sweep for `.get()` in non-reactive contexts (spawned tasks, event handlers) would confirm whether this is isolated or a small recurring pattern worth a single cleanup pass. Covered by a build.

### PEF-034: `[DIAG]`-tagged debug logs look like leftover audio-investigation instrumentation (9 sites, 6 files)

- **Status:** OPEN — cleanup / housekeeping; needs an intent decision (keep vs remove). No behavioral impact.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** Nine `log::debug!("[DIAG] …")` sites across six files, all logging audio-context state / frequency / gain:
  - `web/src/adapters/audio_context.rs:31` (AudioContext reused) and `:54` (AudioContext created — includes the `baseLatency`-via-`Reflect::get` workaround at `:44–51`).
  - `web/src/adapters/audio_oscillator.rs:137` (`play`) and `:153` (`play_for_duration`).
  - `web/src/adapters/audio_soundfont.rs:246` (`SoundFontNotePlayer::play`).
  - `web/src/components/pitch_matching_view.rs:470`, `continuous_rhythm_matching_view.rs:306`, `rhythm_offset_detection_view.rs:342`, `pitch_discrimination_view.rs:400` (each an `onstatechange` handler log).
- **Description:** These `[DIAG]`-prefixed `log::debug!` calls form a single coordinated instrumentation campaign — an audio-state / latency investigation threading AudioContext state through the player adapters and the four training views' `onstatechange` handlers. The consistent prefix and the hand-rolled `baseLatency` `Reflect::get` read (web-sys doesn't expose it) mark them as temporary diagnostics rather than intended permanent logging. At `log::debug!` they are silent under normal release log levels, so there is no runtime cost — this is purely about whether they are meant to stay.
- **Recommendation:** Decide intent once, apply across all nine. If permanent, drop the `[DIAG]` prefix (it's noise) and keep them as ordinary debug logs. If they were investigation scaffolding (most likely), remove all nine (and the `baseLatency` `Reflect` read with them). A single grep for `[DIAG]` finds the full set. Covered by a build.

### PEF-035: Auto-expired oscillator notes never mark their handle stopped, so `active_handles` accumulates for the whole session

- **Status:** OPEN — latent resource/semantics bug; bounded per session and reclaimed on `stop_all()`, so no user-visible failure today.
- **Surfaced:** Code read-through (2026-07-05)
- **Location:** `web/src/adapters/audio_oscillator.rs` — `play_for_duration` (`:144–175`), `create_and_start` (`:88–123`), `prune_stopped` (`:84–86`), `OscillatorHandleInner.stopped` / `PlaybackHandle::stop` (`:11–51`).
- **Description:** `play_for_duration` schedules the oscillator to end with `stop_with_when(stop_time)` (Web Audio clock), but nothing sets `OscillatorHandleInner.stopped = true` when that scheduled stop actually fires — there is no `onended` handler. Only the explicit `PlaybackHandle::stop()` sets the flag. Three consequences: (1) `prune_stopped()` retains every `!is_stopped()` handle, so each naturally-expired note lingers in `active_handles` for the entire session, reclaimed only by `stop_all()` — a session playing many timed notes grows the Vec one entry per note. (2) `is_stopped()` returns `false` for a note the browser has already stopped — the flag is semantically wrong. (3) `stop_all()` then calls `osc.stop()` on already-ended oscillators (the `if !inner.stopped` guard passes), which can `Err` and emit a `log::warn!` per stale handle. None of this breaks playback, and navigation/`stop_all()` bounds the growth, so it is latent rather than user-visible.
- **Recommendation:** Wire `osc.set_onended(...)` in `create_and_start` to set the handle's `stopped = true` when the scheduled stop fires (guarding for the borrow, since the closure runs later). Then `prune_stopped()` reclaims expired notes, `is_stopped()` is honest, and `stop_all()` skips already-ended oscillators. Contained to `audio_oscillator.rs`. Covered by a build; a headless test is awkward (real Web Audio timing), so verify via the app.

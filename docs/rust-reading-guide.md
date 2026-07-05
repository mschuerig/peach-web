# Peach-Web: A Rust Reading Guide

A guided, linear tour of this codebase. The goal is twofold: understand *this*
app, and sharpen your Rust along the way. Read the files in the order given.
Each stop tells you **what to look at**, **why it's built that way**, and
**what an inexperienced Rust developer might miss**.

The tour climbs from the simplest, purest code (small value types) up to the
messiest, most browser-entangled code (Leptos components, FFI). That ordering is
deliberate: every layer only depends on the ones before it, so you never have to
hold un-read code in your head.

## The big picture first

This is a **Cargo workspace** (`Cargo.toml` at the root) with three crates:

- `domain/` — pure Rust. No browser, no async runtime, no I/O. Just types,
  math, and state machines. Fully unit-tested. This is the heart.
- `web/` — the Leptos (CSR/WASM) UI plus *adapters* that connect the pure
  domain to real browser APIs (audio, IndexedDB, MIDI, localStorage).
- `synth-worklet/` — a tiny separate WASM module compiled to a C-ABI, loaded
  into a browser AudioWorklet to synthesize sound in the audio thread.

The architecture is **hexagonal (ports & adapters)**. The domain defines
*traits* it needs ("ports"); the web crate provides *implementations*
("adapters"). The domain never imports the web crate — dependencies point
inward. Keep this in mind throughout: when domain code says `Box<dyn
ProfileUpdating>`, the real implementation lives over in `web/src/bridge.rs`.

Read `Cargo.toml` (root) now. Note:

- `resolver = "2"` — the modern Cargo feature resolver.
- `[profile.release]` with `opt-level = 'z'`, `lto = true`,
  `codegen-units = 1`. These optimize for **small WASM binary size**, not raw
  speed. `'z'` means "optimize aggressively for size." This matters because the
  whole app downloads to a browser.
- `[workspace.dependencies]` declares `serde` once so all crates share a version.

---

## Stage 1 — The newtype pattern (domain value types)

This codebase is built on **newtypes**: tiny structs wrapping a single
primitive, giving it a name and enforcing its invariants. Read these in order.

### 1. `domain/src/error.rs`

Start here — it's 28 lines and defines the domain's error vocabulary.

- `#[derive(Debug, Error)]` with `thiserror`. The `#[error("...")]` attribute
  generates the `Display` impl for you. `{0}` interpolates a tuple field;
  `{min}`/`{max}` interpolate named struct-variant fields.
- **Idiom:** one error enum per crate/module, variants describe *what invariant
  was violated*, not stack traces. This is the standard Rust library-error
  style.
- **Easy to miss:** `thiserror` is a *compile-time* macro with zero runtime
  cost. It's for libraries. (Its sibling `anyhow` is for applications — not used
  in the pure domain, on purpose.)

### 2. `domain/src/types/frequency.rs`

The canonical newtype. Read every line; it's the template for ~15 sibling files.

```rust
pub struct Frequency { raw_value: f64 }
```

- The field is **private**. You cannot build a `Frequency` with a bad value from
  outside the module — the only doors in are `new`/`try_new`, which validate.
  This is "make illegal states unrepresentable." Once you hold a `Frequency`,
  it's *guaranteed* positive and finite. No downstream code needs to re-check.
- **The two-constructor idiom** (you'll see it everywhere):
  - `try_new(...) -> Result<Self, DomainError>` — fallible, for untrusted input.
  - `new(...) -> Self` — calls `try_new().expect(...)`, panics on bad input.
    Use only when the value is a known-good literal/constant.
  - **Why both?** Panicking is right for *programmer errors* (a hard-coded
    440.0 can't be wrong); `Result` is right for *runtime data* (a number
    parsed from a CSV might be garbage). Rust pushes you to decide which case
    you're in. Notice the doc comments literally say "Use `try_new()` when input
    is not guaranteed valid."
- `pub const CONCERT_440: Frequency = ...` — an **associated const**. Because the
  struct is just an `f64`, it can be constructed in a `const` context.
- `#[derive(Clone, Copy, ...)]` — `Copy` because it's a single `f64`. Cheap value
  semantics: it's passed by copy, not by reference, all over the codebase.
  **Easy to miss:** `Copy` is opt-in and only legal when every field is `Copy`.
- `PartialEq, PartialOrd` but **not** `Eq, Ord`. Floats can be `NaN`, so they
  only satisfy *partial* ordering. Rust enforces this — you literally cannot
  derive `Eq` for a type containing `f64`. Compare with the next file.
- `Serialize, Deserialize` (serde) — and a test that round-trips through JSON.
  Serialization matters because profiles/records get persisted and exported.

### 3. `domain/src/types/midi.rs`

Now contrast with an integer newtype (`MIDINote`, `MIDIVelocity`).

- It **does** derive `Eq, Hash, Ord` — integers have total ordering, so
  `MIDINote` can be a `HashSet`/`HashMap` key (and it is, later).
- `name()` returns an owned `String` (`format!` allocates). Note the octave math
  in a comment — domain knowledge captured in code.
- `random(range: RangeInclusive<u8>)` — takes a range *type*, used as
  `MIDINote::random(36..=84)`. `36..=84` is literally a value of type
  `RangeInclusive<u8>`. Ranges are first-class values in Rust, not just loop
  syntax.
- `transposed(self, by: DirectedInterval) -> Result<Self, _>` — note it widens
  `u8` to `i16` to do signed arithmetic safely, then range-checks before
  narrowing back. **Easy to miss:** the `as` casts here are deliberate and
  bounded; `as` between integers silently truncates, which is why the check
  comes *first*.
- `(0..=127).contains(&new_value)` — idiomatic range membership test, clearer
  than `new_value >= 0 && new_value <= 127`.

### 4. Skim the rest of `domain/src/types/`

You don't need every line, but open these for the specific idea each teaches:

- `cents.rs`, `amplitude.rs` (`AmplitudeDB`, `UnitInterval`),
  `duration.rs` — more newtypes; confirm the pattern is uniform.
- `interval.rs` — **read the top ~120 lines carefully.** This is the richest
  type. `Interval` is a C-like `enum` with **explicit discriminants** equal to
  semitone counts (`Prime = 0 ... Octave = 12`). Then `semitones()` is just
  `*self as u8` — casting an enum to its discriminant. Note the trio
  `short_label()`, `csv_code()`, `from_csv_code()` returning/parsing
  `&'static str` — these are how the enum maps to persisted CSV and to i18n keys
  (`display_name()` returns translation keys like `"interval-minor-second"`, not
  English!). `all_chromatic()` returns a `&'static [Interval]` — a slice into a
  compile-time-constant array, zero allocation.
- `note_range.rs`, `tempo.rs`, `tempo_range.rs`, `detuned.rs`,
  `rhythm_offset.rs`, `step_position.rs`, `sound_source.rs`,
  `rhythm_direction.rs` — same shape, domain-specific invariants.
- `mod.rs` — the **module facade**: `pub mod X;` declares the file as a
  submodule, then `pub use X::{...}` re-exports the public names so callers
  write `types::Frequency` instead of `types::frequency::Frequency`. This
  "flatten the public API" pattern recurs in `lib.rs`.

**Concept check:** by the end of Stage 1 you should be comfortable with: private
fields + validating constructors, `Copy` vs not, `Eq`/`Ord` vs
`PartialEq`/`PartialOrd`, enum discriminants, `&'static str`/`&'static [T]`, and
serde derives.

---

## Stage 2 — Pure algorithms

Now small, self-contained logic with no I/O. Great for studying Rust without
distraction.

### 5. `domain/src/welford.rs`

Welford's online mean/variance algorithm. 132 lines, heavily tested.

- A struct holding running state (`count`, `mean`, `m2`), mutated through
  `&mut self` methods. This is the imperative core of Rust — no functional
  gymnastics needed.
- `sample_std_dev(&self) -> Option<f64>` returns `None` when there are fewer than
  2 samples. **Idiom:** encode "no meaningful answer yet" in the *type*
  (`Option`) rather than returning a sentinel like `0.0` or `-1`. The doc comment
  on `mean()` even warns that `0.0` is ambiguous and tells callers to check
  `count()` — a nice example of an honest API.
- `debug_assert!(value.is_finite(), ...)` in `update()` — checked in debug
  builds, compiled out in release. Use for invariants that *should* never fire
  but would be catastrophic (here, a `NaN` poisons the mean forever).
- `impl Default for WelfordAccumulator { fn default() -> Self { Self::new() } }`
  — **Easy to miss:** `Default` is a separate trait from having a `new()`. You
  implement it so the type works with `#[derive(Default)]` on containing structs,
  `T::default()`, etc. Delegating to `new()` is the conventional way.

### 6. `domain/src/strategy.rs` (read top ~120 lines)

The adaptive-difficulty algorithm ("Kazez"). This is where newtypes pay off.

- Free functions `kazez_narrow(p: Cents) -> Cents` / `kazez_widen` — the
  difficulty adjustment. They take and return `Cents`, so you can't accidentally
  pass a frequency or a raw `f64`. Domain types make the signatures
  self-documenting.
- `pub const KAZEZ_NARROW_FACTOR: f64 = 0.05;` etc. — magic numbers are named
  constants with doc comments linking to "Blueprint §6.3." Note how the code
  cross-references a spec.
- `TrainingSettings` with a hand-written `impl Default` choosing real musical
  defaults (note range 36–84, A440). Compare to deriving `Default` — here the
  defaults are *meaningful*, so they're written explicitly.
- `next_pitch_discrimination_trial(...)` — a pure function taking `&profile`,
  `&settings`, an `Option<&last_trial>`, and producing the next trial. **No
  mutation of inputs, no I/O** — given the same inputs it's deterministic except
  for the explicit `rand::rng()`. This testability is the whole point of keeping
  the domain pure.
- **Easy to miss:** the `match last_trial { Some(c) => ..., None => ... }`
  computes a "warm start vs cold start" magnitude. Pattern-matching on `Option`
  to branch on presence/absence is the bread-and-butter of Rust control flow.

### 7. `domain/src/training/pitch_matching.rs`

Read fully (162 lines) — it's the simplest "training discipline" data model.

- Two structs: `PitchMatchingTrial` (the challenge) and
  `CompletedPitchMatchingTrial` (challenge + the user's result + timestamp).
  Splitting "in-progress" from "completed" into distinct types is a
  **type-state**-flavored design: you can't read a `user_cent_error` off a trial
  that isn't finished, because that field only exists on the completed type.
- Lots of boilerplate getters returning `Copy` values or `&str`. Note
  `timestamp(&self) -> &str` returns a borrow of the internal `String` — no
  clone. Returning `&str` instead of `String` is the idiomatic "lend, don't
  give" choice.
- This is a recurring shape. The other disciplines
  (`pitch_discrimination.rs`, `rhythm_offset_detection.rs`,
  `continuous_rhythm_matching.rs`) are larger variations on it — skim them later
  to see how each discipline models its trial/result.

---

## Stage 3 — The ports (the architectural seam)

### 8. `domain/src/ports.rs`

**This is the most important architectural file in the repo. Read all 255
lines** (the bottom half is tests/mocks you can skim).

- A *port* is a trait the domain defines but does not implement — it describes a
  capability the outside world must provide. `ProfileUpdating`,
  `TrainingRecordPersisting`, `ProgressTimelineUpdating`, `Resettable`,
  `UserSettings`, `TrainingDataStore`, `NotePlayer`.
- **Read the doc comments — they explain design decisions explicitly:**
  - `TrainingRecordPersisting::save_record` returns `()` *not* `Result`,
    because the real (IndexedDB) implementation is async and can't report errors
    synchronously. Errors surface later via UI signals. This is a real-world
    compromise the comment is honest about.
  - `TrainingDataStore` is a synchronous trait that the production adapter
    *doesn't actually implement* (IndexedDB is async); it's kept as "the
    canonical domain contract" for future test adapters. Reading this teaches
    you that traits document intent, not just dispatch.
- `NotePlayer` has an **associated type**: `type Handle: PlaybackHandle;`. Each
  implementor picks its own handle type. This is more static (and zero-cost) than
  returning `Box<dyn PlaybackHandle>` — the compiler monomorphizes it. Contrast
  with the sessions in Stage 4, which *do* use `Box<dyn>` for ports. Understanding
  **when to use an associated type vs a trait object** is a genuine Rust
  skill-up; this file shows both side by side.
- The `#[cfg(test)] mod tests` at the bottom defines `MockPlayer`/`MockHandle`.
  This is how you test trait-based code without the real browser: implement the
  port with a stub. Note `#[cfg(test)]` means the whole module compiles only
  during `cargo test`.

**Easy to miss:** `trait NotePlayer` methods take `&self`, not `&mut self`, yet
`PlaybackHandle::stop` takes `&mut self`. The player is shared/immutable; the
*handle* it hands back is the mutable, owned thing. That split is intentional.

---

## Stage 4 — State machines (where the domain comes alive)

Each "session" is a pure state machine driving one training discipline. They're
the biggest domain files. **Read `pitch_matching_session.rs` top-to-~line 130
carefully; skim the other three.**

### 9. `domain/src/session/pitch_matching_session.rs`

- `enum PitchMatchingSessionState { Idle, PlayingReference, AwaitingSliderTouch,
  PlayingTunable, ShowingFeedback }` — an explicit finite state machine as an
  enum. The whole session advances by transitioning between these. This is the
  idiomatic Rust way to model a process with distinct phases; the compiler can
  even check you handled every state in a `match`.
- The struct holds its ports as **trait objects**:
  ```rust
  profile_port: Box<dyn ProfileUpdating>,
  record_port: Box<dyn TrainingRecordPersisting>,
  timeline_port: Box<dyn ProgressTimelineUpdating>,
  resettables: Vec<Box<dyn Resettable>>,
  ```
  `Box<dyn Trait>` is a heap-allocated, dynamically-dispatched implementation.
  The domain doesn't know or care that the real ones live in the web crate. This
  is dependency injection, Rust-style. **Easy to miss:** `dyn` = runtime
  dispatch via a vtable; the `Box` is needed because trait objects are
  unsized (`?Sized`) and must live behind a pointer.
- `profile: Rc<RefCell<PerceptualProfile>>` — shared mutable state. `Rc` =
  single-threaded reference counting (multiple owners); `RefCell` = interior
  mutability with *runtime*-checked borrows. You'll see this combo constantly.
  **Why?** The profile is referenced by several components at once and mutated;
  in single-threaded WASM, `Rc<RefCell<T>>` is the standard tool. The price:
  borrow-rule violations become *runtime panics* (`already borrowed`) instead of
  compile errors. (Memory note: `MEMORY.md` records real bugs from this — worth
  reading.)
- Note the comment block separating "session-level state (snapshot from settings
  at start)" from "current challenge state." The session **snapshots** settings
  when it starts, so mid-session settings changes don't corrupt a run. A nice
  design decision to notice.
- Getters like `state()`, `last_completed() -> Option<&...>` expose *observable*
  state for the UI to render, without letting the UI mutate internals.

### 10. Skim the other sessions

`pitch_discrimination_session.rs` (1181 lines),
`rhythm_offset_detection_session.rs` (944),
`continuous_rhythm_matching_session.rs` (819). Same architecture, more elaborate
state machines. Look for: how each `enum ...State` differs, and how each session
calls its ports at trial completion. Don't read every line — pattern-match
against #9.

### 11. `domain/src/profile.rs`, `progress_timeline.rs`, `records.rs`,
`training_discipline.rs`, `training_discipline_statistics.rs`,
`statistics_key.rs`, `spectrogram.rs`, `tuning.rs`, `trend.rs`

These are the domain's data/aggregation layer. Read with these questions:

- `profile.rs` — `PerceptualProfile` accumulates `MetricPoint`s keyed by
  `StatisticsKey`. See how `WelfordAccumulator` from Stage 2 gets used for real.
- `records.rs` — the persisted record types and their `*_STORE` string
  constants (IndexedDB object-store names). These are the serde types that hit
  storage and CSV.
- `statistics_key.rs` — how a (discipline, interval, ...) tuple becomes a map
  key. Watch for `Hash`/`Eq` deriving paying off here.
- `tuning.rs` — `TuningSystem` enum (equal temperament vs just intonation) and
  the frequency math.
- `progress_timeline.rs` — time-bucketing of metrics; note
  `parse_iso8601_to_epoch` (pure string→timestamp parsing, no `chrono`/`Date`
  dependency in the domain — the browser's clock stays in the web layer).

### 12. The domain's integration tests: `domain/tests/`

`profile_hydration.rs`, `strategy_convergence.rs`, `tuning_accuracy.rs`. Files in
`tests/` (not `src/`) are **integration tests**: each is compiled as a separate
crate that can only touch the *public* API of `domain`. Contrast with the
`#[cfg(test)] mod tests` blocks inside `src/` files, which are **unit tests** with
access to private internals. Reading these shows you the domain from a
consumer's perspective — and `strategy_convergence.rs` is a great way to
understand the adaptive algorithm's intended behavior.

---

## Stage 5 — Crossing into the browser: the web crate

Now the impure half. The mental model: **adapters implement the domain's ports
using browser APIs; components render state with Leptos; the bridge wires them
together.**

### 13. `web/src/main.rs`

23 lines. The WASM entry point.

- `console_error_panic_hook::set_once()` — routes Rust panics to the browser
  console (otherwise you get an opaque `unreachable` trap). Essential for
  debugging WASM.
- `cfg!(debug_assertions)` chooses log level at compile time.
- `mount_to_body(app::App)` — hands control to Leptos. `App` is a function used
  as a value here — that's the `#[component]` macro at work (next file).

### 14. `web/src/app.rs` (read the first ~160 lines closely)

The application shell. Dense, but it's where the Leptos mental model clicks.

- `#[component] fn App() -> impl IntoView` — Leptos components are *functions*.
  The macro lets you use them as `<App/>` and wires up reactivity. `impl
  IntoView` is an **opaque return type**: "I return *some* type that can be
  rendered, you don't need to know which."
- **Reactive signals:** `RwSignal::new(false)` creates a reactive cell. Reading
  it inside a view subscribes; `.set(...)` notifies subscribers and re-renders.
  This is the core of Leptos.
- **`provide_context` / `use_context` are type-keyed.** You store one value
  *per type* and look it up by type. Read the comment block around
  `IsProfileLoaded`, `WorkletConnecting`, `AudioNeedsGesture`:
  ```rust
  // Newtype wrappers for RwSignal<bool> contexts — Leptos uses types for
  // context lookup, so multiple RwSignal<bool> values would shadow each other.
  ```
  **This is the single most important Rust-in-Leptos gotcha here.** Two
  `RwSignal<bool>` contexts collide; the fix is to wrap each in a distinct
  newtype. (This exact bug is in `MEMORY.md`.) Notice how the newtype pattern
  from Stage 1 solves an architectural problem, not just a validation one.
- `SendWrapper::new(Rc::new(RefCell::new(...)))` — read the comment:
  ```rust
  // SendWrapper is required because Leptos 0.8 provide_context requires
  // Send + Sync, but Rc<RefCell<T>> doesn't ... safe because WASM is
  // single-threaded.
  ```
  `Send`/`Sync` are the thread-safety marker traits. `Rc`/`RefCell` are *not*
  thread-safe and don't implement them. `SendWrapper` *asserts* "trust me, this
  never crosses threads" — sound here only because WASM is single-threaded. This
  is a real escape hatch you should understand: it would be unsound in a
  multithreaded program.
- `RwSignal::new_local(...)` vs `RwSignal::new(...)` — `new_local` is for values
  that aren't `Send` (like `Rc<IndexedDbStore>`); `new` requires `Send`. The
  `None::<Rc<IndexedDbStore>>` turbofish tells the compiler the `Option`'s type.
- `base_path()` — note the immediately-invoked closure `(|| { ... })()` using the
  `?` operator to short-circuit a chain of `Option`-returning DOM calls, then
  `match` to a default. `Cow<'static, str>` ("clone on write") lets the function
  return either a borrowed `""` or an owned `String` without always allocating.
  **Easy to miss:** `?` inside that closure returns from the *closure*, not from
  `base_path` — that's why the closure exists, to scope the `?`.
- Read on past line 160 to see the `<Router>`/`<Routes>`/`<Route>` macro markup
  and how each discipline view is mounted. The `view! { ... }` macro is
  HTML-like but compiles to Rust.

### 15. `web/src/bridge.rs`

The wiring layer — **the concrete other half of `domain/src/ports.rs`.** Read it
right after `app.rs` while ports are fresh.

- `ProfilePort`, `RecordPort`, `TimelinePort` are structs that `impl` the domain
  port traits (`ProfileUpdating`, etc.). This is the moment the abstract trait
  meets a real implementation. Each wraps an `Rc<RefCell<...>>` of domain state
  and/or Leptos signals.
- `RecordPort::save_record` shows the async reality the port comment warned
  about: it `spawn_local`s a future, and on error `.set()`s an error signal for
  the UI — it can't return a `Result`. `spawn_local` runs a `Future` on the
  browser's microtask queue (WASM's single-threaded form of "go do this later").
- `get_untracked()` — reads a signal *without* subscribing the current reactive
  scope. Used in non-reactive (imperative) contexts like this port, where you
  just want the current value and don't want to trigger re-renders. **Easy to
  miss:** `.get()` vs `.get_untracked()` is a frequent source of subtle Leptos
  bugs; the distinction is "do I want to react to future changes?"

### 16. `web/src/adapters/` — one at a time

Each adapter bridges one browser capability. Read in roughly this order:

- `mod.rs`, `default_settings.rs`, `audio_latency.rs` — small, easy starters.
- `localstorage_settings.rs` — implements the `UserSettings` port against
  `localStorage`. A clean example of a port adapter.
- `indexeddb_store.rs` — async IndexedDB persistence. Note it provides `async`
  methods directly rather than implementing the synchronous `TrainingDataStore`
  trait (exactly as the port comment predicted). Watch the `web_sys`/
  `wasm_bindgen_futures` interop and `JsValue` error handling.
- `audio_context.rs`, `audio_oscillator.rs`, `note_player.rs`,
  `sound_preview.rs` — the Web Audio implementations of `NotePlayer`/
  `PlaybackHandle`. Here the associated-type port from Stage 3 gets its concrete
  `Handle`.
- `audio_soundfont.rs` — loads the SoundFont and talks to the AudioWorklet (the
  JS↔WASM bridge to `synth-worklet`).
- `rhythm_scheduler.rs`, `midi_input.rs` — timing and Web MIDI.
- `csv_export_import.rs` (1387 lines, the largest file) — read **last** and
  only if interested. It's the iOS-compatible CSV format. Good study for
  careful parsing, error handling, and `Interval::from_csv_code` round-tripping,
  but it's grind, not elegance.

**Recurring web-interop idioms to watch for across these files:**

- `web_sys::window()?.document()?...` — the `web_sys` crate exposes browser APIs;
  most calls return `Option`/`Result` because any DOM lookup can fail.
- `wasm_bindgen::JsCast` and `.dyn_into::<T>()` — downcasting a generic `JsValue`
  to a specific browser type.
- `JsValue` as the universal "any JS value" type, and the friction of converting
  to/from Rust types.
- `spawn_local` everywhere async is needed.

### 17. `web/src/components/` — Leptos views

The UI. Start small, end large.

- `mod.rs`, `nav_bar.rs`, `audio_gate_overlay.rs`, `profile_view.rs`,
  `info_view.rs` — small components. Learn the `view!{}` macro, `move_tr!`
  (i18n), event handlers, and `class:`/`prop:` bindings on a gentle slope.
- `pitch_slider.rs`, `progress_card.rs`, `progress_sparkline.rs`,
  `start_page.rs`, `training_stats.rs`, `help_content.rs` — mid-size; reactive
  rendering of domain state, `Memo`s, derived signals.
- `progress_chart.rs`, `rhythm_spectrogram_chart.rs` — SVG charting in Rust.
- The four discipline views — `pitch_matching_view.rs` (965),
  `pitch_discrimination_view.rs` (927), `continuous_rhythm_matching_view.rs`
  (878), `rhythm_offset_detection_view.rs` (853), and `settings_view.rs`
  (1265) — the big ones. Each **drives the matching domain session**: it owns the
  async training loop, calls into the session state machine, plays audio via the
  adapters, and renders the current state. Read `pitch_matching_view.rs`
  alongside `session/pitch_matching_session.rs` — domain state machine on one
  screen, its UI driver on the other.

**Critical gotcha documented in `MEMORY.md` — watch for it here:** these views
`spawn_local` long-running training loops that touch signals. If a task accesses
a signal *after the user navigates away* (and the owning component is disposed),
you get a "disposed signal" panic. The fixes used in this codebase:
`spawn_local_scoped_with_cancellation` + `TimeoutFuture` (not bare
`spawn_local`/`Timeout::...forget()`), and guarding signal access with a
`terminated.get()` check. When you read the loop code, find these guards and
understand *why* every `.set()`/`.get_untracked()` is defensive.

---

## Stage 6 — The FFI module (advanced, optional but rewarding)

### 18. `synth-worklet/src/lib.rs`

134 lines of `unsafe` Rust at the C-ABI boundary. Read it last; it's the most
"un-Rust-looking" code in the repo, which is exactly why it's instructive.

- `#[unsafe(no_mangle)] pub extern "C" fn ...` — `no_mangle` keeps the symbol
  name intact so JS can find it; `extern "C"` uses the C calling convention.
  (The `unsafe(...)` wrapper on the attribute is the modern Rust 2024 syntax.)
- **Manual memory management across the FFI line:**
  - `alloc(size)` does `Vec::with_capacity(size)`, grabs the pointer, then
    `std::mem::forget(buf)` so Rust *doesn't* free it — ownership is handed to
    JS. Forgetting here is correct, not a leak: JS will call `dealloc` later.
  - `dealloc` reconstructs the `Vec` with `Vec::from_raw_parts` and drops it.
  - `synth_new` returns `Box::into_raw(Box::new(synth))` — leaks a `Box` to JS
    as a raw `*mut Synth`. Each later call does `synth.as_mut()` to borrow it
    back. This is the canonical "give an owned heap object to a foreign caller as
    an opaque handle" pattern.
- `std::slice::from_raw_parts_mut(left, len)` — turns a raw JS-provided pointer
  + length into a Rust slice so the synth can write audio samples into it.
- The whole file is `#![allow(clippy::missing_safety_doc)]` with a top comment
  explaining the safety contract holds because *only* the trusted JS processor
  ever calls these with valid pointers. **Easy to miss:** `unsafe` doesn't mean
  "unchecked chaos" — it means "the compiler can't verify this; *I* guarantee the
  invariants." The comment is that guarantee, written down. Every `unsafe` block
  in good Rust should be paired with a reason it's sound.

---

---

## Part II — Four cross-cutting concepts

These don't live in one file; they're woven through everything. If you're a
seasoned developer new to Rust, this is the part that turns "I can read it" into
"I understand why it's shaped this way." Each section is grounded in real code so
you can flip to it.

### A. Borrow checking — and how this codebase escapes it

**The rule, in one sentence:** every value has exactly one owner, and at any
moment you may have *either* one mutable reference (`&mut T`) *or* any number of
shared references (`&T`), never both. The compiler proves this at compile time;
violations don't compile. There is no GC — when the owner goes out of scope, the
value is dropped.

For tree-shaped, single-owner data this is invisible and free. But a UI is
*graph-shaped*: the profile is read by three components and mutated by the
training loop, all "at once." The borrow checker forbids that directly. So this
codebase reaches for the standard single-threaded escape hatch — you'll see it on
nearly every line of the web crate:

```rust
profile: Rc<RefCell<PerceptualProfile>>
```

- `Rc<T>` — **multiple owners.** A reference-counted pointer; `Rc::clone` bumps a
  counter (cheap, *not* a deep copy), and the value drops when the last `Rc`
  does. (`Rc` is single-threaded; its thread-safe cousin is `Arc`. This app is
  single-threaded WASM, so `Rc` throughout.)
- `RefCell<T>` — **interior mutability.** It moves the borrow check from compile
  time to *runtime*. `.borrow()` hands out a shared guard, `.borrow_mut()` an
  exclusive one. Break the rule — e.g. call `.borrow_mut()` while a `.borrow()`
  guard is still alive — and you get a **runtime panic** (`already borrowed`),
  not a compile error. You've traded a guarantee for flexibility.

**The single most important discipline this buys you: keep borrows short, and
never hold one across an `.await`.** Look at the training loop in
`pitch_discrimination_view.rs:571`:

```rust
let data = match session.borrow().current_playback_data() {
    Some(data) => data,
    None => break,
};
```

`current_playback_data()` returns a `Copy` struct, so the `session.borrow()`
guard is dropped at the end of that statement — *before* the next
`TimeoutFuture::new(...).await`. If the code instead held the borrow across the
await, then any event handler that fired during the await and called
`session.borrow_mut()` would panic. The whole loop is written to grab a borrow,
extract what it needs, and release — over and over. **When you read this file,
notice that every `.borrow()`/`.borrow_mut()` is a one-liner.** That's not style;
it's survival.

Two more borrow-driven idioms you'll see constantly and might misread:

- **The `let cancelled = Rc::clone(&cancelled);` ritual before every closure**
  (`pitch_discrimination_view.rs:215-216, 491-494`). A `move` closure *takes
  ownership* of what it captures. Since several closures (button handler,
  keyboard handler, the loop) all need the same flag, each gets its own cloned
  `Rc` handle first. The shadowing `let` is idiomatic: clone, then move the clone
  in. Without `move`, the closure would *borrow* the local — but the closure
  outlives the function (it's stored / spawned), so borrowing won't compile. This
  is the borrow checker forcing the ownership question to the surface.
- **`*note_player.borrow_mut() = create_note_player(...)`**
  (`pitch_discrimination_view.rs:541`). The `*` writes *through* the mutable
  guard to replace the contained value. Reassigning the interior of a `RefCell`,
  not the `RefCell` itself.

> Mental model for a JS/Java dev: `Rc<RefCell<T>>` is "a `T` on the heap that
> several things share and any of them can mutate" — i.e. an ordinary object
> reference in your old language. The difference is Rust makes the sharing and
> mutability *explicit in the type*, and charges you a runtime panic (not silent
> corruption) when concurrent access overlaps.

### B. Lifetimes — why you'll barely see them here, and what that teaches

A lifetime is the compiler's name for "how long this reference stays valid." Its
job is to forbid dangling references (returning a pointer to a freed local) at
compile time. Coming from C++ this is the famous scary feature — so the most
useful thing to notice is: **this entire codebase has exactly one explicit
lifetime annotation** (`fn base_path() -> Cow<'static, str>` in `app.rs:22`).
Everything else relies on *elision* — the compiler infers the obvious cases.

What's actually going on under the hood, with examples here:

- **Elided borrows in getters.** `timestamp(&self) -> &str`
  (`training/pitch_matching.rs:86`) has a hidden lifetime: the returned `&str`
  borrows from `&self`, so the compiler enforces that you can't keep the `&str`
  after the trial is dropped. You never write the lifetime; the "one input
  reference → output borrows from it" rule is automatic. Same with
  `last_completed(&self) -> Option<&CompletedPitchMatchingTrial>`
  (`pitch_matching_session.rs:124`) — lending an internal value without giving up
  ownership.
- **`'static` means "lives for the whole program."** Two flavors appear:
  - `&'static str` / `&'static [Interval]` in `interval.rs` — data baked into the
    binary (string and array literals). It's valid forever, so it needs no
    owner and is freely copyable. That's why `short_label()` can hand out
    `&'static str` with zero allocation.
  - **`'static` as a bound on owned data**, which is the version that matters for
    async (next section). A `String` you own satisfies `'static` because it
    borrows from nothing. This is the subtle bit newcomers trip on: `'static`
    does *not* mean "a global that lives forever" — it means "contains no
    borrowed references that could dangle." An owned `Rc<RefCell<Session>>` is
    `'static`; a `&Session` borrowed from a local is not.
- **`Cow<'static, str>`** (`app.rs:22`) — "clone on write": the value is *either*
  a borrowed `&'static str` (the `""` default) *or* an owned `String` (the parsed
  base path), unified under one type so the function avoids allocating in the
  common case. The `'static` says the borrowed variant is a program-lifetime
  literal.

**The payoff insight:** Rust's lifetime *machinery* is everywhere, but its
*syntax* is rare because the design here leans on owned values (`Rc`, `String`,
`Copy` newtypes) rather than borrowed ones held across time. That's a deliberate
trade — owning is sometimes a clone you didn't strictly need, in exchange for
never fighting the borrow checker about how long a reference lives. It's also
*forced* by async, which is why the two topics connect.

### C. Async handling — cooperative, single-threaded, hand-driven

Three facts reframe all the async code here:

1. **The domain crate has no async at all.** It's pure and synchronous by
   design. All `async` lives in `web/`. (Recall `ports.rs` even bent its API —
   `save_record` returns `()` — *because* the domain can't await.)
2. **There is no thread pool. WASM in the browser is single-threaded.** "Async"
   means *cooperative multitasking* on the browser's microtask queue: a task runs
   until it hits `.await`, yields control, and is resumed later. Nothing runs in
   parallel. That's why you'll see **zero** `Mutex`/`Arc`/channels — the
   concurrency primitives a multithreaded Rust program needs are simply absent.
   `Rc`, `Cell`, and `RefCell` suffice because there's only ever one thread.
3. **A Rust `Future` is inert** until something polls it. The "something" here is
   `spawn_local`.

The vocabulary, all visible in `pitch_discrimination_view.rs`:

- **`spawn_local(async move { ... })`** — hand a future to the browser executor,
  fire-and-forget. The future must be `'static` (it outlives the current call
  stack), which is *exactly* why everything it touches is captured by `move` and
  owned via `Rc::clone` — see how Sections A and B converge here. You literally
  cannot `spawn_local` a future that borrows a local, and the compiler's reason is
  the lifetime.
- **`JsFuture::from(promise).await`** (`app.rs:373`, `indexeddb_store.rs:263`) —
  the bridge from a JS `Promise` to a Rust `Future`. This is how you `await`
  browser APIs (fetch, IndexedDB, MIDI access).
- **`TimeoutFuture::new(ms).await`** — an async sleep. The loop's heartbeat.

**The centerpiece: the training loop is a hand-written async state machine**
(`pitch_discrimination_view.rs:553-690+`). Read it as the canonical example.
There's an outer `'session: loop` and inner `'training: loop` (Rust supports
**labeled loops**, so `break 'training` escapes the right one). The structure is:

```text
loop {
    play a note (imperative, via the adapter)
    while elapsed < duration {
        if cancelled.get() { break 'training }   // ← cooperative cancel
        TimeoutFuture::new(POLL_INTERVAL_MS).await; // ← yield 50ms
        elapsed += POLL_INTERVAL_MS;
    }
    advance the domain state machine: session.borrow_mut().on_..._finished();
    sync();   // push new state into signals so the UI re-renders
}
```

The **cancellation pattern is the thing to absorb**: you cannot forcibly kill a
spawned future from outside. So a shared `Rc<Cell<bool>>` flag (`cancelled`,
`terminated` at `:205-207`) is *polled at every `.await` point*. An event handler
or `on_cleanup` (`:461`) sets the flag; the loop notices at its next poll and
breaks. `Cell<bool>` (not `RefCell`) because a `bool` is `Copy` — `.get()`/`.set()`
need no borrow guard at all, so it's the lightest possible shared flag.

This dovetails with a real bug class recorded in `MEMORY.md`. Two ways to spawn:

- **`spawn_local`** — truly detached; keeps running after the user navigates away
  and the component is disposed. If such a task then `.set()`s a signal whose
  owner is gone → "disposed signal" panic. The manual `cancelled`/`terminated`
  flags exist to tame these.
- **`spawn_local_scoped_with_cancellation`** (`:107, 117`) — Leptos ties the
  future to the current reactive owner and **auto-cancels it on disposal.** Used
  for the short-lived "auto-dismiss this error in 5s" tasks, where wiring up a
  manual flag would be overkill. Notice the codebase picks the right tool per
  case: scoped for fire-and-forget timers, manual flags for the long-lived loop
  that also needs to *pause* (help modal) versus *exit*.

**Cardinal rule, restated because it's where async + borrowing collide:** never
hold a `RefCell` borrow across `.await`. Between the await and the resume, other
tasks/handlers run; if one re-borrows, you panic. Every borrow in the loop is
taken and dropped *between* awaits, never spanning one.

### D. How Leptos works — fine-grained reactivity, not a virtual DOM

If your mental model is React, **unlearn one thing first: a Leptos component
function runs exactly once.** `PitchDiscriminationView()` executes a single time
to *set up* signals, closures, and the view; it never re-runs. There is no VDOM
and no diffing. Instead, individual **signals** are wired directly to the
specific DOM nodes that read them, and only those nodes update when a signal
changes. (This is the SolidJS model.) Once that clicks, the rest follows.

The pieces, all in `pitch_discrimination_view.rs`:

- **`RwSignal<T>`** — a reactive cell. `.get()` reads *and subscribes the current
  reactive context*; `.set()` writes and notifies subscribers. `.get_untracked()`
  reads *without* subscribing (use it in imperative code — the training loop — so
  you don't accidentally create dependencies). Getting `.get()` vs
  `.get_untracked()` wrong is the most common Leptos bug.
- **`move ||` closures inside `view! { ... }`** are the reactive bindings. When
  you write `disabled=move || !buttons_enabled.get()` (`:858`) or
  `{move || sr_announcement.get()}` (`:847`), Leptos runs that closure once,
  records which signals it read, and re-runs *just that closure* (updating just
  that attribute/text node) whenever those signals change. The closure is the
  unit of reactivity. **This is why the component body doesn't re-run** — the
  reactivity is in these tiny closures, not the function.
- **`Effect::new(move || { ... })`** (`:105, 115`) — runs a *side effect* when its
  signal dependencies change (here: "when `storage_error` becomes `Some`, spawn a
  task to clear it in 5s"). Effects are for synchronizing with the non-reactive
  world; they're the reactive system's output edge.
- **`Signal::derive(move || ...)`** (`:718`) and `Memo` — computed signals. A
  derived signal recomputes on read; a `Memo` caches and only re-fires
  subscribers when its *output* actually changes. Use them for values composed
  from other signals.
- **`use_context` / `provide_context`** — dependency injection, **keyed by
  type** (covered in `app.rs`). Every signal this component needs (the profile,
  the db store, the worklet bridge) is pulled from context at the top
  (`:44-63`). Recall the newtype-wrapping trick (`WorkletConnecting(...)`,
  `:60`) that stops two same-typed contexts from colliding.
- **`on_cleanup(move || { ... })`** (`:461`) — the teardown hook, run when the
  component's reactive owner is disposed (user navigates away). Here it sets
  `terminated`/`cancelled`, stops the session, and kills audio. **This is the
  manual mirror of `spawn_local_scoped_with_cancellation`** — because the main
  loop is a detached `spawn_local`, the component must explicitly tell it to stop
  on cleanup. Reading `on_cleanup` and the loop's flag-polling together shows the
  full lifecycle.

**The bridge between the two worlds — read this last, it ties the app together.**
A real-time audio training loop is fundamentally imperative (play, wait, advance,
repeat); it does not fit the declarative reactive model. So the design keeps them
separate and connects them with one function: **`sync_signals`** (`:188-202`),
a closure that copies the *current* state out of the pure domain `Session` into a
handful of `RwSignal`s. The flow is:

```text
training loop (imperative)         reactive UI (declarative)
  session.borrow_mut().advance()  ─┐
  sync();  ───────────────────────┼─►  show_feedback.set(...), buttons_enabled.set(...), ...
                                   │        │
                                   │        ▼
                                   └──►  move||closures in view! re-run → exact DOM nodes update
```

The domain state machine is the source of truth; `sync()` is the one-way valve
that publishes it into the reactive layer after every transition; the `move ||`
bindings turn signal changes into precise DOM updates. Understanding this single
loop — domain mutation → `sync()` → signals → fine-grained DOM update — is
understanding how the whole app is wired.

---

## Suggested reading order at a glance

1. `Cargo.toml` (root) — workspace & build profile
2. `domain/src/error.rs`
3. `domain/src/types/frequency.rs` ← the newtype template
4. `domain/src/types/midi.rs`
5. `domain/src/types/interval.rs` (top half) + skim other `types/*`
6. `domain/src/welford.rs`
7. `domain/src/strategy.rs` (top half)
8. `domain/src/training/pitch_matching.rs`
9. `domain/src/ports.rs` ← architectural seam
10. `domain/src/session/pitch_matching_session.rs` (top) + skim siblings
11. `domain/src/profile.rs` + the aggregation files
12. `domain/tests/*` (integration tests)
13. `web/src/main.rs`
14. `web/src/app.rs` (top ~160 lines) ← Leptos mental model
15. `web/src/bridge.rs` ← ports made concrete
16. `web/src/adapters/*` (small → large; csv last)
17. `web/src/components/*` (small → discipline views)
18. `synth-worklet/src/lib.rs` ← FFI / unsafe

## A running checklist of Rust concepts, by where they first appear

- Newtypes, private fields, validating constructors — `frequency.rs`
- `new` (panic) vs `try_new` (`Result`) — `frequency.rs`
- `Copy` vs not; `Eq`/`Ord` vs `PartialEq`/`PartialOrd` — `frequency.rs` vs `midi.rs`
- Enum discriminants & `as` casts — `interval.rs`
- `&'static str` / `&'static [T]` — `interval.rs`
- `Option` as honest return type; `debug_assert!`; `Default` vs `new` — `welford.rs`
- Pure functions, named constants, spec cross-refs — `strategy.rs`
- Distinct types for in-progress vs completed (type-state flavor) — `pitch_matching.rs`
- Traits as **ports**; associated types vs `Box<dyn Trait>`; `#[cfg(test)]` mocks — `ports.rs`
- Enum state machines; `Rc<RefCell<T>>` shared mutability; trait objects as DI — `pitch_matching_session.rs`
- Integration vs unit tests — `domain/tests/`
- WASM entry, panic hook, `cfg!` — `main.rs`
- `#[component]`, signals, type-keyed context, **newtype-to-avoid-context-shadowing**, `SendWrapper`, `new_local`, `Cow`, IIFE-`?`-closures — `app.rs`
- Implementing ports; `spawn_local`; `get()` vs `get_untracked()` — `bridge.rs`
- `web_sys`/`wasm_bindgen`/`JsValue`/`JsCast`/`dyn_into` — `adapters/*`
- Disposed-signal pitfalls & cancellation — discipline views
- `extern "C"`, `no_mangle`, `Box::into_raw`/`from_raw`, `mem::forget`,
  `from_raw_parts`, `unsafe` contracts — `synth-worklet/src/lib.rs`

The four cross-cutting concepts have their own deep-dive in **Part II** above:

- **Borrow checking** & `Rc<RefCell<T>>` / `Rc<Cell<bool>>`, short-lived borrows,
  `move`-closure capture — Part II.A (clearest in the loop of
  `pitch_discrimination_view.rs`)
- **Lifetimes**, elision, `&'static str`, `'static` as "borrows nothing", `Cow` —
  Part II.B
- **Async**: `spawn_local` (+ `'static`), `JsFuture`/`TimeoutFuture`, the
  hand-written cancellable loop, scoped vs detached spawning — Part II.C
- **Leptos**: run-once components, fine-grained signals vs VDOM, `move ||`
  bindings, `Effect`/`Memo`/`Signal::derive`, `on_cleanup`, and the
  imperative↔reactive `sync()` bridge — Part II.D

## Where the design decisions are written down

Two habits in this codebase reward close reading: (1) doc comments frequently
explain *why*, not just *what* (see `ports.rs` on `()` vs `Result`, `app.rs` on
`SendWrapper`); and (2) `docs/` holds `arc42-architecture.md`,
`project-context.md`, and `pre-existing-findings.md`. When a piece of code
puzzles you, grep the doc comment and check those files before assuming it's
accidental — most of the unusual choices here are deliberate and documented.

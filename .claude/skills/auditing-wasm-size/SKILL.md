---
name: auditing-wasm-size
description: Profiles the release WebAssembly bundle size for this Leptos/Trunk app using twiggy and wasm-opt. Use when investigating WASM binary size, bundle bloat, code-size regressions, slow first loads, or when the user asks why the .wasm is large or how to shrink it.
---

# Auditing WASM Size

Profile and shrink the release `.wasm` bundle. The app already ships size-tuned
defaults (`opt-level = "z"`, LTO, `codegen-units = 1` in the root `Cargo.toml`;
`data-wasm-opt="z"` in `index.html` so Trunk runs `wasm-opt -Oz` on the main
bundle). This skill finds what still dominates the binary and what to do about it.

## Prerequisite

`twiggy` must be installed: `cargo install twiggy`. The script checks and tells
you if it is missing.

## Workflow

Copy this checklist and work through it:

```
WASM size audit:
- [ ] 1. Build + profile (run scripts/wasm_size.sh)
- [ ] 2. Read the size and the twiggy top/monos output
- [ ] 3. Attribute the largest items to crates/features
- [ ] 4. Propose concrete reductions
- [ ] 5. Re-run to confirm the win, report before/after
```

### 1. Build and profile

Run the bundled script from the repo root:

```bash
sh .claude/skills/auditing-wasm-size/scripts/wasm_size.sh
```

It builds `trunk build --release`, prints the app and synth-worklet wasm sizes,
then runs `twiggy top` (largest items by retained size) and `twiggy monos`
(duplicated generic code).

### 2-3. Read and attribute

- **`twiggy top`** — biggest contributors by retained size. Look for whole
  crates or subsystems, not single functions.
- **`twiggy monos`** — the same generic instantiated many times. High monos
  bloat is often fixable by making a generic function delegate to a small
  non-generic inner function.
- Map suspicious entries back to dependencies in `web/Cargo.toml` /
  `domain/Cargo.toml` and their enabled features.

### 4. Propose reductions

Match the fix to the cause — prefer the cheapest that keeps behavior:

- **Unused `web-sys` features** — `web/Cargo.toml` enables a long `web-sys`
  feature list. Drop any not actually used; each pulls in bindings.
- **Monomorphization bloat** — extract a non-generic inner function so the
  generic wrapper stays tiny (the classic `fn f<T>(x: T)` → `fn f_inner(x: &dyn …)`).
- **Heavy dependency** — check whether a lighter crate or a feature-trim helps;
  confirm with `cargo tree -e features`.
- **synth-worklet** — it is built in Trunk's `pre_build` hook *without* wasm-opt.
  If `dist/soundfont/synth_worklet.wasm` is large, an explicit `wasm-opt -Oz`
  step in that hook is the highest-leverage change.

### 5. Confirm

Re-run the script and report the before/after byte sizes. Only claim a win the
numbers support.

## Notes

- This is a judgement task, not a gate — run it when size is in question, not on
  every edit. (Formatting/lint gates live in hooks; see the `leptosfmt` hook and
  CI.)
- No fixed size budget is defined yet. If you want a regression gate, establish a
  baseline byte count first, then a CI check can compare against it.

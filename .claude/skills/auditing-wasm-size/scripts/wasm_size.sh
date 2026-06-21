#!/bin/sh
# Build the release WASM bundle and profile its code size.
# Run from the repo root. Requires: trunk, twiggy (cargo install twiggy).
#
# Trunk applies wasm-opt -Oz to the main bundle automatically
# (data-wasm-opt="z" in index.html), so this profiles the optimized binary.
set -eu

# --- preflight: fail early with an actionable message, don't punt ---
if ! command -v twiggy >/dev/null 2>&1; then
  echo "error: twiggy not found. Install it with:  cargo install twiggy" >&2
  exit 127
fi
if ! command -v trunk >/dev/null 2>&1; then
  echo "error: trunk not found. Install it with:  cargo install trunk" >&2
  exit 127
fi

# --- build ---
echo "==> Building release bundle (trunk build --release)"
trunk build --release >/dev/null

# --- locate the app's wasm bundle (Trunk emits dist/<crate>-<hash>_bg.wasm) ---
WASM=$(ls dist/*_bg.wasm 2>/dev/null | head -n1 || true)
if [ -z "${WASM}" ]; then
  echo "error: no dist/*_bg.wasm found after build" >&2
  exit 1
fi

echo ""
echo "==> Bundle sizes"
echo "  app wasm:       $(du -h "${WASM}" | cut -f1)	(${WASM})"
if [ -f dist/soundfont/synth_worklet.wasm ]; then
  # synth-worklet is built in Trunk's pre_build hook WITHOUT wasm-opt, so it is
  # the main candidate for an explicit `wasm-opt -Oz` pass if its size matters.
  echo "  synth-worklet:  $(du -h dist/soundfont/synth_worklet.wasm | cut -f1)	(dist/soundfont/synth_worklet.wasm)"
fi

echo ""
echo "==> twiggy top (largest 20 items by retained size)"
twiggy top -n 20 "${WASM}"

echo ""
echo "==> twiggy monos (generic monomorphization bloat — duplicated generic code)"
twiggy monos "${WASM}" | head -n 20

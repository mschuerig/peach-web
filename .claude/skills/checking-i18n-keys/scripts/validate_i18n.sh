#!/bin/sh
# Validate Fluent (.ftl) i18n keys for the web crate.
#
# Reliable checks (cause failure, exit 1):
#   1. Locale parity  — every key defined in one locale is defined in all others.
#   2. Missing keys   — every literal tr!("k") / move_tr!("k") key is defined.
#
# Advisory check (never fails):
#   3. Orphans        — defined keys with no literal reference. MANY keys are
#      referenced DYNAMICALLY via i18n.tr(<variable>) (e.g. domain display_name
#      / unit_label, help title/body keys, tempo-range keys) which a static scan
#      cannot see, so this list is advisory and expected to contain false
#      positives. Eyeball it; do not gate on it.
#
# Run from the repo root. Pure text processing — no build required.
set -eu

LOCALES_DIR="web/locales"
SRC_DIR="web/src"
PRIMARY="en"   # reference locale for the missing-key check

tmp=$(mktemp -d "${TMPDIR:-/tmp}/i18n-check.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

# Extract top-level message keys from a .ftl file.
# Anchored at ^[A-Za-z] so indented .attributes and # comments are skipped.
ftl_keys() {
  grep -hE '^[A-Za-z][A-Za-z0-9_-]*[[:space:]]*=' "$1" 2>/dev/null \
    | sed -E 's/[[:space:]]*=.*//' | sort -u
}

# Locales that actually have a main.ftl (the */ glob skips languages.json).
locales=""
for dir in "$LOCALES_DIR"/*/; do
  loc=${dir%/}; loc=${loc##*/}
  if [ -f "$LOCALES_DIR/$loc/main.ftl" ]; then
    locales="$locales $loc"
  fi
done

fail=0
ftl_keys "$LOCALES_DIR/$PRIMARY/main.ftl" > "$tmp/primary.keys"

# === Check 1: locale parity (set equality across all locales) ===
echo "== Check 1: locale parity (reference: $PRIMARY) =="
parity_ok=1
for loc in $locales; do
  [ "$loc" = "$PRIMARY" ] && continue
  ftl_keys "$LOCALES_DIR/$loc/main.ftl" > "$tmp/$loc.keys"
  missing=$(comm -23 "$tmp/primary.keys" "$tmp/$loc.keys")
  extra=$(comm -13 "$tmp/primary.keys" "$tmp/$loc.keys")
  if [ -n "$missing" ]; then
    echo "  ✗ defined in '$PRIMARY' but missing from '$loc':"
    echo "$missing" | sed 's/^/      /'; fail=1; parity_ok=0
  fi
  if [ -n "$extra" ]; then
    echo "  ✗ defined in '$loc' but missing from '$PRIMARY':"
    echo "$extra" | sed 's/^/      /'; fail=1; parity_ok=0
  fi
done
[ "$parity_ok" = 1 ] && echo "  ✓ all locales define the same keys"

# === Check 2: missing keys (literal references not defined in PRIMARY) ===
echo "== Check 2: literal tr!/move_tr! keys are defined =="
grep -rhoE '(move_tr!|tr!)\([[:space:]]*"[A-Za-z0-9_-]+"' "$SRC_DIR" 2>/dev/null \
  | sed -E 's/.*"([A-Za-z0-9_-]+)".*/\1/' | sort -u > "$tmp/used.keys" || true
undefined=$(comm -23 "$tmp/used.keys" "$tmp/primary.keys")
if [ -n "$undefined" ]; then
  echo "  ✗ referenced in code but undefined in '$PRIMARY':"
  echo "$undefined" | sed 's/^/      /'; fail=1
else
  echo "  ✓ every literal key is defined"
fi

# === Check 3 (advisory): orphans — defined but no literal reference ===
echo "== Check 3 (advisory): defined keys with no literal reference =="
orphans=$(comm -23 "$tmp/primary.keys" "$tmp/used.keys")
if [ -n "$orphans" ]; then
  echo "  ⚠ no literal tr!/move_tr! reference (may be referenced dynamically):"
  echo "$orphans" | sed 's/^/      /'
else
  echo "  ✓ none"
fi

echo ""
if [ "$fail" = 0 ]; then
  echo "i18n checks passed."
else
  echo "i18n checks FAILED (see ✗ above)." >&2
fi
exit "$fail"

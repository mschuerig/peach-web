---
name: checking-i18n-keys
description: Checks Fluent (.ftl) i18n key integrity for the web crate — locale parity (en/de define the same keys) and that literal tr!/move_tr! keys exist. Use when adding or changing translations, editing .ftl locale files, or when the user mentions i18n, localization, fluent, missing translations, or translation keys.
---

# Checking i18n Keys

Validate the `leptos-fluent` translation keys in `web/locales/{en,de}/main.ftl`.
Catches the two most common i18n bugs: a key added to one locale but not the
other, and code referencing a key that does not exist.

## Run

From the repo root (pure text processing — no build needed):

```bash
sh .claude/skills/checking-i18n-keys/scripts/validate_i18n.sh
```

Exit code is non-zero only when a **reliable** check fails (1 or 2 below).

## What it checks

1. **Locale parity** *(gating)* — every key defined in `en` is defined in `de`
   and vice versa. This is the highest-value, zero-false-positive check.
2. **Missing keys** *(gating)* — every literal `tr!("k")` / `move_tr!("k")` in
   `web/src` is defined in the reference locale (`en`).
3. **Orphans** *(advisory, never fails)* — defined keys with no *literal*
   reference. See the limitation below.

## Important: dynamic keys defeat orphan detection

Many keys are referenced **dynamically** via `i18n.tr(<variable>)`, where the key
comes from a function or struct field — invisible to a static scan. So the
advisory orphan list is large and mostly *not* real orphans. Known dynamic
families in this codebase:

- `interval-*` — from `interval.display_name()` (`interval_codes.rs`)
- `tempo-range-*` — from `tempo_range_i18n_key(range)` (`rhythm_spectrogram_chart.rs`)
- `help-*-title` / `help-*-body` — from `title_key` / `body_key` (`help_content.rs`)
- `training-discipline-*`, `training-mode-*`, `unit-*` — from domain
  `config().display_name` / `unit_label` (`progress_card.rs`, `profile_view.rs`,
  `progress_sparkline.rs`)
- `spectrogram-level-*`, `direction-*` — built from runtime values

When triaging the advisory list, ignore keys in these families. A key is a true
orphan only if it is in none of them **and** has no literal reference — confirm
by grepping the bare key name across `web/` before deleting anything.

## Fixing failures

- **Parity** — add the missing key to the locale that lacks it (translate it;
  do not just copy the other language's text).
- **Missing key** — either define the key in both `.ftl` files or fix the typo in
  the `tr!` / `move_tr!` call.

## Wiring into CI (optional)

Checks 1 and 2 are deterministic and currently green, so they are safe to gate
on. To enforce, add a step to `.github/workflows/ci.yml` after the format checks:

```yaml
      - name: Check i18n keys
        run: sh .claude/skills/checking-i18n-keys/scripts/validate_i18n.sh
```

(The advisory orphan output is printed but never changes the exit code.)

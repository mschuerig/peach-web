---
title: 'Add deployed app link to README'
type: 'chore'
created: '2026-06-01'
status: 'done'
route: 'one-shot'
---

# Add deployed app link to README

## Intent

**Problem:** The README opens with a description but does not link to the live deployed app, forcing readers to read further (Building section) or browse to GitHub Pages manually to try it.

**Approach:** Insert a `**Try it:** https://mschuerig.github.io/peach-web/` line directly under the top-level heading, above the existing `**Repository:**` and `**Author:**` lines, matching their bold-label-plus-bare-URL style.

## Suggested Review Order

1. [README.md L1-L10](../../README.md#L1-L10) — confirm the new "Try it" line sits above Repository/Author and matches their style; click the link to verify the deployed app loads.

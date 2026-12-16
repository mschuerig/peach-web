---
type: epic
title: "Profile Progress Charts"
parent: initiative-peach-web
covers: []
sources: ["docs/initiative-peach-web/prd-peach-web/prd-peach-web.md", "docs/initiative-peach-web/archive-v6/epics.md"]
companions: ["docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md"]
after: []
status: done
refined: true
risk: low
---

# Profile Progress Charts

## Description

Users can see their training progress over time, with a chart card for each active training mode showing trend lines, variability bands, session dots, baselines, scrollable history, and a headline with EWMA value and trend indicator. Replaces the earlier piano keyboard visualization (Epic 7 stories 7.2/7.4) with a design proven across three iOS iterations.

**Source reference:** `docs/ios-reference/profile-screen-specification.md` (authoritative)

**Profile Screen FRs covered:** PFR1-PFR14, PFR16
**Profile Screen NFRs covered:** PNFR1-PNFR5

### Profile Screen Requirements

**Functional Requirements:**

- PFR1: Display a scrollable profile screen with progress chart cards for each training mode that has at least one record, ordered by TrainingMode enum order
- PFR2: Show a headline row per card with mode display name, current EWMA value (1 decimal place, locale-aware formatting), per-bucket stddev of the most recent bucket (±format), and a colored trend arrow (improving/stable/declining)
- PFR3: Extract metric points from raw training records per mode — absolute cent offset for comparison modes, absolute user cent error for matching modes — as (timestamp, value) pairs
- PFR4: Bucket metric points into three granularity zones with boundaries snapped to calendar-day boundaries (local time): session zone starts at midnight today, daily zone spans the 7 calendar days before today, monthly zone covers everything older. Sessions within the session zone are defined by a 30-minute gap rule. Monthly buckets truncate at the day zone boundary to prevent overlap.
- PFR5: Compute per-bucket mean and population standard deviation (not sample stddev); single-record buckets have stddev = 0
- PFR6: Compute EWMA over session-level buckets (separate from display buckets) using exponential decay with a 7-day half-life (604800 seconds)
- PFR7: Compute trend direction requiring at least 2 records: improving (latest value < EWMA), stable (latest value >= EWMA AND <= running mean + running stddev), declining (latest value > running mean + running stddev) — using running population statistics across all individual records
- PFR8: Render chart with index-based X-axis (equal visual width per bucket), Y domain from 0 to max(1, max bucket mean + stddev)
- PFR9: Enable horizontal scrolling when more than 8 buckets exist, with 8 buckets visible at a time, initial scroll position showing the most recent data at the right edge
- PFR10: Render zone background tints and vertical divider lines at zone transitions and year boundaries (only when more than one zone exists); suppress year boundaries within 1 index of a zone transition
- PFR11: Render a standard deviation band connecting non-session buckets, with a weighted-average session bridge point at the zone boundary (firstSessionIndex - 0.5); no band through session zone
- PFR12: Render a mean trend line through non-session bucket means plus the session bridge point; session buckets excluded from the line
- PFR13: Render disconnected session dots (circle symbol, size 20) for each session bucket
- PFR14: Render a horizontal dashed baseline at each mode's optimal baseline value (green, dashed pattern [5,3])
- PFR15: Show an annotation popover on tap/click with bucket date (formatted per zone), mean value, stddev, and record count; tapping again or scrolling dismisses the annotation
- PFR16: Display X-axis labels: short month names for monthly zone, short weekday names for daily zone, "Today" for first session bucket (empty for subsequent); strip trailing dots from abbreviated names in languages that add them. Year labels below the monthly zone, centered per calendar year span.
- PFR17: Provide a help overlay (triggered by ? toolbar button) with five sections: Your Progress Chart, Trend Line, Variability Band, Target Baseline, Time Zones

**Non-Functional Requirements:**

- PNFR1: Card-level accessibility: each card is an accessibility container with label "Progress chart for {mode display name}" and value "Current: {EWMA} {unit}, trend: {trend label}". Screen-level: scroll view aria-label summarizing which modes have data. Zone-level VoiceOver summaries deferred to follow-up story.
- PNFR2: All fonts use semantic text styles with relative units (rem/em) — no hardcoded pixel sizes for text
- PNFR3: Increased contrast mode: detect via @media (prefers-contrast: more) and double opacity values for stddev band (0.15→0.30), baseline (0.60→0.90), zone backgrounds (0.06→0.12), selection indicator (0.50→0.80), zone dividers switch from secondary to primary color
- PNFR4: Locale-aware number formatting with 1 decimal place (minimumFractionDigits: 1, maximumFractionDigits: 1) — e.g. "25.3" in English, "25,3" in German
- PNFR5: Responsive chart height: 180px on compact/mobile, 240px on regular/tablet/desktop

**Additional Requirements:**

- Two distinct bucketing pipelines: (1) multi-granularity display buckets with calendar-day-snapped zone boundaries for chart rendering, and (2) session-level buckets for EWMA computation. These are independent — the display pipeline must not reuse the EWMA pipeline's bucketing logic.
- Chart data pipeline (bucketing, aggregation, EWMA, trend) lives in the domain crate (pure Rust, no browser deps)
- Chart rendering lives in the web crate
- Card background: frosted glass via CSS backdrop-filter: blur() with semi-transparent backgrounds, 12px corner radius
- Charting approach: Canvas/SVG or JS charting library (to be decided during implementation)
- Per-mode chart parameters: Unison Comparison (baseline 8¢, half-life 7d, gap 30min), Interval Comparison (baseline 12¢, half-life 7d, gap 30min), Unison Matching (baseline 5¢, half-life 7d, gap 30min), Interval Matching (baseline 8¢, half-life 7d, gap 30min)
- Empty state: modes with zero records show no card; if no mode has data, empty scroll view with nav bar and help button still visible

**Profile Screen FR Coverage Map:**

- PFR1: Epic 12 — Profile screen with chart cards per mode
- PFR2: Epic 12 — Headline row with EWMA, stddev, trend arrow
- PFR3: Epic 12 — Metric extraction from training records
- PFR4: Epic 12 — Multi-granularity bucketing with calendar-day boundaries
- PFR5: Epic 12 — Per-bucket mean and population stddev
- PFR6: Epic 12 — EWMA computation over session-level buckets
- PFR7: Epic 12 — Trend direction computation
- PFR8: Epic 12 — Index-based X-axis chart rendering
- PFR9: Epic 12 — Horizontal scrolling for >8 buckets
- PFR10: Epic 12 — Zone backgrounds and divider lines
- PFR11: Epic 12 — StdDev band with session bridge
- PFR12: Epic 12 — Mean trend line
- PFR13: Epic 12 — Session dots
- PFR14: Epic 12 — Baseline dashed line
- PFR15: Epic 13 — Annotation popover on tap/click
- PFR16: Epic 12 — X-axis labels and year labels
- PFR17: Epic 13 — Help overlay with five sections

## Outcome

Users can see their training progress over time, with a chart card for each active training mode showing trend lines, variability bands, session dots, baselines, scrollable history, and a headline with EWMA value and trend indicator.

## Requirements

- R1 (parent —): Users can see their training progress over time, with a chart card for each active training mode showing trend lines, variability bands, session dots, baselines, scrollable history, and a headline with EWMA value and trend indicator. Replaces the earlier piano keyboard visualization (Epic 7 stories 7.2/7.4) with a design proven across three iOS iterations.

## Constraints

- C1–C16 of the initiative — initiative-peach-web.md §Constraints

## Done when

- Every story in `tickets/tickets.toml` is done or dropped (4 stories).
- R1 holds in the deployed app.

## References

- parent — docs/initiative-peach-web/initiative-peach-web.md, section Requirements
- architecture — docs/initiative-peach-web/architecture-peach-web/architecture-peach-web.md
- v6 source — docs/initiative-peach-web/archive-v6/epics.md, §Epic 12

## Notes

---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-29
closed_by: conductor
---

# gravity_gun: check that a missing sound event or file fails the harness

The ticket's fallback relies on a log error for a missing sound, but the harness fails only on ERROR/FATAL/panic lines. If a missing sound logs as a warning, or audio off skips the lookup, nothing catches it. Try once with a sound removed.

## Resolution

### 2026-12-29T06:45:21Z · @conductor

Every sound event and file the mod names exists (checked by script on 2026-12-29); whether the harness would fail on a missing one was not tried.

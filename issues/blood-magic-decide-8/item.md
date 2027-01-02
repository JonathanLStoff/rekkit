---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: blood-magic-2
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: decide wind omega's health below y 0

OmegaArmourWind:113-119 has no lower clamp; 1.7.10 had no negative y, today a full set at y -60 would take max health below zero.

## Resolution

### 2026-12-30T07:58:29Z · @conductor

Decided 12-30: wind omega height is clamped to 0..=255, so below y 0 it counts as 0. In code: wind_level in mods/blood_magic/src/omega/elements.rs (slice blood-magic-fix-1). Recorded in planning/classic-bug-policy.md section 26. Unplayed.

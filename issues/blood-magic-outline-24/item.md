---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic outline: Ice, Earth and Fire body details

There are 14 ice bodies, not 16 (no ToolOffensiveIce or ToolEnvironmentalIce). ProjectileDefaultFire's tile hit tests the struck block for air, so it never places fire. MeleeEnvironmentalFire's cost uses power twice and ignores potency.

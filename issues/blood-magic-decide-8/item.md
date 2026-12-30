---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: decide wind omega's health below y 0

OmegaArmourWind:113-119 has no lower clamp; 1.7.10 had no negative y, today a full set at y -60 would take max health below zero.

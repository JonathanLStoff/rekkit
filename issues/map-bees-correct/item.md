---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# map_bees: correct the Bee effects notes (miasmic exists in NEW as a Potion effect; OLD-only is the 1.4.7 class AlleleEffectMiasmic, separate rule)

planning/mods/forestry.parts/map_bees.md line 35 and line 363 say Miasmic is OLD-only; NEW's AlleleEffect.createAlleles registers effectMiasmic as a Potion effect (poison, 600 ticks, 10%, throttle 100).

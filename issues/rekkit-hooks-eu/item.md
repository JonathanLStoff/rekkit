---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: advanced-machines-3-2
---

# rekkit_hooks::eu_machine::wrench: share IC2's wrench wear

advanced_rustchines' wrench needs pub fn wear(game: &mut Game, id: &str, points: i32) -> bool, today only in mods/inrustrialcraft_2/hooks/src/glue/wrench.rs. For the electric wrench it calls IC2's items::spend(game, points * EU_PER_POINT), else game.damage_held(points); so spend has to move (or go through EU_ITEM) with it. Wanted before advanced-machines-block.

---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates
labels:
- horizon
- step:8
- mod:oxidized_pressure_plates
---

# horizon: four warnings of its own in every run (ambient_entity_effect, wgpu @invariant)

Horizon 241c96ae1f61 (game 26.4.1) logs four warnings of its own in every run, also with no mods (`make horizon-status`), so no mod's harness run can end clean (exit 3):

- `Horizon: ignoring minecraft:ambient_entity_effect: no such vanilla particle in this version`
- `[wgpu_core::validation] Vertex shader with entry point vs_sky / vs_stars / vs_sunrise_depth outputs a @builtin(position) without the @invariant attribute and is used in a pipeline with Equal`

Seen with oxidized_pressure_plates on 2026-12-28: 6343 actions, everything else passed.

---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-colour-fog-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: colour modifiers, sunset, sky, night sky, fog and block descriptor (first)

Write the first contract of each pair: color_modifiers (eight colour symbols at rarity 0.98, per-channel average (previous + own) / 2, no previous colour pushes own, gradient adds the colour at 12000 ticks x factor), color_sunset (appends gradient colours to the sunset gradient with weight 0), color_sky (gradient(t) x clamp(2 cos(2 pi c) + 0.5, 0, 1), white by default), color_sky_night (the complement of that alpha), color_fog (default (0.7529412, 0.8470588, 1.0), gradient at time), block_descriptor_push (push adds 50 to the dangling counter; pick returns the first matching tag, BLOCK matches all, and removes it with minus 50). Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: color_modifiers, color_sunset, color_sky, color_sky_night, color_fog, block_descriptor_push
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract/color_modifiers.json, planning/mods/mystcraft.contract/color_sunset.json, planning/mods/mystcraft.contract/color_sky.json, planning/mods/mystcraft.contract/color_sky_night.json, planning/mods/mystcraft.contract/color_fog.json, planning/mods/mystcraft.contract/block_descriptor_push.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.

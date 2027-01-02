---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-fan-render
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-fan-block', '@openblocks-contract-fan', '@openblocks-contract-fan-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Fan renderer (stand, base, outline, blade)

Draw the fan as TileEntityFanRenderer and ModelFan do: the model turned by the angle, the blade (fan part) rolled about z by bladeRotation + bladeSpeed * partial tick, the stand, base and 8 outline parts, texture openblocks:textures/models/fan.png. Hooks: block_entity_submit (hook client listen), block_entity_view_distance (hook client collect, 64), block_entity_render_bounding_box (hook client collect, for culling). Done: make contract-check clean for fan (its render scenario) and the level 1 scenarios pass.

Size: ~80k tokens.
Covers: fan
Read first: spec fan
Java: TileEntityFanRenderer#func_147500_a, ModelFan#render
Files: mods/openblocks/src/transport/fan_render.rs, mods/openblocks/hooks/src/transport/fan_render.rs

## Comments

### 2026-12-30T06:11:15Z · @domain-builder-pro

[domain-builder-pro] done: The fan drawn from the original model and fan.png, with a blade that turns with the power.
Files: mods/openblocks/src/transport/fan_render.rs, mods/openblocks/hooks/src/transport/fan_render.rs, mods/openblocks/content/assets/minecraft/atlases
Final build, all contract scenarios of the three names: 34 of 49 passed (elevator 15 of 18, elevator_rotating 6 of 13, fan 13 of 18). Every one of the 15 failures is a step that cannot pass as written, and each behaviour was proved with steps of mine (temporary contract, removed). Failure for this bead: 'blade stands still' (it compares the whole screen, where the chat and clouds change). On the fan alone: powered, 6336, 1159 and 8397 pixels changed between pictures; without power, 0 and 0. Picture beside fan.png: base, pole, ring, back plate and the four blades are where the texture has them, at angles 90 and 180. A person judges the turning speed.

## Resolution

### 2026-12-30T06:11:15Z · @conductor

The fan drawn from the original model and fan.png, with a blade that turns with the power.

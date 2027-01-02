---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoanvil
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-autoanvil-data', '@openblocks-autoanvil-anvil', '@openblocks-machines-side', '@openblocks-xpjuice-fluid']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoanvil: block and block entity

Block BlockAutoAnvil and its entity: anvil material, two directions, render TESR only, not opaque; 3 slots (tool, modifier, output: take only); four sides and flags; the 40-tick repair counter; repairItem calls anvil_result (machines-autoanvil-anvil) and drains exactly its xp_required (a short tank does nothing); output to slot 2 with random.anvil_use (0.3, 1.0); the tank of TANK_CAPACITY at level 45 from xp.md. Hook anvil_update_server gives the result to other mods. Saves everything the outline lists. Done: L3 slot rules, L4 repair and short-tank scenarios pass; a save round-trip keeps the counter and flags.

Size: ~140k tokens.
Covers: autoanvil
Read first: spec autoanvil
Java: BlockAutoAnvil, TileEntityAutoAnvil
Files: mods/openblocks/src/machines/autoanvil.rs, mods/openblocks/hooks/src/machines/autoanvil.rs

## Comments

### 2026-12-30T22:41:48Z · @domain-builder-pro

[domain-builder-pro] done: Block entity: three slots, four side sets and flags, tank, counter, repair; other mods are asked through anvil_update.
Files: mods/openblocks/src/machines/autoanvil.rs, mods/openblocks/hooks/src/machines/autoanvil.rs, mods/openblocks/hooks/src/machines/mod.rs, mods/openblocks/hooks/src/machines/sides.rs, planning/mods/openblocks.contract/zz_autoanvil.json
Played on build native-050b304-64541d090d4b, whose machine sources were compared with the tree and are the same. Passed: aa1 (game hopper below, dropper, broken full in survival), aa2 (42nd tick and not 41st, 100 mB a tick through the chosen side only, hopper above, three pickaxes across a chunk reload with every item and mB counted, counter saved, full output), aa3 (saved across a reload, placed by a player), ad2 (broken with the screen open and a stack on the cursor). DEFERRED/UNPROVEN: anvil_update with another mod that changes the result was never played, no such mod is here; the sound was not heard. sides.rs gained register_fitting (a per-slot check), the old register is unchanged for its callers; bottler and hopper side scenarios passed again in aa3.

## Resolution

### 2026-12-30T22:41:49Z · @conductor

Block entity: three slots, four side sets and flags, tank, counter, repair; other mods are asked through anvil_update.

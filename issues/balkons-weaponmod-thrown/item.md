---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-thrown
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity-2', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Thrown spear, javelin and knife

The three kinds on projectile.rs's trait, their renderers and `throw_spear`, `throw_knife` (with the stack), `throw_javelin` (draw, critical) for the items pass. Damage is the stack's attack damage as the item gives it. A spear or knife loaded with no stack is discarded. Done: the scenarios of the three pass once the items throw them.

Size: ~120k tokens.
Covers: spear, javelin, knife
Read first: spec Thrown spear entity, Thrown javelin entity, Thrown knife entity, Entities on Horizon
Java: WM_EntitySpear#onEntityHit, WM_EntityKnife#J_
Files: mods/balkons_weaponmod/hooks/src/entities/thrown.rs

## Comments

### 2026-12-30T04:09:51Z · @hook-engineer

[hook-engineer] done: Thrown spear, javelin and knife: rules on projectile.rs, renderers, one-click throw of the 10 spear and knife items, drawn javelin and dispenser throw. Clippy, check-mods and agent-gate pass; contract-check still 18 (items of other tickets). Never played in the game.
Files: mods/balkons_weaponmod/hooks/src/entities/thrown.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs
thrown.rs: throw_weapon(host, kind, player, hand, stack) for spear and knife, in place of the ticket's throw_spear / throw_knife; throw_javelin(host, player, held, held_ticks); dispense_javelin(host, level, place, facing); register_javelin_item(r). Outside thrown.rs: blast.rs got five setting names (SPEAR, KNIFE, JAVELIN, CAN_THROW_SPEAR, CAN_THROW_KNIFE), cannon.rs take_one became pub. lib.rs, mod.rs and projectile.rs unchanged. register_javelin_item is not called: a part on an item that is not registered makes the game refuse the mod. A summoned spear or knife has no stack and is removed on its first tick (projectile.rs). With throwing off the hook gives the 72000 tick hold and the block pose, not the halved damage. No new engine gap.

## Resolution

### 2026-12-30T04:09:52Z · @conductor

Thrown spear, javelin and knife: rules on projectile.rs, renderers, one-click throw of the 10 spear and knife items, drawn javelin and dispenser throw. Clippy, check-mods and agent-gate pass; contract

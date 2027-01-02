---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:world-entity_item_projectile-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Item projectile: contract (writer B)

Write planning/mods/openblocks.contract_b/entity_item_projectile.json (scenarios only) from the spec and the Java, independently of writer A: every attribute of entity_item_projectile gets a scenario at its level. Include the pickup delay of 20 set at fire, a stack at size 0 removing the entity, and one item after the landing (no duplicate). Done: make contract-check is clean for entity_item_projectile.

Size: ~40k tokens.
Covers: entity_item_projectile
Read first: spec entity_item_projectile
Files: planning/mods/openblocks.contract_b/entity_item_projectile.json

## Comments

### 2026-12-30T01:03:07Z · @test-smith

[test-smith] done: entity_item_projectile contract (writer B) written: 6 scenarios covering registration, cannon fire with pickup delay 20, landing as one item, size-0 removal, merge with an item, gravity and water. check_b clean.
Files: planning/mods/openblocks.contract_b/entity_item_projectile.json
Untested attributes: (1) 'each tick the stack's own onEntityItemUpdate runs first' (L3): needs a stack whose item overrides the hook; none is set up. (2) 'on ground: horizontal x 0.588 x slipperiness x 0.98, vertical x -0.5' (L3): the Java replaces the projectile by an item in the same tick it lands (func_70106_y), and writeToNBT carries no motion, so no step can see the friction or the bounce. (3) 'rendered as an item' (L5): no step checks a drawn item in flight. (4) The lifespan part of the size-0 attribute: the outline says it is not checked here; only the size-0 removal is. (5) The three constructors: only the summon (world, position, stack) is reachable. (6) The fizz sound: a person listens. Harness assumptions to confirm: 'tick freeze' / 'tick unfreeze' commands, expect_value with '+', NBT names Item.Count and Age and PickupDelay (the original's names), and that data modify on Item.Count takes effect on the projectile's stack (the Java reads its data watcher stack). Scenario 1 reads PickupDelay + Age = 20 with the game frozen. Scenario 2 uses area [6, 60]: the cannon's default launch (pitch 45, yaw 0, speed 1.4) lands about 50 blocks south. The water scenario builds a 6x6 pool at dy 0 and summons the projectile at [0,1,0]. Decisions 1 to 18 in groups.md checked: none changes this entity.

### 2026-12-30T01:04:49Z · @test-smith

[test-smith] done: entity_item_projectile contract (writer B) written: 6 scenarios covering registration, cannon fire with pickup delay 20 (delay plus age is 20), landing as one item, size-0 removal, merge with an item, gravity and water. check_b clean.
Files: planning/mods/openblocks.contract_b/entity_item_projectile.json
Untested attributes: (1) 'each tick the stack's own onEntityItemUpdate runs first' (L3): needs a stack whose item overrides the hook; none is set up. (2) 'on ground: horizontal x 0.588 x slipperiness x 0.98, vertical x -0.5' (L3): the Java replaces the projectile by an item in the same tick it lands (func_70106_y), and writeToNBT carries no motion, so no step can see the friction or the bounce. (3) 'rendered as an item' (L5): no step checks a drawn item in flight. (4) The lifespan part of the size-0 attribute: the outline says it is not checked here; only the size-0 removal is tested. (5) The three constructors: only the summon (world, position, stack) is reachable. (6) The fizz sound: a person listens. Harness assumptions to confirm: 'tick freeze' / 'tick unfreeze' commands, expect_value with '+', NBT names Item.Count, Age and PickupDelay (the original's names), and that data modify on Item.Count takes effect on the projectile's stack (the Java reads its data watcher stack). Scenario 1 reads PickupDelay + Age = 20 with the game frozen. Scenario 2 uses area [6, 60]: the cannon's default launch (pitch 45, yaw 0, speed 1.4) lands about 50 blocks south. The water scenario builds a 6x6 pool at dy 0 and summons the projectile at [0,1,0]. Decisions 1 to 18 in groups.md checked: none changes this entity.

### 2026-12-30T01:04:49Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-item-projectile-2: Error: validation: issue openblocks-item-projectile-2 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-30T01:03:08Z · @conductor

entity_item_projectile contract (writer B) written: 6 scenarios covering registration, cannon fire with pickup delay 20, landing as one item, size-0 removal, merge with an item, gravity and water. che

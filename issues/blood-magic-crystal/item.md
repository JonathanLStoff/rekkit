---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-belljar
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-alchemy-3', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Crystal belljar

BlockBelljar -> TEBellJar, which extends TEReagentConduit: 1 tank of 16000, 1 connection. Redstone output is 15 x amount / capacity. Done: L3 scenarios (redstone level by fill, single connection) pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~100k tokens.
Covers: crystal_belljar
Read first: spec Gap fills (spec-writer, alchemy-gaps pass), Reagents (api/alchemy/energy)
Java: TEBellJar, BlockBelljar
Files: mods/blood_magic/src/alchemy/belljar.rs, mods/blood_magic/hooks/src/glue/reagent.rs, mods/blood_magic/content/assets/blood_magic/models/block/crystal_belljar.json

## Comments

### 2026-12-30T03:35:00Z · @domain-builder

[domain-builder] done: Crystal belljar (the ticket is the belljar, not the activation or demon crystal). Compared with the Java: one 16000 tank, 1 link, 20 units a tick shared, not stopped by redstone, comparator 15*amount/capacity floored and survival drop with tanks were already right. Fixed: recipe used planks, the original uses any wooden slab; stack size 64 -> 16. Added: tooltip (- Empty / Current Contents: / - sanctus: 16000/16k AR), 15 full jars in the creative tab after the empty one, a creative player's break drops the jar with its tanks, the item shows its reagent in the reagent's colour, and the jar's model has display transforms (it had none, so its item was drawn flat and full size).
Files: mods/blood_magic/hooks/src/glue/reagent.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/src/alchemy/mod.rs, mods/blood_magic/src/alchemy/belljar.rs (deleted, empty placeholder), mods/blood_magic/content/data/blood_magic/recipe/crystal_belljar.json, mods/blood_magic/content/data/blood_magic/horizon/block/crystal_belljar.json, mods/blood_magic/content/assets/blood_magic/items/crystal_belljar.json, mods/blood_magic/content/assets/blood_magic/models/block/crystal_belljar.json, mods/blood_magic/content/assets/blood_magic/models/item/crystal_belljar_reagent.json, planning/mods/blood_magic.contract/crystal_belljar.json
Checks: domain check/clippy/fmt, hooks check/clippy/fmt, contract-check (0 problems) and check-mods clean. Nothing built natively or played, no cargo test. UNPLAYED: all 8 belljar scenarios (3 new: one link and a refused second; creative break drop; stack of 16) and the reagents colour scenario. The ticket's 'scenarios pass' is therefore not verified. NO SCENARIO: tooltip, creative tab stacks (and whether the Search tab gets them), item look, recipe with slabs. Ticket/contract say 'redstone output': in the Java it is comparator only, as ported. Java bug not kept: a placed stack with NBT but no reagentTanks leaves zero tanks and crashes on the comparator read. No new texture needed (block/reagent.png exists).

## Resolution

### 2026-12-30T03:35:00Z · @conductor

Crystal belljar (the ticket is the belljar, not the activation or demon crystal). Compared with the Java: one 16000 tank, 1 link, 20 units a tick shared, not stopped by redstone, comparator 15*amount/

---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-hole-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Empty space: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for empty_space from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~80k tokens.
Covers: empty_space
Read first: spec Empty Space block entity
Java: TileHole:34-106, ItemPortableHole#createHole, ItemPortableHole#onItemUseFirst, BlockHole:11-68
Files: planning/mods/thaumrust_3.contract/empty_space.json

## Comments

### 2026-12-28T00:28:52Z · @test-smith

[test-smith] done: Contract A for empty_space written: all block fields and 8 scenarios covering all 5 attributes. Not played yet: the block does not exist in the port.
Files: planning/mods/thaumrust_3.contract/empty_space.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 8 scenarios added, none played (no port code yet, so none has been seen to fail or pass). cargo test passes; it does not cover these scenarios.
E2E: dry-run pass (27296 steps). contract-check lists only 'in the contract, not in the port' for empty_space.
UNTESTED: the star field look and the sparkles (client drawing, in the contract's notes only); no item / no pick block (notes only).
CHEST: the outline says 'brings back a chest with its contents'. The Java never replaces a chest: ItemPortableHole#createHole:45 refuses any block with a block entity and :52 passes TileHole a null one. The scenario that covers this attribute checks that the chest and its contents stay in place, and that the tunnel ends there.
CHOICES: shape is 'full' (BlockHole:18, :46, what a click hits), though the original's selection box is empty (#b_:50). faces is tunnel.png, the first layer of TileHoleRenderer; the other 15 layers are particlefield.png.
TO WATCH ON THE FIRST RUN: (1) 'cannot be mined in survival' uses the break step on an unbreakable block; I could not confirm whether that step itself errors when the block does not break. If it does, that is the step and not the port. (2) The timed checks leave 30 to 40 ticks of margin for step overhead. (3) The reload scenario only tells a restarted countdown apart if the reload takes under about 20 ticks. (4) The scenarios open holes with thaumrust_3:portable_hole, so that item must be built with or before this block.
I also checked e2e-gen's one new draft entry (portable_hole on chest and glass) against the Java and removed its draft mark. The contract_b folder was not opened.

## Resolution

### 2026-12-28T00:28:52Z · @conductor

Contract A for empty_space written: all block fields and 8 scenarios covering all 5 attributes. Not played yet: the block does not exist in the port.

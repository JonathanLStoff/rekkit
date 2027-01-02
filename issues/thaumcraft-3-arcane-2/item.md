---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-bore-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane bore and base: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for arcane_bore, arcane_bore_base from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~150k tokens.
Covers: arcane_bore, arcane_bore_base
Read first: spec Arcane Bore block entity, Arcane Bore Base block entity
Java: TileArcaneBore#findNextBlockToDig, TileArcaneBore:193-290, BlockWoodenDevice:47-93, BlockWoodenDevice:153-183, ContainerArcaneBore:9-26
Files: planning/mods/thaumrust_3.contract_b/arcane_bore.json, planning/mods/thaumrust_3.contract_b/arcane_bore_base.json

## Comments

### 2026-12-27T23:33:55Z · @test-smith

[test-smith] done: Contract B for arcane_bore (19 scenarios) and arcane_bore_base (10): every field and all 17 outlined attributes covered at their level. No scenario has run in a game yet, because the blocks do not exist.
Files: planning/mods/thaumrust_3.contract_b/arcane_bore.json, planning/mods/thaumrust_3.contract_b/arcane_bore_base.json
STATUS: done
TESTS: 29 scenarios added, none played live (no port yet), so none has been seen to fail. cargo test passes (1 existing test).
E2E: dry-run pass; e2e-gen added nothing new. The dry run was made before one bore scenario was last changed, and I saw nothing in its output that names contract_b.
CHECK: make contract-check reads only thaumrust_3.contract/, so I ran scripts/contract_check.py on a copy of the outline with only my two files (target/fleet/ccb). For these blocks it lists only 'in the contract, not in the port' (content-author).
INDEPENDENCE: I never opened thaumrust_3.contract/. My brief printed the titles of the other writer's 21 scenarios, some with numbers (21 blocks, at least 80 with Potency III, 10/5/100 ticks). I also ran contract-compare filtered on arcane_bore; it printed nothing.

FROM THE JAVA:
- Hole: a simulation of findNextBlockToDig's spiral reaches 21, 37, 69 and 97 cells for Potency 0-3. The tests ask for 21 and 37 exactly, and 80 to 97 for Potency III.
- No node: decreaseClosestAura(0) is always true, so a fresh bore digs two free blocks before it waits. The spec's 'a node is in range' is looser than that.
- The first cell dug is 2 blocks from the bore, not the one touching it, unless that one is in the way of a target.
- Bedrock does not shield what is behind it.
- With a wand in the slot the bore's box is one block longer the way it faces (BlockWoodenDevice:163-177, 191-205). Shape stays 'full', as the default state has no wand.

ASSUMED, not from the Java: state property 'facing' on both blocks (the base's is its output side); a bore set by /setblock has its base below; slots 0 and 1 are container.0 and container.1; the enchantment ids are the spec's (potency, wandfortune, charging, repair); 'node level' answers with the level as the first number in its reply.
TOLERANCES: vis checks allow for nodes regrowing 1 per 1200 ticks. The fortune check (27 or more coal from 21 ores) should fail by chance about once in 10,000 runs (estimate).

UNTESTED: the 16x16 mark over a nearly broken tool and the Width/Speed/Fortune text (need a drawn-mode look); head swing, beam and sounds (client only); Frugal and Unbreaking on the bore's tools (random); hoppers pulling tools out (Minecraft 1.4.7 has no hoppers, so the Java does not say); sided inventories such as a furnace as the base's target; Repair above level 2 (its maximum level is 2).

## Resolution

### 2026-12-27T23:33:55Z · @conductor

Contract B for arcane_bore (19 scenarios) and arcane_bore_base (10): every field and all 17 outlined attributes covered at their level. No scenario has run in a game yet, because the blocks do not exi

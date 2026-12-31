---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-devices-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane levitator and ear: contract B

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~130k tokens.
Covers: arcane_levitator, arcane_ear
Read first: spec Arcane Levitator block entity, Arcane Ear block entity
Java: TileLifter:19-88, BlockLifterRenderer:44-90, TileSensor:34-60, BlockWoodenDevice:47-81, BlockWoodenDevice:517-539
Files: planning/mods/thaumrust_3.contract_b/arcane_levitator.json, planning/mods/thaumrust_3.contract_b/arcane_ear.json

## Comments

### 2026-12-27T23:26:43Z · @test-smith

[test-smith] done: Contract B written for arcane_levitator (12 scenarios) and arcane_ear (7 scenarios): every fact and outlined attribute covered; nothing has run in game, as neither block is in the port yet.
Files: planning/mods/thaumrust_3.contract_b/arcane_levitator.json, planning/mods/thaumrust_3.contract_b/arcane_ear.json
STATUS: done
TESTS: 19 scenarios added, none run live and none seen to fail yet (the blocks do not exist). cargo test passes, but holds none of these.
E2E: dry-run pass; e2e-gen added nothing new. I did not confirm that the dry run reads contract_b.
CHECK: make contract-check reported a match before these files existed, so it says nothing about this copy. I checked this copy from a scratch folder (target/fleet/scratch/c14: the outline plus my two files as thaumrust_3.contract). For these blocks it lists only 'in the contract, not in the port'. I never opened the other writer's folder; I only saw its file count (2).
FOR THE BUILDER: the ear is drawn as a 3/16 plate, a middle post and four horns (BlockWoodenDeviceRenderer#renderWorldBlock; horns use ss_core 61 top and bottom, 45 sides), its outline is a full cube (BlockWoodenDevice#a sets full bounds for meta 1), and while it gives redstone its top sprite is 60 instead of 44.
TO WATCH ON THE FIRST LIVE RUN: the levitator scenarios use pigs with the attributes movement_speed 0, max_health 100 and gravity 0.01, entity NBT reads (Pos[1], Health), and areas up to 70 high; the ear scenarios use a copper bulb as a latch. I did not confirm that Horizon supports each of these. The vis scenario uses `thaumrust_3 node add|clear|level` with ~ coordinates; those forms come from a sibling ticket, not from this brief.
UNTESTED: the exact 10 ticks of the ear's signal, and that hearing the note again starts the 10 anew (only that it starts with the note, is still on about 3 ticks later and ends by itself; harness latency is too coarse); that the ear sounds only with air above (sound cannot be read); the levitator's sparkles and inner glow (looks only); boats (a minecart stands for both).

## Resolution

### 2026-12-27T23:26:43Z · @conductor

Contract B written for arcane_levitator (12 scenarios) and arcane_ear (7 scenarios): every fact and outlined attribute covered; nothing has run in game, as neither block is in the port yet.

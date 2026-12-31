---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- ticket
- role:test-smith
- needs-split
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: blocks, screens, mirrors, jars, warding, bore, world and content files

# thaumrust_3: recheck: blocks, screens, mirrors, jars, warding, bore, world and content files

Recheck mode, over one part of the finished port (not a diff). Everything here has unit tests and has passed its contract scenarios in the
game, so do not repeat those: look for what a scenario would not notice. For each feature in the area take the original's method
(`make java-outline CLASS=`, `java-show MEMBER=`; never whole classes) and hold our Rust beside it, line by line for constants, order,
conditions and random ranges. Known kinds of fault found late in this port:
- something right on the server but wrong on the player's screen (a client's copy that moves, turns or is lit differently; an old picture name);
- an effect across dimensions or in unloaded chunks;
- a value lost on /summon or on a save and reload;
- behaviour nobody wrote a scenario for: other mobs than the player using it, dispensers, creative mode, survival costs, sounds, particles, tooltips,
  config options, what happens when a block is replaced or its chunk unloads.

Left out by the person's decision, not findings: Flying Carpet, Rod of the Nine Hells, own art. Deferred features are named in the spec.
Never report a difference you did not see in both sources: give both places (Java method:line, our file:line), what a player would notice, and how sure
you are. Report at most the 15 that matter most; rank them.

Area B: every block and its block entity (jars, mirrors, hungry chest, levitator, ear, bore, crystal core, warded blocks, doors, plates, candles, nitor, tables, furnace and bellows), their screens, drops, light, sounds and models; mods/thaumrust_3/content (loot, tags, recipes, lang, models), asset-map.json. Our code: mods/thaumrust_3/hooks/src/glue/blocks and mods/thaumrust_3/content.

Acceptance
- [ ] Every feature of the area compared with the Java; the report lists what was compared.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T07:22:40Z · @conductor

A review only: change no file of the port. Write each finding to target/fleet/progress/tc3-recheck-b.md when you make it, and the whole ranked list in the report (report status done when the area is compared, partial if not). The Java: make java-outline / java-find / java-show DIR=assets/decompiled/Thaumcraft. target/e2e-report/summary.json is old: ignore it.

### 2026-12-29T07:25:52Z · @test-smith

[test-smith] partial: About a third to a half of area B compared, at the level of the glue code; no difference found that both sources confirm. The bore, research table, crucible, alembic, infusion altar, worktable, warding, crystal clusters, all renderers and most content files are not compared.
STATUS: partial
TESTS: 0 added (read only); cargo test passes (1041 in the main crate, 0 failed, 1 ignored elsewhere)
E2E: dry-run pass. e2e-gen was run with --check only, because without it the command writes mods/thaumrust_3/tests/e2e_actions.json and this ticket may change no file; it would add 2 stage_3_interactions.

RANKED FINDINGS: none.

COMPARED, Java and Rust both read:
- Magic mirror: BlockMirror, BlockMirrorItem, TileMirror against magic_mirror.rs (1-370), magic_mirror_transport.rs, src/magic_mirror/transport.rs. NOT read: magic_mirror_errands.rs (links across dimensions and unloaded chunks), src/magic_mirror.rs, the linked look of the item.
- Arcane levitator: BlockLifter, TileLifter against arcane_levitator.rs in glue and src.
- Crystal core: TileCrystalCore 15-180 against glue and src; the beam's tick only, not its drawing.
- Arcane door: BlockArcaneDoor against glue arcane_door.rs and parts of src/arcane_door.rs. Restoring a removed door (warding.rs) not compared.

COMPARED, GLUE ONLY (the Java and the hooks file were read, the helpers in mods/thaumrust_3/src were not, so their constants and formulas are unchecked):
- Brain in a jar and warded jar (BlockJar, TileJarBrain, TileJarFillable)
- Arcane ear (TileSensor), arcane pressure plate and bellows (BlockWoodenDevice, TileArcanePressurePlate, TileBellows)
- Hungry chest (BlockChestHungry only; TileChestHungry not read)
- Tallow candle (BlockCandle), nitor (BlockNitor; TileNitor not read)
- Crystal capacitor (TileCrystalCapacitor tick and save; BlockCrystal not read)
- Infernal furnace: only TileArcaneFurnace 20-200 against the tick, cook time and slot choice; not ejecting, bonus, flux, heat or structure.

CONTENT: hardness, explosion resistance, light and sounds of 22 block files were listed, but only the levitator, hungry chest and nitor were held against a Java constructor that was read. No loot table, tag, recipe, lang file, model or asset-map entry was compared.

SEEN, NOT FINDINGS:
- A plate's guests work a door in the port but never in the original (BlockArcaneDoor:274, src/warding.rs:205): the spec's section Arcane Door block entity says this is on purpose.
- The original limits a saved cook time to the current bellows' time after a reload (TileArcaneFurnace:101-107, the maximum is not saved); src/infernal_furnace.rs:69 does not. It matters only if bellows are added during an item and the chunk reloads before it is done, for at most 60 ticks once.
- BlockLifter.canConnectRedstone answers side > 1, while arcane_levitator.rs:133 connects dust on all four sides. Which directions Forge passes there was not in the sources read, so this is unconfirmed.

UNTESTED: everything under NOT COMPARED in the follow_up.

### 2026-12-29T07:29:30Z · @test-smith

[test-smith] partial: One finding: crystal clusters and the crystal core never give off their sparkles. Bore, crucible, alembic, clusters, infernal furnace and the altar's tick and sources were compared this time without other findings; research table, worktable, warding, most renderers, screens and most content files are still not compared.
STATUS: partial
TESTS: 0 added (read only); cargo test passes (1041 in the main crate, 0 failed, 1 ignored elsewhere)
E2E: dry-run pass. `make e2e-gen` was not run by this agent: without --check it writes mods/thaumrust_3/tests/e2e_actions.json, and this ticket may change no file. The agent before ran it with --check: it would add 2 stage_3_interactions.

RANKED FINDINGS
1. The crystal clusters and the crystal core give off no sparkles.
   Java: BlockCrystal.java:39-55 (randomDisplayTick). For every meta but 7 (the capacitor): when random.nextInt(6) == 0 (nextInt(4) for the core, meta 6) one FXSparkle of size 1.0, kind c, age factor 3, at x and z + 0.2 + rand * 0.6 and y + 0.2 + rand * 0.6; for the core its speed is added to the 0.2 of y. c is colors[meta] of {1, 4, 2, 3, 0} (line 17); for the mixed cluster (5) and the core (6) it is random.nextInt(5). The field Y is set to true on it.
   Ours: mods/thaumrust_3/hooks/src/lib.rs:643-650, block_animate_tick, calls candle, crucible, trees, furnace, levitator, nitor and flowers, not the crystals. glue/blocks/crystal_cluster.rs has no client code; glue/blocks/crystal_core.rs:187-202 makes only the runes; render_crystals.rs makes no particles. A search of the crate's .rs files for sparkle together with crystal or cluster finds nothing.
   A player notices: clusters in the world and a running core do not twinkle.
   Sure: high that it is missing. No mention of it was found in the spec or in the crystal contracts, so nothing says it was left out on purpose, but that search was by words on one line only.

All other blocks of the original with a client display tick were checked against that hook by name: candle, crucible, furnace, levitator, nitor, plants and leaves have one, and the flux goo's own (BlockFluxGoo:89-95) does nothing.

COMPARED BY THIS AGENT, Java and Rust both read, no other finding
- Arcane bore: TileArcaneBore 60-580 and BlockWoodenDevice 15-388 against glue arcane_bore.rs, arcane_bore_dig.rs, arcane_bore_base.rs and src arcane_bore.rs, arcane_bore_dig.rs. The client's side of dig() (beam, head movement, lines 283-403) was read in the Java only.
- Crucible: TileCrucible 60-438 and BlockCrucible 49-196 against glue crucible.rs 60-534 and src crucible.rs 1-390. The particles' own look was not compared.
- Alembic: TileAlembic against glue and src alembic.rs. The placing rule of BlockCrucibleItem was not read.
- Crystal clusters: BlockCrystal 15-200 and TileCrystal 11-50 against glue and src crystal_cluster.rs. BlockCrystal 200-230 not read.
- Infernal furnace: TileArcaneFurnace 200-308 and BlockArcaneFurnace 12-250 against glue infernal_furnace.rs 30-419 and src 1-250. The bonus itself (smelting_bonus) and the texture choice were not compared.
- Infusion altar: TileInfusionWorkbench 14-166 against src sources.rs 1-127 and glue infusion_altar.rs 60-389. ContainerInfusionWorkbench and its result slot were not read, so the order of results and the payment are unchecked.
- Block constants: hardness, resistance, light and tool of crucible, alembic, furnace (light 13 for heart and bars, 3 for the rest), table, research table, worktable, altar, air cluster, core, bore and its base match the constructors.

COMPARED BY THE AGENT BEFORE, no finding: magic mirror (block, item, transport), levitator, crystal core server tick, arcane door. Glue only, not the src helpers: brain jar, warded jar, arcane ear, pressure plate, bellows, hungry chest (block), candle, nitor, capacitor.

SEEN, NOT FINDINGS
- An item without aspects thrown into a boiling crucible is lost in the original (TileCrucible:243 sets its count to 0) and comes back out in ours; src and glue say this is on purpose (glue crucible.rs:266).
- From the agent before: a plate's guests work a door only in the port (on purpose by the spec); a saved cook time is not limited to the current bellows after a reload (TileArcaneFurnace:101-107, src/infernal_furnace.rs:69; at most 60 ticks, once); dust connects to the levitator on all four sides (arcane_levitator.rs:133) while BlockLifter.canConnectRedstone answers side > 1, unconfirmed.

UNTESTED: everything in the first follow_up; it was not reached within this ticket's budget.

### 2026-12-29T07:29:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T07:30:52Z · @conductor

Split: tc3-recheck-b2, tc3-recheck-b3.

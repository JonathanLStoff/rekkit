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

# thaumrust_3: recheck: entities, golems, aura, flux, world generation, villagers, config

# thaumrust_3: recheck: entities, golems, aura, flux, world generation, villagers, config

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

Area C: golems (all cores, upgrades, accessories, screen), iron guardian, wisp, firebat, angry zombies, projectiles, special items, aura nodes and flux events, taint-free world generation (trees, ores, structures, nodes), wizard and trades, config options, commands. Our code: mods/thaumrust_3/hooks/src/glue/entities, .../worldgen, aura and flux in both crates.

Acceptance
- [ ] Every feature of the area compared with the Java; the report lists what was compared.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T07:22:40Z · @conductor

A review only: change no file of the port. Write each finding to target/fleet/progress/tc3-recheck-c.md when you make it, and the whole ranked list in the report (report status done when the area is compared, partial if not). The Java: make java-outline / java-find / java-show DIR=assets/decompiled/Thaumcraft. target/e2e-report/summary.json is old: ignore it.

### 2026-12-29T07:26:26Z · @test-smith

[test-smith] partial: About half of area C compared with the Java. One confirmed fault (a summoned fire bat's hit does not count as a player's) and one unproven minor one (no sound when a flux event makes a wisp). Worker golems, most world generation, falling flux goo, the dart in flight and the commands are not compared.
STATUS: partial (review only, no file of the port changed)
TESTS: 0 added; cargo test passes (1041 + 22 passed, 0 failed, 1 ignored)
E2E: dry-run pass (243844 steps). make e2e-gen NOT run: it drafts tests/e2e_actions.json, and the conductor's comment says to change no file of the port.

FINDINGS, ranked
1. Summoned fire bat, confirmed in both sources. Java EntityFireBat.java:235-237: each attack of a summoned bat, before it picks blast, bite or burn, sets the target's recentlyHit to 60. Ours: hooks/src/glue/entities/mobs/firebat.rs:578-633 (attack) has no such step, and a search of the hooks crate finds last_hurt_by_player written only in golems/guard.rs:280-294 (the Visor). A player would notice: a mob killed by summoned fire bats alone gives no experience and no player-only drops. Sure of the code difference; the effect was not seen in the game. guard.rs count_as_a_players already does this for the Visor.
2. Wisp of a flux event, minor, not proven. Java AuraManager.java:874 calls wisp.aO() before the wisp is added to the world. I take aO to be vanilla's playLivingSound, but did not prove the name. Ours: wisp.rs:224-233 (spawn_wisp) and flux_events.rs:220-222 play nothing. A player would notice: no wisp sound at the moment it appears. Medium sure.

COMPARED, no other difference found
- Wisp: AI, targets, zap, drops, NBT, drawing. Fire bat: AI, attack, NBT, server side only; of the client part only the trail was read.
- Angry and giant zombie: targets, anger, damage, spawning. Their drops (loot files) and drawing were not read.
- Aura: exchange, pull, merge, drawing and giving vis, node changes, sending nodes to clients. Flux: random flux, event rolls, the event table and its actions. The +1 vis per 1200 ticks is a deliberate change in the spec.
- Alumentum, its dispenser, frost shard flight and hits. Of the dispenser's sound event and vertical aim I could not check the vanilla side.
- Golem base: healing and its flash, return home, right-clicks, cookie, pause. Guardian: whom it attacks, blow, Visor, PvP rule.
- Random aura node placement and its totem. Wizard's trade list. Config: the option list only, not each default.

PARTLY READ
- Special items: movement, burning and saving rules read; pickup, the client part and EntityFollowingItem's Java were not.
- Golem darts: the Java and the head of darts.rs only.
- aura.rs (ticking, saving, commands) was not read beyond its function list; node sending was.

UNTESTED (not compared at all)
- Worker golem goals (gather, supply, provide, harvest, water, essence, lid), cores, upgrades, golem placer, golem screens, golem saving and drops.
- Falling flux goo.
- World generation: trees, flowers, ores, mound, hilltop stones, tower, structure nodes, chunk regeneration. I read the Java of ThaumcraftWorldGenerator but not our side.
- Wizard's look and restocking, commands, the effect of each config option.
Reason: the reading budget ran out.

### 2026-12-29T07:30:21Z · @test-smith

[test-smith] partial: Most of area C is now compared with the Java, over two sessions. One solid fault (a summoned fire bat's hit does not count as a player's) and two small ones (no sound when a golem is placed or a flux wisp appears; other mods' crops are not replanted). Shapes of trees, mound and tower, golem screens and the item entities' client side are still not compared.
STATUS: partial (review only, no file of the port changed)
TESTS: 0 added; cargo test passes (1041 + 22 passed, 0 failed, 1 ignored)
E2E: dry-run pass (243844 steps). make e2e-gen NOT run: it drafts tests/e2e_actions.json, and the conductor's comment says to change no file of the port.

FINDINGS, ranked. All were found by reading; none was seen in the game.
1. Summoned fire bat. Java EntityFireBat.java:235-237: each attack of a summoned bat, before it picks blast, bite or burn, sets the target's recentlyHit to 60. Ours: hooks/src/glue/entities/mobs/firebat.rs:578-633 (attack) has no such step; last_hurt_by_player is written only in golems/guard.rs:280-294 (the Visor). A player would notice: a mob killed by summoned fire bats alone gives no experience and no player-only drops. Sure of the code difference.
2. No sound at the moment of appearing. Java calls aO() on the new entity: golem placed by hand (ItemGolemPlacer.java:192) and wisp of a flux event (AuraManager.java:874). Ours: items/use_items.rs:134-175 (place) and body.rs:920 (spawn_golem) play no sound, nor do wisp.rs:224-233 and flux_events.rs:220-222. A player would notice: a wood, clay, stone or iron golem is silent when put down. Medium sure: aO is an obfuscated vanilla method which I take to be playLivingSound from its use and its place among the names, not proven.
3. Straw golem with the intelligence core, crops of other mods. Java AIHarvestCrop.java:123-147 plants again any IPlantable whose plant is the harvested block, and 148-156 any vg seed item. Ours: golems/harvest.rs:82-94 (seed_of) knows only eight vanilla crops, so another mod's crop that is in minecraft:crops with age 7 is harvested but not planted again. Sure of the code; matters only with other mods.

COMPARED THIS SESSION, no other difference found
- Golem work: wood (gather, pick up, bring home), clay (what is missing, fetch, take; of the advanced clay golem its goals only), stone (advanced goals, take from home), straw (find, harvest, replant), tallow at crucible and alembic.
- Golem placer: rules and messages. Golem sound names in the entity files.
- Golem darts: aim, spread, damage, goal, smoke read on both sides. The flight and the hits follow vanilla's arrow, which I could not check.
- Falling flux goo, server side.
- World generation: ore counts and heights, infused veins (the vein's shape is vanilla's, not checked), cinderpearl, biome list for trees, order of steps in regeneration, hilltop stones' odds, node and glue.
- Commands: a search for ServerCommand in the Java found none; ours has one test command (generate).

COMPARED EARLIER, no other difference found
- Wisp, fire bat (server), angry and giant zombie (not drops or drawing), aura exchange and flux events, node sending, alumentum, frost shard, golem base, guardian, random nodes and totem, wizard's trade list. The +1 vis per 1200 ticks is a deliberate change in the spec.

PARTLY READ
- Silverwood: the second half of the Java only, not our shape code. Hilltop: Java read, our layout in the core crate not. Mound: only the first 50 or so of its block lines, and our template not opened. Marker range helpers in Utils.java: not read, only their callers.
- Special items: movement, burning and saving only.
- Config: the option list only, not each default or effect.

UNTESTED (not compared): greatwood shape and nest, silverwood shape, mound template, hilltop layout, wizard tower blocks, wizard's look and restocking, golem screens and containers, golem drops, client side of special and following items, drawing of the falling goo, each config option's default and effect. Reason: the reading budget.

### 2026-12-29T07:30:21Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Split into a2, a3, b2, b3, c2.

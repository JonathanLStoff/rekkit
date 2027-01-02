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
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: recheck: loot, spawns, config effects, golem renderer, plates, marker, block mirror, tree shapes

# thaumrust_3: recheck: loot, spawns, config effects, golem renderer, plates, marker, block mirror, tree shapes

A review only: change no file of the port. Write each finding to target/fleet/progress/<this ticket>.md when you make it. One context holds about ten classes: compare those a player meets first.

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



Area: what tc3-recheck-b2 and tc3-recheck-c2 list as NOT COMPARED in target/fleet/progress/tc3-recheck-b2.md and tc3-recheck-c2.md: loot files, spawns, config effects, structure templates, golem renderer, block mirror, marker, pressure plate, tree shapes, tags, hole sparkles.

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T08:47:53Z · @test-smith

[test-smith] done: Read-only recheck of what b2 and c2 left: 2 new findings, both small and only about looks (cracks and tint on a golem with a colour marker; the pressure plate's item is thinner and smaller). Inject loot weights, golem models, goo, marker, tree biomes, ores, spawn checks and door hinge match. All three checks pass.
STATUS: done (review only; no file of the port changed)
TESTS: 0 added; cargo test of mods/thaumrust_3: all pass (1063 in the largest binary, 1 ignored). The hooks crate's own tests were not run.
E2E: dry-run pass (245115 steps; a dry run plays nothing). e2e-gen: nothing new, e2e_actions.json has the same hash before and after.

FINDINGS, ranked (by reading both sources, none seen in the game)
1. LOW. A hurt golem with a colour marker shows fainter cracks than the original. Java: RenderGolemBase.java:55 sets the cracks' alpha to 1 - health, then ModelGolem.java:93-101 (the damage model is a ModelGolem too, RenderGolemBase:20-23) draws the marker and calls glColor3f(1,1,1), which puts alpha back to 1. Head cracks fade with health, but body, arm and leg cracks are at full strength from the first damage. The same call also ends the golem's own hit and heal shade (RenderGolemBase:34-42) for body and limbs. Ours: hooks/src/glue/entities/golems/render.rs:780-787 with crack_step (394) uses one strength for all pieces, and draw_model (841-843) tints them all. A player notices: a slightly hurt golem with a marker has faint cracks instead of strong ones, and its whole body flashes green when it heals. Only plain golems with a colour set. Sure of the code; that glColor3f resets alpha is OpenGL's rule, not in the archive. It looks like an accident of the original, so keeping ours is a fair decision.
2. LOW. The arcane pressure plate as an item is too thin and probably too small. Java: BlockWoodenDeviceRenderer.java:56-62 draws the item 2/16 thick (0.125), scaled 1.3 and raised 0.6. Ours: content/assets/thaumrust_3/items/arcane_pressure_plate.json points at the block model models/block/arcane_pressure_plate.json, 1/16 thick, and neither file has a display section of its own (parent minecraft:block/cube). A player notices: a thinner icon in the inventory and hand. The placed plate is right. Sure of the thickness; how large the icon looks was not checked.

NOT FINDINGS, FOR A DECISION
- Firebats: Java Config:786 names the one Nether biome of 1.4.7 (yy.j); ours, spawn_firebat.json, is every Nether biome. The spec says 'in the Nether', so this fits it.
- Rolls of the loot added to vanilla chests: weights and counts match, but how many stacks the original draws per chest is vanilla code outside the archive. From memory the 1.4.7 dungeon chest drew 8 times, while inject/dungeon.json draws 1-3 times. If that memory is right, dungeon chests give clearly less Thaumcraft loot than the original. Unconfirmed, so not ranked.

COMPARED, NO OTHER DIFFERENCE
- Loot: the five inject tables, items, weights and counts, against Config:2782-2819 (not the 'empty' weights, which stand for vanilla). Block loot of all six infused stones against BlockCustomOre:80-95.
- Golem renderer: every cube, texture offset, pivot and mirror of ModelGolem, ModelGolemAdvanced and ModelGolemAccessories; walk, arm, carry and sway angles; which head, legs and arms each core shows; accessory order; carried item (RenderGolemBase:76-187 against render_extras.rs); lengths of the action (8), left arm (3) and heal (5) motions and the places that start them. One trifle: with only the left arm raised, the original leaves the right arm where the shared model last had it, ours keeps it swinging.
- Spawns: weights and group sizes; angry zombie's biome check (EntityBrainyZombie:59-62 against zombies.rs:296-307). That both config switches are mapped to their mobs was seen in src/config.rs:53-54 only.
- World: tree biomes, aura and aspect for all 23 vanilla rows (CommonProxy:300-322 against src/worldgen/biomes.rs), including that greatwoods follow the silverwood flag. This closes b2's open point. Heights and counts of cinnabar, amber and infused stone (ThaumcraftWorldGenerator:178-214) against the placed features.
- Rendering: flux goo surface (BlockFluxGooRenderer against src/render/flux_goo.rs), falling goo square (size, alpha, facing), marker model, placed plate sizes and its three settings' textures.
- Arcane door hinge (ItemArcaneDoor:35-63), left open by b2.

TAKEN FROM b2 AND c2, NOT REPEATED: block mirror and hand mirror behaviour, marker and plate behaviour, tree shapes, mound and tower templates, their chests, config defaults and effects, hole sparkles, block tags.

NOT COMPARED
- sounds.json: every event was listed, but the Java's sound list was not found with java-find, so names and variants were not checked.
- Item tags (vanilla_logs, no_smelting_bonus, nuggets).
- Pixels of any texture, including the wizard's skin and the hand mirror's screen background (GuiHandMirror only draws one picture; our screen file was not opened).
- Firebat's dark check: Java EntityFireBat:278-285 was read, our firebat.rs:226 only by name and test title. Golem shadow size (0.25) and falling goo shadow (0.5).
- regen.rs (c2 did it), magic_mirror_errands_file.rs, connected glass, the glue of the goo renderer (which blocks count as clay, ice or opaque).
- Vanilla roll counts and the desert tower's block swaps: vanilla code, not in the archive.

UNTESTED: I looked for no tests covering the two findings.

## Resolution

### 2026-12-29T08:47:53Z · @conductor

Read-only recheck of what b2 and c2 left: 2 new findings, both small and only about looks (cracks and tint on a golem with a colour marker; the pressure plate's item is thinner and smaller). Inject lo

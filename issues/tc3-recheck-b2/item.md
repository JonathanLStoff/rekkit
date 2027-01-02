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

# thaumrust_3: recheck: warding, portable hole, totem, goo, trees and loot

# thaumrust_3: recheck: warding, portable hole, totem, goo, trees and loot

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



Area: Warded stone, glass, doors, plates and keys (placing, breaking, restoring, owners), magic_mirror_errands.rs and the hand mirror, portable hole, obsidian totem, marker, infused stone, flux goo, saplings, silverwood and greatwood blocks, shimmerleaf, cinderpearl; loot tables, tags and lang of content/.

Acceptance
- [ ] The report lists what was compared and what was not.
- [ ] Findings with both places, ranked.

owns: (nothing: read only)

## Comments

### 2026-12-29T08:10:09Z · @test-smith

[test-smith] partial: Recheck by reading both sources: 2 small differences found (a plate's guests also work a door; the portable hole's price through warded blocks when wards are off). Partial, because the block mirror, the marker and tree shapes were not compared and e2e-gen was not run.
STATUS: partial (a review; no file of the port was changed)
TESTS: 0 added; the existing ones: 1072 passed, 0 failed, 1 ignored (cargo test of mods/thaumrust_3; the hooks crate has its own tests, not run). E2E: dry-run finished without an error in its last lines (setup.json written, 244415 action steps); only the end of its output was read.
NOT RUN: make e2e-gen. It writes a draft of tests/e2e_actions.json, and this ticket says to change no file of the port.

FINDINGS, ranked
1. A plate's guests also work a door. Java BlockArcaneDoor.java:255-291: the door's owner and its guests (their access digit cut off at :259) are looked for as to.owner.equals(u) || to.accessList.contains(u). The plate's list holds entries WITH the digit (ItemKey.java:94 adds level + name), so contains never matches and only the plate's OWNER counts. Ours: mods/thaumrust_3/src/warding.rs:205-209 (shares_people, through may_use) and src/arcane_door.rs:32-41 count the plate's guests too. A player notices: Ann's door beside Dan's plate, where Ann was let in with a key: ours opens and closes with the plate, the original's never moves. Sure of the difference: high, seen in both. The original's line looks like its own mistake, and our tests expect the present behaviour (warding.rs:476-477, arcane_door.rs:125-131), so it may be intended; the code has no note that says so where I read. Low harm.
2. With allow_warded_stone off, the portable hole charges less at warded blocks. Java BlockWarded.java:20 and BlockCosmeticOpaque.java:107 then have hardness 10 and 5, so ItemPortableHole.java:73-80 counts and charges through them (the hole still stops at them, for their tile entity, :45). Ours: hooks/src/glue/blocks/portable_hole.rs:38 reads the block's own hardness, always -1 (content horizon/block/warded_glass.json), so src/portable_hole.rs:124-126 ends the count there. A player notices: fewer charges spent, or a click that works where the original said the charge is too low. Only with the option off. Sure: high from reading, not played.

COMPARED, no other difference seen (reading only, nothing played)
- Warding: BlockWarded, TileOwned save data, ItemKey, WorldTicker restore (to :90), ItemWandCasting:150-189, pearl rule (EventHandler#entitySpawns), BlockWardedItem names. Names against UUIDs is a noted choice of the spec.
- Arcane door: clicks, plates, drops, restoring. Hanging: ItemArcaneDoor against hang(), but not hinge() itself.
- Warded glass: the metadata 2 parts of BlockCosmeticOpaque; block properties and loot.
- Portable hole: ItemPortableHole, TileHole's server tick, BlockHole properties.
- Hand mirror: ContainerHandMirror and ItemHandMirror#transport against the screen, the calls and most of send_by_hand. magic_mirror_errands.rs lines 1-400 were read for logic; the original has no errands to compare with.
- Obsidian totem and tile: sprite choice, hardness, resistance.
- Infused stone: vis trades, experience; loot of the air and dull ones.
- Flux goo and the falling layer: rules against EntityFallingFluxGoo; its glue only to about line 170.
- Saplings: growth, cost, light, soil. Shimmerleaf and cinderpearl: soil, light, particles, loot.
- Greatwood and silverwood: decay, marking, drops, light, log drops.
- Loot tables, horizon/block properties and en_us names of the blocks above.

UNTESTED / NOT COMPARED
- BlockMirror, BlockMirrorItem, TileMirror and the mirror's own transport, emerge, effects, send_away; magic_mirror_errands_file.rs; the hand mirror's linking click, tooltip and messages (use_items.rs); GuiHandMirror.
- Marker: only BlockMarker, BlockMarkerItem and white_marker's properties were seen. TileMarker and both marker.rs were not compared.
- Pressure plate: our glue was read, but not held beside BlockWoodenDevice.
- Tree shapes (WorldGen* classes against tree_shape.rs), world generation, all tags, textures and models, sounds.json, connected glass, goo rendering.
- TileHole's edge sparkles (:108-215) were read in the Java but not found or checked in ours. The same for the sparkle when a hole opens (ItemPortableHole.java:59); the one when it closes is there (render_starfield.rs:285).
- Loot of the other infused stones and markers.

### 2026-12-29T08:15:02Z · @test-smith

[test-smith] done: Recheck by reading both sources: 2 small rule differences (a plate's guests also work a door; the portable hole's price through warded blocks when wards are off) and 1 wording difference where ours is the correct one. No other fault seen in what was compared; what was not compared is listed in the notes. make e2e-gen was not run.
STATUS: done (a review by two agents in turn; no file of the port was changed)
TESTS: 0 added; existing: 1072 passed, 0 failed, 1 ignored (cargo test of mods/thaumrust_3, run again now; the hooks crate has its own tests, not run).
E2E: dry-run pass (setup.json written, 244415 action steps). A dry run plays nothing in the game.
NOT RUN: make e2e-gen, though the brief lists it. It writes a draft of tests/e2e_actions.json, and this ticket says to change no file of the port.

FINDINGS, ranked (all by reading, none played)
1. A plate's guests also work a door. Java BlockArcaneDoor.java:255-291: the door's owner and its guests, their access digit cut off at :259, are looked for with to.owner.equals(u) || to.accessList.contains(u) (:274, :284). The plate's list holds entries WITH the digit (ItemKey.java:94), so contains does not match a plain name and in effect only the plate's OWNER counts. Ours: mods/thaumrust_3/src/warding.rs:205-209 (shares_people, through may_use), used by src/arcane_door.rs:32-41, counts the plate's guests too. A player notices: Ann's door beside Dan's plate, where Ann was let in with a key: ours opens and closes with the plate, the original's does not move. Sure of the difference: high. The original's line looks like its own mistake and our tests expect the present behaviour, so it may be intended; I saw no note saying so. Low harm.
2. With allow_warded_stone off, the portable hole charges less at warded blocks. Java BlockWarded.java:20 and BlockCosmeticOpaque.java:107 then have hardness 10 and 5, so ItemPortableHole.java:72-80 counts through them (the hole still stops at them, for their tile entity, :45). Ours: hooks/src/glue/blocks/portable_hole.rs:38 takes the block's own hardness, which stays -1, so src/portable_hole.rs:124-126 ends the count there. A player notices: fewer charges spent, or a click that works where the original said the charge is too low. Only with the option off. Sure: high.
3. Tooltip of a broken linked mirror, across dimensions. Java BlockMirror.java:61 writes the name of the dimension the BROKEN mirror stood in beside the partner's coordinates; ours (src/magic_mirror/mod.rs:61-66) names the partner's dimension. Ours is right and the original looks mistaken: reported only as a difference, no change advised.

COMPARED, no other difference seen
- Warding: BlockWarded, TileOwned save data, ItemKey, WorldTicker restore (to :90), ItemWandCasting:150-189, pearl rule, BlockWardedItem names, creative tab with the option off. Names against UUIDs is a noted choice of the spec.
- Arcane door: clicks, plates, drops, restoring; hanging except hinge().
- Pressure plate: clicks, settings, who presses, timing, sounds, signal, removal (BlockWoodenDevice meta 2 and 3, TileArcanePressurePlate).
- Warded glass: properties, loot.
- Portable hole: ItemPortableHole, TileHole tick, BlockHole properties, the edge sparkles (:108-215), the sparkle on opening and closing, the blacklist's defaults.
- Magic mirror: BlockMirror, BlockMirrorItem, TileMirror (link, unlink, price, exit, motes, sound, save), placing, support, shapes, tooltip, message. Hand mirror: linking, opening, broken link, transport, container and screen. magic_mirror_errands.rs was read for logic; the original has nothing to hold beside it.
- Marker: BlockMarker, BlockMarkerItem, TileMarker against both marker.rs. The golems' distances in src/marker.rs belong to the golem classes and were not checked.
- Obsidian totem and tile: sprite choice, hardness, resistance. Infused stone: vis trades, experience; loot of air and dull, and fire and vis have the same table shape.
- Flux goo and the falling layer: rules; the glue only to about line 170.
- Saplings, shimmerleaf, cinderpearl: growth, soil, light, particles, loot, patches (WorldGenCustomFlowers).
- Greatwood and silverwood: tree shapes (both WorldGen classes), tiers, spiders, webs, node, chunk odds, decay, drops, light, charcoal.
- Block tags for wood, leaves, saplings, tools, beacon and hole blacklist; the en_us block names registered at CommonProxy:90-208 for this area.

UNTESTED / NOT COMPARED
- magic_mirror_errands_file.rs, GuiHandMirror's drawing, hinge() of the door.
- The rest of the flux goo glue; goo rendering; connected glass.
- Textures, models and renderers (marker, plate, mirror frame, hole layers beyond the numbers their tests hold), sounds.json.
- Loot of the water and earth infused stones; item tags beyond vanilla_logs and no_smelting_bonus.
- How the biome list was chosen for the trees; regen.rs (regeneration of old chunks) was not compared.
- Nothing was played in the game.

## Resolution

### 2026-12-29T08:15:02Z · @conductor

Recheck by reading both sources: 2 small rule differences (a plate's guests also work a door; the portable hole's price through warded blocks when wards are off) and 1 wording difference where ours is

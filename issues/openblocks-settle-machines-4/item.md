---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- mod:openblocks
- step:2
- role:test-smith
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: settle contracts: sprinkler

Two writers wrote these contracts without seeing each other: writer A in planning/mods/openblocks.contract/, writer B in planning/mods/openblocks.contract_b/. You are the third and may read and edit both files of your names, and no others. Read planning/mods/openblocks.steps.md first; its rule about one folder does not apply to you, its other rules do. Then for each name:

1. `make contract-compare MOD=openblocks 2>&1 | grep "<name>:"` shows the differences. Settle each from the Java member that decides it, never by taking one writer's word, and write the same right value into both files (texture paths without assets/ and without #; no keys that `make contract-check SCHEMA=1` does not have: move such facts into `java` or `use`). One `use` text in both.
2. `covers` holds the attribute text of planning/mods/openblocks.features.json, word for word, without `L3: `. Texts there were changed after some files were written: bring the old ones up to date.
3. Every attribute a step can test has a scenario in at least one file. Add what is missing; planning/mods/openblocks.steps.md shows sneaking, screens, recipes, redstone, settings, loot, worn things.
4. Correct every scenario that breaks a rule of that page: a state that relies on a default direction, a `sneak` option, `give` followed by `hold`, a regex that puts a property next to its value, 0.5 in `summon` or `tp`, a check that cannot fail.
5. Where both files prove the same thing, keep the stronger scenario and delete the other. No two scenarios of a name have the same title.
6. Decisions 1 to 18 in planning/mods/openblocks.groups.md win.
7. Blocks: both files have the keys `gui` and `energy` and the machine proofs of the page's section "Facts and machine proofs". An open or closed screen is checked with `ctl screen`, as the page shows, never with `ctl menu`.

Done: `make contract-compare` names no difference for your names, and writer A's check and `py -3 target/fleet/check_b.py <names>` name no placeholder and no broken step in your names. An attribute that only the other file covers may stay listed by one of the two checks; one that no file covers is named in the report's notes with the reason.

Size: ~90k tokens.
Covers: sprinkler
Files: planning/mods/openblocks.contract/sprinkler.json, planning/mods/openblocks.contract_b/sprinkler.json

## Comments

### 2026-12-30T01:39:26Z · @test-smith

[test-smith] done: sprinkler contracts settled in both folders: default shape confirmed as axis=x from the Java, the drain, the tank fill (water and xpJuice, from below, only when empty), the bonemeal refusal and the tank save added; duplicates removed; writer B's file now has no scenarios (all were duplicates of A's). Only the client spray particles stay without a scenario (no step can see them; named in the use text).
Files: planning/mods/openblocks.contract/sprinkler.json, planning/mods/openblocks.contract_b/sprinkler.json
TESTS: 0 unit tests (contract work only); scenarios: 12 in A's file (A holds all of them), 0 in B's file. E2E: not run (the ticket says build nothing and run no e2e target; make e2e-gen and make e2e-mod DRY_RUN=1 and cargo test were skipped for that reason). UNTESTED: (1) client spray particles FXLiquidSpray, spacing and fill by particle setting 0 to 2, and the nozzle swing: client-only visuals, no step sees them, named in the top-level use text; (2) the enabled flag and the tick counter of the reload scenario: no step reads them (the Java does not write them, and the port's NBT names for flags and ticks are not fixed), only the tank and the bonemeal are read after a reload; (3) 'on top of a solid block' as a refusal (placing against a side face): no step clicks a side for a refused placement; the placement from the floor is tested; (4) 'water material' and 'TESR-only render': no step reads a material or a render mode. DIFFERENCES FOUND AND DECIDED: (a) Default shape: both files had shape [0,0,4.8,16,4.8,11.2] with default axis x. Java decides: BlockSprinkler#func_149719_a (BlockSprinkler.java 41) maps box 0.3-0.7 x, 0-0.3 y, 0-1 z through the orientation; BlockRotationMode TWO_DIRECTIONS (BlockRotationMode.java 57-107) with ctor ids in validOrientations order (BlockRotationMode ctor 431-436): metadata 0 = ZN_YP; Orientation ctor (Orientation.java 97-105) gives z = x cross y = +X for ZN_YP, and BlockSpaceTransform's generated matrix (createTransformMethod 74-82, createTransformMatrix) maps block z to world x, so the box is long along x: default axis=x, shape kept. Placed by a player: TWO_DIRECTIONS#getPlacementOrientationFromEntity (BlockRotationMode.java 77-79): looking east or west gives ZN_YP (axis x), north or south gives XP_YP (axis z); a player looking south gets axis z, as A's placement scenario checks. (b) The tank drain (A only): TileEntitySprinkler#func_145845_h lines 159-162: when ticks % 20 == 0, drain(1,true), enabled = something drained. Added as a level-4 scenario, 200 ticks gives 40 mB from 50 (accepted 39-41 for the tick window). (c) Fill from below (A only): func_145845_h lines 145-153: when the tank is empty (getFluidAmount <= 0) fillFromSide DOWN, before the drain on the same tick; createSyncedFields line 64: SyncableTank(Config.sprinklerInternalTank) with water and xpJuice. Added: water fill from a data-merged openblocks:tank at (0,-1,0) (TileEntityTank#createSyncedFields: field tank; 49 or 50 after 5 ticks because the drain at ticks 0 runs after the fill); xpjuice fill (FluidName xpjuice); and the 'when empty' test (10 mB of water is not topped up from a full water tank below). (d) Stick refusal (new): TileEntitySprinkler inventory isItemValidForSlot (line 51) accepts only BONEMEAL (item damage 15). (e) Bonemeal consumption (both): func_145845_h line 155-157, ticks % 600 == 0, first at ticks 0; A's 600 test now reads 5 at tick 402 before reading 4 at 622 (the 'not before' part had no reading before). (f) Save (B's reload test was identical to A's; kept A's, extended with a tank of 30 mB read as 28 to 30 after a reload): func_145841_b and func_145839_a write only the inventory in this class; the tank save is the port's rule (the attribute and the outline's note say the tank must be saved). (g) Recipe (both identical; kept A's): ifi / iri / ifi per the outline (Config 442-445, not re-read by me); A's slot order matches. (h) Watered and dry fertilise scenarios (both): A's kept (B's dry lacked area and was a weaker proof); dry uses an empty openblocks:tank below. (i) A's title 'takes a stack' (it inserts one bonemeal, expect ==1) renamed to 'takes one bonemeal'. (j) The top-level use text (both files, same): the spray by particle setting (SPRINKER_MOD 1, 5, 20 and SPRINKER_DELTA 0.2, 0.25, 0.5 from TileEntitySprinkler lines 42-43), FXLiquidSpray, the swing, no sound. (k) covers texts: all match planning/mods/openblocks.features.json word for word (no change needed). (l) java text: B's longer text kept in both (the box, the rotation, the tank, the tick order, the inventory rule, the fertilise draw, the settings); the settings values 50 mB, 500, 200, 4, 600, 20 come from the outline's settings list (base table) and were not re-read from Config.java. NAMES: every obfuscated name used (func_149719_a, func_145845_h, func_145841_b, func_145839_a, field_151586_h, field_150411_aY, field_150429_aA) is in planning/mods/openblocks.names.md. CHECKS: make contract-check MOD=openblocks VERBOSE=1 for sprinkler: only the client spray particles attribute has no scenario, plus the normal missing-in-port line; no placeholder, no broken step. py -3 target/fleet/check_b.py sprinkler: no placeholder or broken step; it lists A's covered attributes as having no scenario in B's file (allowed: the other file covers them) and the level-3 and level-5 needs for B's empty scenario list.

## Resolution

### 2026-12-30T01:39:27Z · @conductor

sprinkler contracts settled in both folders: default shape confirmed as axis=x from the Java, the drain, the tank fill (water and xpJuice, from below, only when empty), the bonemeal refusal and the ta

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

# openblocks: settle contracts: xpshower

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
Covers: xpshower
Files: planning/mods/openblocks.contract/xpshower.json, planning/mods/openblocks.contract_b/xpshower.json

## Comments

### 2026-12-30T01:39:52Z · @test-smith

[test-smith] done: xpshower settled in both writer folders: one use text, one java text, tank data as tank:{...}, bucket and fill commands replaced by data merge, duplicates removed, xp_orb_no_fly as the orb id. contract-compare names no difference for xpshower.
Files: planning/mods/openblocks.contract/xpshower.json, planning/mods/openblocks.contract_b/xpshower.json
TESTS: 0 added to mods/openblocks/tests (contract task; not run). E2E: not run (conductor: no e2e target, no build). Scenarios: A keeps hand placement (stone wall, facing north) and east fill with the front tank checked; B keeps four facings, 1500 mB fill in two cycles, tank in front, redstone stop, 250 mB rounding and reload. UNTESTED: 'a liquid spray of xp juice shows while it spawns orbs' (client particles, spawnLiquidSpray in TileEntityXPShower#trySpawnParticles; no step can check it; a person checks it, named in use; removed from covers in both files, no file covers it). Differences decided by Java: (1) use: only B wrote one; kept B's text, it matches trySpawnParticles (particle level 0 always, 1 one in three, spread 0.4 and 0.7, timer 10) and no GUI. (2) java: both files agree on the rule; one text kept (BlockXPShower: Material rock, func_149662_c false = not opaque, FOUR_DIRECTIONS, SURFACE, TESR_ONLY, setBoundsBasedOnOrientation 0.4375..0.5625, z 0..0.5625 = shape 7,7,0,9,9,9; TileEntityXPShower GenericTank 1000). The TESR model boxes were not read. (3) Tank data: the shower's tank block openblocks:tank takes tank:{FluidName,Amount,Capacity:16000} via data merge, as decided; B's root FluidName on the tank removed. The shower's own buffer is at its root (bufferTank.writeToNBT on the TE, so FluidName/Amount/Capacity at root): its expect_data reads Amount at root, which is right. (4) Fill: TileEntityXPShower#trySpawnXpOrbs calls bufferTank.fillFromSide(50, ...) and GenericTank#fillFromSide(maxDrain,...) uses Math.max(maxDrain, getSpace()), so every cycle fills the buffer to 1000 from the wall side (orientation.north() = opposite facing); the 1000 mB per cycle claim holds. Cycle every 3 ticks (getTicks % 3 == 0), only when isOn (updateState: not powered). (5) Orb value: xpInTank = amount/Config.xpToLiquidRatio, drainable = xp*ratio; the ratio 20 is the features text, Config.xpToLiquidRatio not read (java-show found no Config member): not verified. (6) Orb split (EntityXPOrb.func_70527_a) is vanilla and not in the decompiled folders nor planning/mods/openblocks.names.md: the orb counts 4 (50 points, 250 mB->12 points: 7,3,1,1), 3 (25 points) and 7 total in the 1500 mB case depend on the vanilla split table; a person should confirm them against the vanilla jar. (7) Orb id: B used minecraft:experience_orb, A openblocks:xp_orb_no_fly. EntityXPOrbNoFly has zero velocity and no fly, so it stays in its cell; the id follows the contract name xp_orb_no_fly (its file is settled in openblocks-settle-xp-3). (8) A's bucket fills (openblocks:xpbucket, not an id in the port: the bucket is openblocks:filledbucket) replaced by data merge, as the page says. (9) A's fill commands removed: a command has world coordinates, and the plot starts empty. (10) A's tick freeze and no-tank scenarios removed as duplicates; A's chunk and redstone scenarios removed for B's (B's reload scenario keeps the buffer, A's only showed the shower running). (11) Facing: every setblock states its facing; the wall is the side opposite the facing (orientation.north()). Check status: contract-check names only 'missing -> in the port' and the attributes that B alone covers (allowed); check_b names the spray only. Not run: cargo test and e2e (conductor: no build, no e2e target).

## Resolution

### 2026-12-30T01:39:52Z · @conductor

xpshower settled in both writer folders: one use text, one java text, tank data as tank:{...}, bucket and fill commands replaced by data merge, duplicates removed, xp_orb_no_fly as the orb id. contrac

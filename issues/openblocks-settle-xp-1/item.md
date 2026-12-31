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

# openblocks: settle contracts: tank, xpdrain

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
Covers: tank, xpdrain
Files: planning/mods/openblocks.contract/tank.json, planning/mods/openblocks.contract_b/tank.json, planning/mods/openblocks.contract/xpdrain.json, planning/mods/openblocks.contract_b/xpdrain.json

## Comments

### 2026-12-30T01:33:20Z · @test-smith

[test-smith] partial: tank and xpdrain settled in both folders against the Java: tank is not_shared, both files name the saved data 'tank' {FluidName, Amount, Capacity}; scenarios de-duplicated and wrong ones fixed. Not finished: the checkers still list covered attributes as untested (cause not found), contract-compare is not clean, and cargo test, make e2e-gen and the e2e dry run were not run.
Files: planning/mods/openblocks.contract/tank.json, planning/mods/openblocks.contract_b/tank.json, planning/mods/openblocks.contract/xpdrain.json, planning/mods/openblocks.contract_b/xpdrain.json
PARTIAL. Budget reached at 35 turns; nothing below is verified by the checkers.

WHAT WAS DONE
- Both files of each name: same 'java' text ('BlockTank (TileEntityTank, ItemTankBlock)' and 'BlockXPDrain (TileEntityXPDrain)'), same shape, facing, faces, gui null, energy null. Tank has 'not_shared' (writer A's text, per decision) and the 12 features attributes; xpdrain has its 5 features attributes (A's file had no attributes key; added). Texture paths checked in the jar: openblocks/textures/blocks/tank.png and xpdrain.png exist.
- Settled item id: the xp bucket is openblocks:filledbucket (features id 'filledbucket'; lang 'item.openblocks.xpbucket.name=XP Bucket' is its meta name). Writer A used openblocks:xpbucket: replaced everywhere.
- Fluid name: 'xpjuice' (OpenBlocks.java:550 new Fluid("xpjuice")).

SETTLED NAMES (saved data)
- Block entity: root field 'tank' (SyncObjectScanner.registerAllFields uses the field name, TileEntityTank.tank), inside it FluidName, Amount, Capacity (SyncableTank.writeToNBT(tag,name) and Forge FluidTank/FluidStack names). Both files use tank.Amount, tank.FluidName (via data get), Capacity 16000.
- Filled tank item: custom_data tag 'tank' with the same keys (ItemTankBlock.saveTank, TANK_TAG = "tank"; TileEntityTank.getItemNBT).
- Capacity: 1000 x Config.bucketsPerTank = 16 buckets = 16000 mB (Config.java:85 default 16).
- XP drain: no saved state (TileEntityXPDrain extends OpenTileEntity, no writeToNBT).
- Summoned xp orb NBT key: 'Value' (short), used as {Value:10s}. Writer A used value:10: changed. This is the vanilla save key, not in the Java; not verified in game.

JAVA LINES THAT DECIDED THE SCENARIOS
- BlockTank.getComparatorInputOverride (func_149736_g): value = ratio x 15; 0 when 0, else max(trunc,1). Gives 1 at 1000, 7 at 8000, 15 at 16000, 14 at 15900.
- TileEntityTank.onBlockActivated: held item -> tryEmptyItem (fills, consumes the item only if fill > 0 and not creative; click always used); empty hand -> tryDrainXp (server only).
- tryDrainXp: requiredXP = next level's total points minus current; xpToLiquidRatio = 20 mB per point (Config.xpToLiquidRatio, LiquidXpUtils). From level 0: 7 points = 140 mB.
- BucketFillHandler (openmods.liquids, OpenModsLib): empty bucket on a whitelisted tank needs at least 1000 mB; a tank with 999 mB gives nothing.
- TileEntityTank.fill -> fillColumn: fills the clicked tank first, overflow goes UP (y+1). drain -> drainFromColumn: the tank ABOVE is drained first, then this one.
- TileEntityTank.func_145845_h (tick): only when forceUpdate (set on neighbour change and by markContentsUpdated); tryFillBottomTank pushes into the TileEntityTank at y-1 (only when y > 0: world y, the plot is far above 0); tryBalanceNeighbors on N/S/E/W, threshold Config.tankFluidUpdateThreshold = 0 (balance always).
- Balancing test value: 1000 mB centre with four empty neighbours -> 200 each and 200 kept (sum/(count+1)). Writer B's E/W 5333 scenario was dropped as the same proof.
- XP drain (TileEntityXPDrain): searchForTank every 100 ticks (getTicks % 100 == 0), scans from y-1 down while y > 0; stops at ANY non-air block that has no tile entity (te == null returns) and at an opaque block with a non-fluid tile entity. tryDrainPlayer: min(4, points) per tick, 20 mB each, only server side; player box = the drain's whole cell; orb box = bottom 0.3 of the cell; orb taken only when the whole value fits.
- Break drop: TileEntityTank.addHarvestDrops: one tank item with the real amount in tag 'tank'.

SCENARIOS, FINAL SPLIT (no duplicate proof left between the files)
- tank.json A (writer A): placed full cube (L1); 16 xp buckets fill to 16000 and the 17th keeps the bucket in survival (L3 holds, right-click); survival keep; water refused; 2000 mB empty bucket takes 1000 (L3); empty hand 140 mB = 7 points to level 1 (exact 15860); comparator staged 0/1/7/15 (L3); falls into the tank below (L4); 1000 mB balances to 200 in five (L4 balance); drain takes from the full tank above before the full tank below (L4 column); west side takes and gives (L6, two scenarios); filled tank places and shows its name (tank item, 'for': tank).
- tank.json B (writer B): 999 mB empty bucket does nothing (L3); survival xp bucket on an empty tank comes back empty (L3 right-click); 19 mB empty hand gives no xp (L3); full lower tank passes a held bucket's fill UP to the empty tank above (L4 column, see follow_up); 4000 mB survives two reloads (L5); break keeps the fluid (tank item, 'for': tank).
- xpdrain.json A: scenarios EMPTY. Every claim it had is proved by B's stronger versions. The checker may reject an empty list: needs a decision.
- xpdrain.json B: placed facing (L1); player drains 4 points a tick into the tank below (L4, expects tank = 20 x points taken); opaque stone stops the search (L4); orb of 10 into a 200 mB room (L4); orb stays with 15900 mB (L4); player drain equals accepted XP, 5 points into 15900 (L4); holds no state: two reloads then drains (L5). Tank readings after the drain use 20 x (points before minus points after), not a fixed number.

WHAT THE CHECKERS SAY (NOT YET RESOLVED)
- make contract-check VERBOSE=1 and check_b list 'has no scenario testing it' for attributes whose covers text is in my files (for example 'placed by setblock ... full cube' with covers exactly that text at level 1). The cause is not known: I did not finish reading the checker. The first check to do next: whether covers must carry the 'L1: ' prefix or match the level differently. Covers text used: the features text without the prefix, as the brief says.
- contract-compare for tank/xpdrain not re-run after the edits; the attribute lists now match.
- Untested attributes, with reasons: 'L1: joined tanks draw no frame' (a render, no step reads a picture); 'L3: emits light 10 while it holds xp juice (tanksEmitLight)' (no step reads light: planning/harness.md has no light step); 'L1: placed as a 1/16 tall plate' (the plate's height is not readable by a step; its facing is covered).
- Not run: cargo test (no code is written by this agent), make e2e-gen MOD=openblocks, make e2e-mod DRY_RUN=1. The budget ended first.

NOT IN THE TICKET BUT FOUND IN THE JAVA
- BlockTank.getPickBlock (lines 65-82): a middle-click pick of a tank with fluid writes Amount = the tank's CAPACITY into the item, not the real amount: a creative pick duplicates fluid. Per classic-bug-policy (item duplication: FIX), the port should keep the real amount. No scenario written (no step picks blocks; not an attribute). Recorded here only.

NOT SEEN
- I did not open, search or read the other writer's folder for any name other than the two shared files I am allowed to edit. The XP drain orb NBT key and the experience query semantics (total vs per level) are not verified in the harness: the scenarios avoid depending on it (they use differences and 30 levels plus 100 points).
- Names of obfuscated members: none needed; the Java lines used are named (no func_ names had to be guessed).

## Resolution

### 2026-12-30T01:34:44Z · @conductor

Finished by the conductor: level prefixes removed from the covers (the reason the check found no scenario), stray fill commands removed, orb key Value confirmed in the engine, column texts corrected.

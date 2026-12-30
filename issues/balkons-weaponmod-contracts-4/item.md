---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:entities-tests-thrown-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): spear, javelin, knife, flail

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec. Throw with the items (give, look, use). Wear: read the picked-up stack's damage after a hit (spear +1, knife +2). Break: give a spear with one durability left. Flail: distance of the ball to the player after 40 ticks (at most 6 blocks), gone after changing the held slot, none left after a chunk reload. File names are the entities' ids (`spear`, not `wooden_spear`). Done: every outline attribute of these ids has a scenario at its level.

Size: ~140k tokens.
Covers: spear, javelin, knife, flail
Read first: spec Thrown spear entity, Thrown javelin entity, Thrown knife entity, Flail ball entity, Flail ball and chain drawing
Files: planning/mods/balkons_weaponmod.contract_b/spear.json, planning/mods/balkons_weaponmod.contract_b/javelin.json, planning/mods/balkons_weaponmod.contract_b/knife.json, planning/mods/balkons_weaponmod.contract_b/flail.json

## Comments

### 2026-12-30T02:25:55Z · @test-smith

[test-smith] done: Writer B: spear (10 scenarios), knife (12), javelin (14), flail (17) from the Java; every outline attribute covered at its level. Never played in a game.
Files: planning/mods/balkons_weaponmod.contract_b/spear.json, planning/mods/balkons_weaponmod.contract_b/javelin.json, planning/mods/balkons_weaponmod.contract_b/knife.json, planning/mods/balkons_weaponmod.contract_b/flail.json
STATUS: done. TESTS: 53 scenarios, none run (no port yet). E2E: not run, as ordered; no cargo test either. contract/ (writer A) was never opened; two sibling B files were read for step shapes (musket_bullet, and crossbow_bolt for its item header). contract-check unchanged at 221; the same check on a scratch copy of the outline plus these 4 files gives no file-shape problem, only notes that the player's tp z -1.5 is a block's edge. TAKES A SIDE ON A FIX LINE: 'flail: no ball is left after a reload...', '... after its owner leaves the world', '... after its owner dies' (leak fix) and 'flail: two players' balls fly side by side' (shared item state fix; skipped, with harness_second_player_step). The spear's no-stack crash and the chain's camera bug have no scenario. TAKES THE JAVA'S SIDE AGAINST TODAY'S VANILLA: wear breaks only PAST the maximum ('... to exactly 250/125 does not break it', 'flail: ... exactly 250 still flies'); vanilla 26.4.1 breaks at the maximum. MAY FAIL ON THE ENGINE, NOT THE PORT: 'knife: turns 70 degrees of pitch' reads Rotation[1], which the engine may clamp to 90; 'javelin: a click of one tick' relies on use_item 0.05 staying under 3 ticks; the tick-freeze right after a click assumes under about 5 ticks of overrun; the picture limits were never tried. UNTESTED: sounds (no audio), shaft lengths and the chain as such (only that something is drawn, plus the ball's tint), creative wear of the held spear or knife. No scenario depends on the open question about vanilla's spear, except that all of them use balkons_weaponmod:<material>_spear as the id and a plain right-click as the throw. Vanilla 1.2.5 behaviour (damage call, invulnerable ticks) is from knowledge, not read.

## Resolution

### 2026-12-30T02:25:55Z · @conductor

Writer B: spear (10 scenarios), knife (12), javelin (14), flail (17) from the Java; every outline attribute covered at its level. Never played in a game.

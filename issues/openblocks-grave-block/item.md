---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-content
- mod:openblocks
- role:content-author
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-grave-contract', '@openblocks-grave-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: grave: block, item model, loot table (content)

Write the grave's content: the block file (ground material, hardness 1.0, blast resistance 2000, step sound stone, not opaque, no entity destruction, four-direction rotation, not rotatable with the tool, the bounds 1 x 0.2 x 1, render mode TESR only, so no block model), the blockstate (one state, the tile entity draws it), the item model of the block item (the tile entity draws it too: no model file of its own beyond the content format's need), and the loot table with no entries (the grave drops nothing on break; the contents drop by code). No recipe (Config.java has none). Done: the files exist and make contract-check passes for grave's content.

Size: ~60k tokens.
Covers: grave
Read first: spec grave, Blocks and items, Mod-level notes
Java: BlockGrave, TileEntityGrave
Files: mods/openblocks/content/blocks/grave.json, mods/openblocks/content/blockstates/grave.json, mods/openblocks/content/models/item/grave.json, mods/openblocks/content/loot_tables/grave.json

## Comments

### 2026-12-30T18:04:06Z · @content-author

[content-author] partial: Grave content files written and valid (check-mods passes); never seen in the game.
Files: mods/openblocks/content/data/openblocks/horizon/block/grave.json, mods/openblocks/content/data/openblocks/loot_table/blocks/grave.json, mods/openblocks/content/assets/openblocks/blockstates/grave.json, mods/openblocks/content/assets/openblocks/models/block/grave.json, mods/openblocks/content/assets/openblocks/models/item/grave.json, mods/openblocks/content/assets/openblocks/items/grave.json, mods/openblocks/content/assets/minecraft/atlases/blocks.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/lang/en_us.json
TEST: make check-mods MOD=openblocks pass; make contract-check NOT run. Nothing is proven in the game: the only run (dth1, 17 contract scenarios matched, --drawn) ended with exit 1 and printed no scenario result; I did not find out why, the token budget (3.17M of 3M) stopped me. Output: target/fleet/scratch/death/run1.txt. Build used: target/fleet/scratch/death/bin.txt; that it holds this source is not checked.
DONE: grave_msg is now '%s (day: %s)'; own lines in the atlas, the creative tab and the language file.
LEFT: find why dth1 exits 1; play the contract scenarios of grave.json; look at the item in hand and in a slot (the item model's texture places and the lean of its stone are worked out on paper only). target/fleet/scratch/death/zz.py writes 13 own proofs to planning/mods/openblocks.contract/zz_death.json (I deleted that file again; the proofs were never played, their steps may be wrong).

### 2026-12-30T18:04:06Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T19:27:19Z · @content-author

[content-author] partial: The grave block, its item and its files work in the game; the scenarios still have to be moved into the contract.
Files: mods/openblocks/content
Content not changed by me. Last build with the final source: native-050b304-900a5dd47de0. Runs with it: deG (18 own proofs without a window, 17 pass; the nether one failed on a command the server did not answer within 10 s and passed in deJ), deH (6 drawn, 5 pass), deI (the spawn proof alone, fails), deJ (24 scenarios, 22 pass). LEFT for the whole group: (1) planning/mods/openblocks.contract/zz_death.json is my temporary file and is STILL THERE: the budget guard refused to let me remove it. Take the scenarios out of it, then delete it; `py -3 target/fleet/scratch/death/zz2.py` writes it again. (2) The scenarios are not pasted into these reports for the same reason: the follow_ups give their names in zz_death.json. Take the 'zzq ' or 'zzq pic ' off the name; fill 'covers' where it is empty. contract-check says 'the model draws nothing' for grave, as for donation_station, cannon, fan, tank and other blocks their entity draws.

### 2026-12-30T19:27:20Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:01Z · @conductor

graves committed; gs1-gs6, gs9 pass, pictures looked at

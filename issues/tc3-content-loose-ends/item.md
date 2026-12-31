---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: loose ends of the content

Small ends of thaumrust_3's content. Read each item's detail in issues/<name>/item.md when the line below is not enough.
1. The 26 sound subtitles in lang/en_us.json (thaumcraft-3-add-2).
2. hungry_chest and arcane_worktable in minecraft:mineable/axe (add-6). 3. The menu file of the hungry chest (thaumcraft-3-content).
4. tin_nugget, silver_nugget and lead_nugget in the c:nuggets/<metal> tags (tin-6), and delete the unused generated files for them that content-gen-writes names, only if nothing refers to them.
5. asset-map.json: name the archive as "source_archives": ["assets/direwolf20/mods/Thaumcraft.zip"] (thaumcraft-3-asset, asset-2); add ss_world.png and ss_core.png (asset-map-json).
6. Loot tables of the four mobs as the contracts give them, if missing (thaumcraft-3-drops).
Files: only those under mods/thaumrust_3/content/ and mods/thaumrust_3/asset-map.json that these lines need. Done: each line is true, `make check-mods MOD=thaumrust_3` passes. Report what was already in place.

## Comments

### 2026-12-28T06:30:59Z · @content-author

[content-author] partial: Lines 1-5 are true and check-mods passes. Line 6: three of the four mob loot tables were already there; the wisp has none, because its drop depends on the wisp's aspect and needs native code, not another content pass.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/content/data/minecraft/tags/block/mineable/axe.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/menu/hungry_chest.json, mods/thaumrust_3/content/assets/thaumrust_3/items/tin_nugget.json (deleted), mods/thaumrust_3/content/assets/thaumrust_3/items/silver_nugget.json (deleted), mods/thaumrust_3/content/assets/thaumrust_3/items/lead_nugget.json (deleted), mods/thaumrust_3/content/assets/thaumrust_3/models/item/tin_nugget.json (deleted), mods/thaumrust_3/content/assets/thaumrust_3/models/item/silver_nugget.json (deleted), mods/thaumrust_3/content/assets/thaumrust_3/models/item/lead_nugget.json (deleted)
STATUS: partial. COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys +26 -3, menu files 1. CHECK: make check-mods MOD=thaumrust_3 pass. contract-check OWNER=content-author does NOT pass: 91 problems left, down from 367 (content-gen and the archive key both ran in between), mostly blocks and items not ported yet; none names a nugget, the hungry chest, the worktable or the bore.
1. Subtitles: 26 added, texts as suggested in thaumcraft-3-add-2 (written from event names; nobody listened to the sounds).
2. mineable/axe: hungry_chest and arcane_worktable added, and also arcane_bore and arcane_bore_base, which add-6 asked to check: BlockWoodenDevice:19 passes agi.d, the same class and material as arcane_bellows, already in the tag.
3. Menu: slots 27; data_slots defaults to 0 in the engine, so it is left out. Not opened in game.
4. Nuggets: already in place, no tag file added. rustpower_2 tags its tin and silver nuggets, thermal_expansion its lead nugget, and thaumrust_3 has no nugget items of its own. The items/ and models/item/ files and 3 lang keys were deleted: only src mentions of other ids (rustpower_2:, thermal_expansion:, crucible recipe ids, #thaumrust_3:*_nuggets tags) remain. The deletion was made after the last content-gen run; the next content-gen run is expected to write them again (issue content-gen-writes). The three nugget textures and their asset-map slices were left: the issue does not name them.
5. asset-map: source_jar replaced by source_archives. ss_world.png and ss_core.png needed no entries of their own: they were already the sheets of the slices, and with the archive named the 'no ... in the archives' problems are gone.
6. Loot tables: angry_zombie, giant_angry_zombie and firebat were already in place and match the numbers in the ticket. Wisp: MISSING, see follow_up.
make content-gen MOD=thaumrust_3 was run once as the brief asks, before the edits; it may have written mechanical files for other blocks and items, which are not listed in files because I did not see which.

### 2026-12-28T06:32:10Z · @content-author

[content-author] blocked: Lines 1-5 are true and check-mods passes. Line 6 holds for three of the four mobs; the wisp's drop needs its native entity code (open tickets thaumcraft-3-wisp and thaumcraft-3-wisp-3), so no further content pass can finish it.
STATUS: blocked (wisp only). COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 0: this pass changed no mod files, it verified the earlier pass's work. CHECK: make check-mods MOD=thaumrust_3 pass. make contract-check OWNER=content-author FAILS with 91 problems. I saw the first 40: 38 are blocks in the contract but not yet in the port, plus the multiblock 'Node Magnet' 'build' problem and a sounds scenario with no expect step; the other 51 I did not view. make content-gen was NOT run this time, on purpose: issue content-gen-writes says it recreates the nugget files this ticket deletes.
In place: 1. 26 subtitle keys. 2. hungry_chest and arcane_worktable in mineable/axe. 3. menu/hungry_chest.json, 27 slots, not opened in game. 4. The six generated nugget files and their lang keys are gone; the c:nuggets tags were not re-checked this pass (the first report says rustpower_2 and thermal_expansion supply them). 5. source_archives names assets/direwolf20/mods/Thaumcraft.zip; ss_world.png is a slice sheet; ss_core.png was not separately re-checked. 6. Loot tables angry_zombie, giant_angry_zombie and firebat exist and match the rolls in thaumcraft-3-drops; that a summoned firebat drops nothing is not in the table, and I did not check whether native code handles it.
MISSING: wisp loot table: the essence must carry the living wisp's aspect. Suggest closing this bead and leaving the drop to thaumcraft-3-wisp, whose text already includes it. No new follow_up is filed because it is already tracked.

## Resolution

### 2026-12-28T06:32:18Z · @conductor

Lines 1-5 done; line 6 done for three mobs, the wisp's drop is in the ticket ent-wisp.

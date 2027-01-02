---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- role:test-smith
- ticket
- mod:thaumrust_3
closed: 2026-12-29
closed_by: conductor
---

# thaumcraft_3: step 7 recheck: the finished mod against the original

# thaumcraft_3: step 7 recheck: the finished mod against the original

An independent recheck of the finished port (it was thaumcraft_3 until today and is now thaumrust_3). Read only; change nothing. You have not written any of it. Every finding with file:line and the Java it differs from, graded must-fix or minor.
1. New since the last review: `hooks/src/glue/entities/attribute_rows.rs`, and what tc3-fix-rows changed in `golems/body.rs`, `golems/mod.rs` (hurt) and `mobs/zombies.rs`. Is any armour, damage, health or size now counted twice or lost (guardian with Iron Plating
   and Visor; angry zombie 5 armour; giant's damage 8 calm, with and without a weapon, angry)? Compare with EntityGolemWarrior, EntityBrainyZombie, EntityGiantBrainyZombie.
2. The rename: does anything still look for a thing by the old id (saved data keys, packet names, command words, loot tables, tags, translation keys, texture paths, sound ids, the structure files)? `thaumcraft_3` may stand only in rekkit-release.json.
3. A sample of the whole: pick 12 blocks or items and 6 systems at random (say which), and check code, content and asset-map.json of each against its contract and the Java method that decides it. Prefer ones that have few scenarios.
4. Hazards: every hook guards its own namespace; no unwrap/expect/panic, no index without a check on a path a world or player can reach; nothing that grows without a limit (maps keyed by player, entity or position are emptied).
Games are running on this computer: no `cargo` builds or tests, no games.

Acceptance
- [ ] 1 to 4 answered in the report, ending with VERDICT pass or VERDICT fix-first and the list.

owns: nothing (read only)

## Comments

### 2026-12-29T19:42:15Z · @test-smith

[test-smith] done: VERDICT fix-first: one must-fix. On Hard, naturally spawned angry zombies and giants can get the modern game's leader health (2 to 5 times) and call copies of themselves. Armour, damage and size are counted once, the rename is clean, and the 12 things and 6 systems sampled match the Java. By reading only: no cargo, dry run or game.
STATUS: done (read only; nothing in the mod, the contracts or the engine was changed)
TESTS: 0 added, none run
E2E: dry-run not run
NOT RUN: the brief's closing checks (cargo test, make e2e-gen, make e2e-mod DRY_RUN=1). The ticket forbids cargo and games while games run, e2e-gen would write a file on a read-only ticket, and I did not try the dry run. Everything below is from reading code; nothing was played.

1. ARMOUR, DAMAGE, HEALTH, SIZE
- Guardian: right. Row 8 (attribute_rows.rs:74); GolemState::armor (src/golems/state.rs:522) gives 8, 9 with Visor, 12 with Plating, 13 with both, max 20 = EntityGolemWarrior#aW:135-150. set_attributes (golems/body.rs:153) writes that as the BASE, so it replaces the row and is not added to it. golems::hurt (body.rs:767) no longer corrects damage: it ends the pause and refuses cactus only (EntityGolemBase:275). Counted once.
- Guardian's health 40, 50 with Top Hat (#aT:153); damage 4, 6 with the strength core (#getAttackStrength:168). The blow passes its own number to hurt(). On load the engine reads the saved attributes before it clamps Health (horizon-client/src/entity_nbt.rs, after read_attribute_modifiers), so Top Hat health is not lost.
- Angry zombie: health 25, damage 6, armour 5 (vanilla 2 + 3, EntityBrainyZombie#aW:38), speed 0.23 x 1.25 = 0.2875 (#bB:16), range 24. The row has only its own 5, so worn armour is added by the engine alone; I did not read that engine code myself, the tc3-fix-rows report did.
- Giant's damage (EntityGiantBrainyZombie#c:40): calm 8; calm with a weapon of 4: base 8 + its 4 = 12; angry 13; angry with that weapon 13 + 4x2 = 21 (base 17 + 4). giant_base (zombies.rs:108) takes off what the weapon's modifier adds again. Right.
- Giant's size: entity type 1.32 x 3.96 calm, 5.76 tall when angry, by entity_size only; no scale attribute. Right.
- NOT right: the health of naturally spawned zombies on Hard, see F1.

2. THE RENAME: clean. In the mod, thaumcraft_3 stands only in rekkit-release.json:6 (hooks/target build leftovers apart). No file name, data folder, asset folder or binary file under content/ has it; the attachments, commands, loot tables, tags and sprites I met use thaumrust_3. Outside the mod it is in scripts/pack_hpack.py:147, scripts/rename_mod.py:65, planning/mod-names.json:58 and planning/classic-bug-policy.md:79 (these map or name the old id) and in issue texts. I did not check whether a test world saved under the old id still loads.

3. THE SAMPLE. Not drawn at random: I chose from the contracts with few scenarios.
12 things, no difference found between contract, content, Java and asset-map.json (sheet and index; I did not look at the pictures): cinnabar_ore, obsidian_tile (hardness 35, resistance 999: BlockCosmeticSolid:26-34), golem_bowtie, thaumometer, amber, zombie_brain, quicksilver_drop, knowledge_fragment, native_tin_cluster, magic_tallow, mirrored_glass, flux_filter. Not compared with a Java line: the recipes of obsidian_tile, amber blocks and knowledge_fragment, the tin cluster's smelting, the aspects of zombie_brain.
6 systems, no difference found in what I read: biome_info (all 23 vanilla rows, CommonProxy:299-322); smelting_bonus (the roll and the bonus table: TileArcaneFurnace#ejectItem:212, Config:614-629); chunk_regeneration (WorldTicker:40-70, EventHandler:176: 10 chunks a tick, the chunk's seed); magical_flower_patches (cinderpearl: 18 tries, 1 chunk in 30, sand or grass below); ore veins (cinnabar and amber 15 tries each, under y 51 and 5 to 29 under the surface; infused stone 8 tries under y 60); config (names and defaults, Config:390-455; the two backup options are left out, as the spec says).

4. HAZARDS
- Namespace: the block, item and entity hooks whose body I read check their own kind or id first. I read the dispatch in lib.rs up to client_setup, but did not open owner_rules, villager::met, potential_spawns, note_block_play and most of the client and drawing hooks. research_table_bonus notes every entity that jumps, on purpose, and forgets it after a tick, or 20 if it is gone.
- Panics: a scan found 5 .expect() outside tests (src/thaumonomicon_pages.rs:59, src/golems/state.rs:680, src/research/book.rs:130 and :214, src/research/mod.rs:27). By their messages four rest on tables and files that tests check, and the fifth writes plain values. No unwrap, panic! or unreachable!. The scan listed 333 lines with a variable index; I read the code around about 25 that a player or world can reach and all are bounded (slot lists are resized first). The rest I skimmed or filtered out by their shape.
- Growth: I listed where about 40 shared maps are filled and emptied, and read the code of the doubtful ones. Those are emptied on leave, tick or server stop or have a cap, except F2 and F3.

FINDINGS
F1 MUST-FIX. mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs:283-293 (finalize). It returns false for every spawn that is not a flux event, so the engine's modern zombie finish runs on angry zombies and giants (horizon/crates/horizon-client/src/mobs/finalize.rs:2025-2074, zombie_attributes:1133). On Hard up to 5% become 'leaders' with 2 to 5 times the health (25 -> 50..125, 60 -> 120..300), where the Java says always 25 and 60 (EntityBrainyZombie#aT:34, EntityGiantBrainyZombie#aT:51). Each also gets up to 10% chance (a leader 50 to 85%) per landed hit on Hard to call a copy of itself (mobs/undead.rs:36, game/mobs/zombie_reinforcements.rs:32, which spawns the caller's own kind): a hit giant can call another giant. Their follow range of 24 is randomly changed too, on any difficulty. 1.4.7 has no leaders or reinforcements: that is from my knowledge of vanilla, as its zombie class is not in our decompiled folder. I found no mention in the contracts or the spec. Read, not played. Gear and door breaking from the same step are to stay.
F2 MINOR. zombies.rs:80 and mobs/firebat.rs:151 (HITS). An entry goes at the mob's next tick, when an entity with that id joins, or at a firebat's drops. A mob hit and gone before its next tick leaves its entry behind, over server stops too: neither has a line in entity_leave_level (lib.rs, beside golems::left at :437) or server_stopped, while the wisp has wisp::gone. A few bytes each, no wrong behaviour.
F3 MINOR. glue/config.rs:45. Each option change by command leaks a Config, never freed. Some hundred bytes each, stated in the comment there. No action needed.

UNTESTED: natural spawns of both zombies on Hard (F1) have no scenario or unit test that I found.

VERDICT fix-first
- F1 (must-fix). F2 and F3 can wait.

## Resolution

### 2026-12-29T19:42:15Z · @conductor

VERDICT fix-first: one must-fix. On Hard, naturally spawned angry zombies and giants can get the modern game's leader health (2 to 5 times) and call copies of themselves. Armour, damage and size are c

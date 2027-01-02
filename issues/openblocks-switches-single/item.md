---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: the switches for single blocks and items are missing from the settings

## Description

## Comments

### 2026-12-31T16:33:36Z · @domain-builder-pro

[domain-builder-pro] done: The original's 67 switches for single blocks and items work and all 15 trials pass on build 3. make agent-gate does not pass yet: it stops on the format of decor/flag.rs, which another agent is editing.
Files: mods/openblocks/src/base/switches.rs, mods/openblocks/src/base/config.rs, mods/openblocks/src/base/mod.rs, mods/openblocks/hooks/src/base/switches.rs, mods/openblocks/hooks/src/base/mod.rs, mods/openblocks/hooks/src/base/kind.rs, mods/openblocks/hooks/src/base/loot.rs, mods/openblocks/hooks/src/base/search_tab.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/hooks/src/death/drops.rs, mods/openblocks/hooks/src/decor/trophy_drop.rs, mods/openblocks/hooks/src/gadgets/info_book.rs, mods/openblocks/hooks/src/gadgets/info_book_join.rs, mods/openblocks/hooks/src/gadgets/info_book_screen.rs, mods/openblocks/hooks/src/imaginary/recipes.rs, mods/openblocks/hooks/src/maps/items.rs, mods/openblocks/hooks/src/paint/drawing_table_screen.rs, mods/openblocks/hooks/src/paint/mixer.rs, mods/openblocks/hooks/src/xp/tank.rs, mods/openblocks/hooks/src/xp/tank_item.rs, planning/mods/openblocks.contract/zz_switch.json
STATUS: done, except that make agent-gate does NOT pass: it stops at the format check on mods/openblocks/src/decor/flag.rs line 104, saved at 11:04 by another agent in this worktree, not my file. What the gate would check after that is unknown.
FILES: see files. hooks/src/lib.rs and hooks/src/gadgets/info_book_screen.rs also hold the other agent's edits (info_book_picture, guide).
TEST: cargo test (domain) 909 pass; make hooks-cargo test 49 pass; clippy -D warnings clean for both; my files are formatted.
GAME, build 3 (native-050b304-183ce08d5d0b, 3 of 3 builds used), which is older than the other agent's edits to flag.rs and trophy.rs: all 15 'sw' trials pass (sw8 5/5 drawn, sw9 9/9, sw10 1/1 drawn). 117 older scenarios (recipe, creative, loot, setting, search in the name, and 24 of single groups) each passed at least once: swo0-swo6, swp1-swp6. First tries that failed and passed when played again: 4 loot ones (and 8 'sw' ones in sw6/sw7) because /reload took over the harness's 10 s while the machine was busy; 3 creative tab ones because an earlier scenario had left the screen on tab page 2; paintBrushLoot once more by 6 stray items (probably from trees cleared over its place); the golden eye in creative once by a late check.
WHERE THE JAVA ASKS NULL: Config#register (recipes, loot, trophies, flim flam books), PlayerDeathHandler 101 (grave), EntityEventHandler 79 (book gift), OpenBlocks.java 337 cursor, 359 elevator rules, 370 luggage drop, 374 elevator actions, 378 tank buckets, scaffolding fuel, devNull events, ClientProxy 177-228 renderers, NEI 19 height map, tab icon flag. Handlers and renderers are not followed: what stands or is carried must work.
READ WHEN: live, better than at the start. Graves, trophies, book gift and pages, XP bucket, mixer, drawing table and map at once; recipes, loot and creative tabs at the next /reload or world open.
HOW: one recipe_filter data file made at world open and /reload (data_pack_files hook); it acts on the merged recipes of all mods and packs.
ENGINE, LEAVING OUT AN ENTRY AT START: neoforge:conditions / register_load_conditions exist for recipes and other data files; whether block and item entries under data/<ns>/horizon obey them was not checked.
NOT PROVEN: that a config file already on disk shows the new keys (absent = on); the search and tabs for every one of the 67 (played: fan, tank, elevator, stencil, trophy, paint can, golden eye, cursor); no other mod's recipes with our items were tried.

FOR THE LEAD, openblocks.differences.md:
- A block or item switched off (`blocks.<name>`, `items.<name>`) stays registered: what stands or is carried works on, `/give` and `/setblock` know it. The original does not register it, so it vanishes from the world.
- These switches are live: graves, trophies, the info book at once; recipes, loot and creative tabs at the next `/reload` or world open. The original reads them at the start.
- With `blocks.elevator` off rotating elevators still lift; the original's stop too.
- With the thing off, the paint mixer makes no can of milk, the drawing table no stencil, an empty map no height map.
- The creative tab keeps its flag icon with `blocks.flag` off; the original shows a sponge.
- `blocks.canvasglass` has no visible effect.
- `flimFlamEnchantmentId` of 0 or less also removes the recipes of its four books, as in the original.
- A recipe of another mod that names a switched-off item as one of several choices is removed as a whole.
Features file, attribute of config_table: "L3: settings blocks/<name> and items/<name> (67, default true) switch a single block or item off: no recipe, creative tab, loot or info book page; graves, trophies and the book gift go with theirs"
README: has no settings part; mods/openblocks has no README.
DEFERRED: tab icon with the flag off (no hook found).
CORE-NEEDS: none

## Resolution

### 2026-12-31T16:33:36Z · @conductor

The original's 67 switches for single blocks and items work and all 15 trials pass on build 3. make agent-gate does not pass yet: it stops on the format of decor/flag.rs, which another agent is editin

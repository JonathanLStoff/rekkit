---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-prank-names
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luck-rolls', '@openblocks-enchantment-data', '@openblocks-lore-generator']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Pranks on names, lore and looks: epic-lore, living-rename, sheep-dye

src/enchant/pranks/names.rs (pure): epic-lore, the slots shuffled over the four armour pieces and the held item; the first holding a stack gets the SillyLore list from LoreGenerator.generateLore(player name, kind) (the gadgets group's function: call it, do not write it); kind from the item (helmet, chestplate, leggings, boots, pickaxe, shears, axe, shovel, block, bucket, else gizmo); lines wrapped at 30 characters (a word joins while the line is at most 30; a longer word is its own line); a rerun replaces the list; false when all five slots are empty. living-rename: living non-player mobs within 20 blocks each side, shuffled; the first without a custom name gets LoreGenerator.generateName() cut to 64 characters; true at the first rename, false when none. sheep-dye: sheep within 20 blocks each side, one at random gets (its colour + random 0 to 14) mod 16; false when none. hooks/src/enchant/pranks/names.rs: the lore in the stack's lore component (find the engine's lore write with make hook-find); the tooltip (item_tooltip, listen) for sillyLoreDisplay 0 (hidden), 1 (default: the hidden line openblocks.misc.hidden_lore unless Alt is held, key codes 56 or 184) and 2 (always), green italic; the custom name (entity_set_custom_name); the fleece colour (entity_merge_nbt, the Color byte).  The prank's pure part is in its src file, its engine calls in its hooks file; the key, cost, weight, luck range, safe and silent flags are in src/enchant/choice.rs (enchant-luck-rolls): do not change them. The module lines of the enchant group's files are declared by the scaffold, not listed here. Done: cargo test passes for names.rs (wrap at 30, cut at 64, the modulo 16, the three tooltip levels, the rename order); hook tests for the lore write and the sheep colour pass; the level-3 scenarios of the three pranks pass.

Size: ~110k tokens.
Covers: flim_flam_epic_lore, flim_flam_living_rename, flim_flam_sheep_dye
Read first: spec Prank: epic-lore (LoreFlimFlam), Prank: living-rename (RenameFlimFlam), Prank: sheep-dye (SheepDyeFlimFlam)
Java: LoreFlimFlam, RenameFlimFlam, SheepDyeFlimFlam, LoreFlimFlam.DisplayHandler
Files: mods/openblocks/src/enchant/pranks/names.rs, mods/openblocks/hooks/src/enchant/pranks/names.rs

## Comments

### 2026-12-31T02:00:38Z · @domain-builder

[domain-builder] partial: Code of epic-lore with its tooltip, living-rename, sheep-dye is written and built; its scenarios are being played, none seen to pass yet.
Files: mods/openblocks/src/enchant/pranks/names.rs, mods/openblocks/hooks/src/enchant/pranks/names.rs, planning/mods/openblocks.contract/zz_pranks.json, mods/openblocks/hooks/src/lib.rs
STATUS: partial. TEST: cargo test (domain, enchant: 74 passed), hooks-cargo test (34 passed, 1 ignored). Build native-050b304-a4a3d933fc6f holds the source. Run pr1 (undrawn trial scenarios) was still going when this was written: no result is claimed. DEFERRED: game proof. CORE-NEEDS: none.

### 2026-12-31T02:08:28Z · @domain-builder

[domain-builder] done: epic-lore with its tooltip, living-rename and sheep-dye work and are proven in the game
Files: mods/openblocks/src/enchant/pranks/names.rs, mods/openblocks/hooks/src/enchant/pranks/names.rs, planning/mods/openblocks.contract/zz_pranks.json, mods/openblocks/hooks/src/lib.rs
STATUS: done. TEST: cargo test domain 823 passed; hooks-cargo test 34 passed, 1 ignored; clippy names nothing in the pranks; game build native-050b304-8c9e089c8b35. Trial scenarios are in zz_pranks.json. PLAYED: epic-lore pr3 (held item, four worn pieces, empty slots, line length, replaced, other data kept, new login, chest, eraser); tooltip pr6 (hint, Alt, settings 0, 1 and 2, real lore; pictures looked at); living-rename and sheep-dye pr3; by bad luck pr4. FIXED while playing: a sheep dyed its own colour counted as failed. The tooltip of ticket openblocks-lore-generator-2 is done here. NOT PROVEN in the game: the player's name inside a history (unit tests only); right Alt. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-31T02:08:28Z · @conductor

epic-lore with its tooltip, living-rename and sheep-dye work and are proven in the game

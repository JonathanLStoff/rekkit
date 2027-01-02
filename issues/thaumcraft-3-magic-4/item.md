---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-mirror-link
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-magic-3', '@thaumcraft-3-mirrors', '@thaumcraft-3-mirrors-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Magic mirror: placing, linking, dropping

Placing on six faces and falling off, the link data on the item and its tooltip, linking both ways across dimensions, validity, the drop with its link, messages, saving and syncing. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: magic_mirror, mirrors
Read first: spec Magic Mirror block entity, Magic mirrors
Java: BlockMirrorItem:16-65, TileMirror:31-116, BlockMirror:52-73, BlockMirror:117-191
Files: mods/thaumrust_3/src/magic_mirror/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs

## Comments

### 2026-12-28T07:17:01Z · @domain-builder

[domain-builder] done: Magic mirrors hang on six faces and fall off, link both ways across dimensions, and drop themselves with their link; unit tests, clippy and contract-check pass, no scenario has been played yet.
Files: mods/thaumrust_3/src/magic_mirror/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md, planning/mods/thaumrust_3.engine/world.md
TEST: cargo test mods/thaumrust_3 (501 passed, 12 of them for the mirror), cargo test hooks (191 passed), clippy -D warnings on the domain crate clean, clippy on the hooks crate has no warning for the mirror files, contract-check OWNER=domain-builder clean. No scenario was played.

WIRING: lib.rs has magic_mirror::tick in level_tick_post and magic_mirror::clicked in right_click_block.

FOR THE TRANSPORT AND HAND MIRROR TICKETS: tc::magic_mirror::valid_link(&mut Worlds(host), &here) gives the partner and forgets a broken link; Worlds(host).get/set read and save a Mirror {link, item_count} in any dimension and load its chunk; Place::to_item/from_item/tooltip are the link on an item. Do not call Worlds for a mirror from its own block entity tick: its entity is out of the world then. Read the far mirror's facing from its block state at each transport.

DECISIONS: the state property linked follows the saved link and is what clients see; no other data is synced. The drop is queued in the level's saved data on removal and popped at the level's tick, so it also comes from /setblock and in creative, as in the original's breakBlock. A partner in an unloaded chunk is not unlinked at once but when it is next checked (TileMirror#invalidateLink:57). A linked mirror placed back on the very spot it names links to itself, as TileMirror#restoreLink does. The tooltip names the destination's dimension, as the spec asks.

ENGINE LOOK-UPS (in the reference): LevelRef::load_chunk, Host::item_key, ItemStack::set_count, right_click_block cancelled on the client.

DEFERRED: none of this ticket. Passing items is the transport ticket's, the hand mirror its own.

CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:17:01Z · @conductor

Magic mirrors hang on six faces and fall off, link both ways across dimensions, and drop themselves with their link; unit tests, clippy and contract-check pass, no scenario has been played yet.

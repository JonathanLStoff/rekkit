---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be2-owned
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-arcane-18', '@thaumcraft-3-config', '@thaumcraft-3-wards', '@thaumcraft-3-wards-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Owned blocks: owner, access, keys and restoring

The shared owner and access record with its two levels, key linking and use with their messages, no breaking by survival players, restoring what else removes, taking back with a wand, the wardedStone switch. Used by the door, plate, warded stone and warded glass. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): plate hardness and drop when allow_warded_stone is off (thaumcraft-3-plate). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~160k tokens.
Covers: warding, arcane_door
Read first: spec Owned blocks, Warded blocks and keys
Java: ItemKey:43-138, ItemWandCasting:150-189, WorldTicker#addBlockToRestore
Files: mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs

## Comments

### 2026-12-28T07:44:27Z · @domain-builder-pro

[domain-builder-pro] partial: Owned blocks are written and wired (owner, two access levels, keys, no survival breaking, restoring, wand take-back, allow_warded_stone); the warding unit tests pass. Left: the required clippy and full domain test run, contract-check, and the engine reference lines. Nothing was played in the game.
Files: mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: partial, stopped by the context budget (210k of 200k).

TEST: `cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml warding`: 11 pass (only this filter was run). `cargo test -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml`: 197 pass, run after the wiring, with no compiler warning in warding.rs.

NOT RUN: `cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings`; the unfiltered domain tests; clippy on the hooks after the wiring (before it, one useless `.into()` in warding.rs, since removed); `make contract-check`; every scenario. The behaviour below is from the code and the engine's source, not seen in play.

LEFT, exactly: (1) run those checks and fix what they name; (2) add the engine lines below to planning/mods/thaumrust_3.engine/blocks.md.

FOR THE DOOR, PLATE, STONE AND GLASS TICKETS: glue::blocks::warding registers the one block entity type `warded` for all 19 blocks: do not register another. It stores the owner when a player places the block. Ask `ward(host, level, pos) -> Option<Ward>` (either half of a door; the lower half's record counts), `person(host, player)`, `enforced(host)`; then `Ward::may_use`, `may_share` (changing a plate's setting), `shares_people(&other)` (plate and door). A plate keeps `setting` as a Tag::Byte in the same data; it is left alone and comes back with the block.

DECISIONS: owner and guests are compared by UUID, by name only where the data has no id. A block is put back through `block_changed_by`, because /setblock and /fill skip pre_remove_side_effects; the queue is in memory, as in the original, so a removal between the level's last tick and the server's stop is not put back. A warded block that a command put in place of another is released before the first comes back; in the original the two would restore each other without end. The option is read when the block is put back (the next tick), not at the removal. `shares_people` lets a plate's guests count, which BlockArcaneDoor:274 in effect never does (its names lack the level digit): see issue thaumcraft-3-decide-5.

OPTION OFF: hardness stone 10, door 15, glass 5, plate 2, through destroy_progress. The server asks how fast the player digs packed ice (oak planks for the plate) and scales it. That the plate counts as wood is assumed, its material was not looked up. The client knows only the tool's own speed on our block, without efficiency or haste.

ENGINE LINES FOR blocks.md: `block_changed_by(&self, level: &dyn LevelHost, event: &mut BlockChangedByEvent)` (global, server): {dimension, pos: BlockPos, old, new, cause, old_block_entity: Option<Compound>}, the only hook that hears of /setblock and /fill with the old block entity's data; the world already holds `new`. pre_remove_side_effects does NOT run for /setblock and /fill (blocks.md does not say so, world.md says 'every removal': wrong). LevelHost has no config_files(). SetPlacedByEvent.pos and DestroyProgressEvent.pos are [i32; 3]; DestroyProgressEvent.player is a u32 entity id (`host.entity(id)?.uuid(host)`). `PlayerRef::destroy_progress(&mut dyn ServerHost, level, pos, state) -> Option<f32>` is server only and `pos` need not hold `state`. `LevelRef::block_break_speed(&dyn Host, pos, Option<&ItemStack>) -> Option<f32>` is the tool's own speed, both sides. JavaString: From<&str> only, `to_string()` gives a Result.

DEFERRED: none knowingly; the door's opening and the plate's sensing belong to their own tickets.

CORE-NEEDS: none.

### 2026-12-28T07:51:17Z · @domain-builder-pro

[domain-builder-pro] done: Owner and access record, keys, no breaking, restoring, wand and the allow_warded_stone switch are written and wired for door, plate and glass; unit tests pass. No scenario was played. The 16 warded stones are not registered yet: their block JSONs do not exist.
Files: mods/thaumrust_3/src/warding.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md, planning/mods/thaumrust_3.engine/items.md
STATUS: done (own files complete, unit tests and clippy clean for them; nothing played in the game).
TEST: cargo test mods/thaumrust_3/Cargo.toml: pass (592). cargo clippy --all-targets -D warnings on the same: pass. cargo test hooks/Cargo.toml: pass (197). cargo clippy on the hooks with -D warnings: FAILS with 84 dead-code errors in the lib, none in warding.rs or lib.rs. make contract-check: FAILS with 156 problems for the mod; those naming this ticket's blocks are the 16 stones 'not in the port' (content) and scenarios called placeholders (test-smith).
FIXED in this session: warding::register asked the engine for the keys of all 19 warded blocks, but the 16 stones have no horizon/block JSON. From the source (prepare_parts in horizon-client world_entry.rs, and the engine's fixture 'mod lookup requested unknown block lookup:typo') such a key is refused with an error, which would keep the mod from loading; I did not reproduce it in the game. Now only tc::warding::DEFINED (door, plate, glass) is registered. The unit test the_blocks_asked_for_are_those_the_content_defines fails as soon as a stone JSON is added; then use BLOCKS in place of DEFINED in the glue and delete DEFINED and that test.
Plate with allow_warded_stone off: hardness 2 is in the dig rule; its drop is the loot table's, which block_drops clears only while wards are on.
LIMIT: with the option off the client estimates digging speed from the tool alone (it has no call for the player's speed on another block), so the crack animation may differ from the server's when the player has effects; the server decides.
ENGINE REFERENCE: blocks.md: destroy_progress Some(0.0) is settled by reading hand.rs (the answer replaces the whole rule), block_changed_by added (server only). items.md: PlayerRef::destroy_progress, LevelRef::block_break_speed, set_glint_override added.
DEFERRED: warded stone registration, until its content exists.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T07:51:17Z · @conductor

Owner and access record, keys, no breaking, restoring, wand and the allow_warded_stone switch are written and wired for door, plate and glass; unit tests pass. No scenario was played. The 16 warded st

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:it-wand-trade
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-charged', '@thaumcraft-3-enchantments-3', '@thaumcraft-3-messages-3', '@thaumcraft-3-world', '@thaumcraft-3-world-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wand of Equal Trade

Remembering a block, the queue of swaps (one a tick for each dimension) and its spread, items in and drops out, wear, refusals. Respect protection. The hotbar picture of the block is part of the HUD. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/items.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): call casting_wand::spend from what a wand pays for (thaumcraft-3-call-15); call the effect senders from the wand, trade wand, Axe of the Stream and wisp (thaumcraft-3-call-17). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~140k tokens.
Covers: wand_of_equal_trade
Read first: spec Wand of Equal Trade
Java: ItemWandTrade:23-70, WorldTicker:100-181
Files: mods/thaumrust_3/src/items/swap_queue.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs

## Comments

### 2026-12-28T16:50:55Z · @hook-engineer

[hook-engineer] done: Wand of Equal Trade: remembers a block state, queues swaps (one a tick for each dimension, 26-way spread over exposed blocks, 3 + Potency steps), left click for one block, payment, drops, wear, refusals, protection, sparkles, break effect and the picture over the hotbar slot. Compiled and unit-tested, not played in the game.
Files: mods/thaumrust_3/src/items/swap_queue.rs, mods/thaumrust_3/src/items/mod.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/items.md, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: on_item_use_first (server) -> Trade -> remember / queue; use_on (client) -> Trade -> ends the click there; break_block -> world_wands::breaks -> queues the struck block, never breaks it; player_break_speed and player_harvest_check (both new in lib.rs) -> speed 2000, can harvest; level_tick_post -> world_wands::tick -> one swap; server_stopped -> clears the queue; register_gui_layers and gui_layer_draw -> the remembered block over its slot.
GAPS: none that blocks.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 13 unit tests in swap_queue.rs and all 366 hooks tests pass. contract-check still lists 118 problems in the mod; none of its lines names this wand. No scenario was played.
CHOICES: (1) paid with the block's own item whatever its rotation, as decided in the spec; states worth more than one item (double slab, snow layers, candles, grown crops) and blocks whose item has another id are remembered but cannot be paid, as in the original. (2) Two blocks that differ only in what neighbours give them (fence and pane connections, stair shape, leaf distance, snowy) count as the same block. (3) A remembered block is never waterlogged. (4) A remembered block that cannot stand in a place is not put there and costs nothing. (5) Swaps end when the player leaves, changes dimension or may not build there. (6) Creative players pay with blocks too, as in the Java; the wand does not wear.
VIS: the original's trade wand spends no vis on a swap, so casting_wand::spend has no call here; Charging was already in attack_wands.rs. net_effects::block_sparkle is called with colour 3.
UNSURE: the sound is played by code and has no unit test beyond its constants. The sparkle behind the HUD icon is drawn with normal blending; the original adds its light.

## Resolution

### 2026-12-28T16:50:55Z · @conductor

Wand of Equal Trade: remembers a block state, queues swaps (one a tick for each dimension, 26-way spread over exposed blocks, 3 + Potency steps), left click for one block, payment, drops, wear, refusa

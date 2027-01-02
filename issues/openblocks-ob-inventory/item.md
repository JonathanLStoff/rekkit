---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-command
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-dead-players', '@openblocks-shared-content']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: /ob_inventory command

src/death/command.rs (pure, unit-tested): parse store (exactly 2 words), restore (exactly 3) and spawn (2 to 4 words, the sub-command word counted); the usage text and the lang keys of the replies (openblocks.misc.stored_inventory, cant_store, restored_inventory, cant_restore_player, cant_restore_inventory, invalid_sub_inventory, invalid_index, empty_slot); restore's slot rule: each restored stack goes into its slot, the stack that was there moves to the player's first free main slot, or drops at the player's feet when none is free (nothing overwritten, nothing lost); spawn's index: only that slot, else every stack of the target; tab completion (sub-commands, player names, store files, sub-inventory keys). hooks/src/death/command.rs: register_commands (name ob_inventory, no aliases, permission level 4, the usage text), run_mod_command (store writes a command file through the store module; restore reads and writes the player's slots with player_inventory_slots and player_set_inventory_slot; spawn drops each stack at the sender's block with drop_at), the replies to the sender (Game::native_chat), player_command and console_command for the sender. Done: unit tests for the argument counts, the restore slot rule (none lost, none doubled) and the spawn index pass; the level 3 scenario for restore with a displaced stack passes.

Size: ~90k tokens.
Covers: inventory_command
Read first: spec `/ob_inventory` (`CommandInventory`)
Java: CommandInventory
Files: mods/openblocks/src/death/command.rs, mods/openblocks/hooks/src/death/command.rs

## Comments

### 2026-12-30T18:04:19Z · @domain-builder

[domain-builder] partial: /ob_inventory store, restore and spawn: written, unit tests of the giving back pass, never run in the game.
Files: mods/openblocks/src/death/command.rs, mods/openblocks/hooks/src/death/command.rs, mods/openblocks/hooks/src/lib.rs
TEST: unit tests pass (each stack to its slot, displaced stacks to a free slot, no room, a slot that refuses, a slot named twice); make contract-check NOT run. The only game run (dth1) did not cover the command and ended with exit 1.
DIFFERENCES: restore moves what the player carries by now to a free slot or to the feet and leaves slots alone that are empty in the file (the original overwrote both); a dead player is refused; stacks of a grave file go to slots 0-35 only; only the ids of files are completed, not the names of the parts; a stack of an item that is gone is skipped with a log line.
LEFT: play it. A file id holds the time, so a scenario has to take it by completion: open the chat, ctl type, up, tab, enter (drafted in target/fleet/scratch/death/zz.py, not played).

### 2026-12-30T19:27:32Z · @domain-builder

[domain-builder] partial: /ob_inventory store and restore work with a name completed in the chat; spawn is not fully proven.
Files: mods/openblocks/src/death/command.rs, mods/openblocks/hooks/src/death/command.rs
Changed by me: (a) a stack that still lies in its slot just as it was saved stays there, so a second restore changes nothing, as in the original (PlayerInventoryStore.java:264-267 sets the same slots again); before, the port doubled the stacks. This narrows decision O1 ('give the same stacks again'): please confirm. (b) The third word of spawn completes to 'main'. Played with the last build: store, clear, restore by the completed name, twice (deH); an unknown name and '..' refused, nothing changed (deG); '../../level' is refused by the game's own parser (deB, 'Expected whitespace'). LEFT: spawn (run deI, FAILS): 'main 39' threw the helmet, and the lines for an empty slot, a wrong index and an unknown part came, but after 'main' 3 stacks were counted instead of 4: one of two helmets was missing. It may have fallen off the edge beside the player; NOT proven. Play it with glass around the plot. Then see openblocks-grave-block.json. Differences to the original: what lay in a slot moves on instead of being overwritten (decided).

### 2026-12-30T19:27:33Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:02Z · @conductor

gs3, gs5, gs6; restore compared with PlayerInventoryStore 252-279

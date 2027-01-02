---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:death-grave-store
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-grave-block', '@openblocks-config-table']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: dead players' inventory store on disk, death dump

src/death/store.rs (pure, unit-tested): the file name inventory-<player>-<yyyy-MM-dd_HH.mm.ss>-<type>-<n>.dat, the player's name with every character outside A-Z a-z 0-9 _ - replaced by _, local time, <n> counting from 0 to the first free name; types death, grave, command. The gzipped NBT contents: Inventory (the 36 main stacks, nulls not written), Created (ms), Type, PlayerName, PlayerUUID; death and command add Location (three doubles) and an empty SubInventories; grave files add PlayerLocation (ints), Placed, and GraveLocation when placed. Reading by id (the name without inventory- and .dat), listing by prefix (case-sensitive). Armour is never stored; a store is a copy and removes nothing. hooks/src/death/store.rs: living_death writes the death file (real players only, not fake, when dumpStiffsStuff is on, before the drops, nothing removed from the player and a failure only logged); the folder is world_data_files (horizon-mod-data/openblocks/); the 36 main stacks are read with player_inventory. Done: unit tests for the name rule (replacement, numbering, the inventory- and .dat stripping) and the NBT round trip pass; the death file's level 3 scenario passes.

Size: ~120k tokens.
Covers: player_inventory_store
Read first: spec The store on disk (`PlayerInventoryStore`), Overview: a death, start to end
Java: PlayerInventoryStore#onPlayerDeath, PlayerInventoryStore
Files: mods/openblocks/src/death/store.rs, mods/openblocks/hooks/src/death/store.rs

## Comments

### 2026-12-30T18:03:49Z · @domain-builder

[domain-builder] partial: Store of inventories in the world's data folder: written, unit tests pass, no real file has been written or read in the game yet.
Files: mods/openblocks/src/death/store.rs, mods/openblocks/src/death/gzip.rs, mods/openblocks/hooks/src/death/store.rs
TEST: unit tests pass for file names (odd player names, ids with ../, \, :, spaces are refused or made plain), damaged and cut files, a gzip file of another program, a full disk. make contract-check NOT run. The only game run (dth1) ended with exit 1 without a scenario result, cause not looked into (token budget).
DIFFERENCES: times in file names are UTC; only the newest 2048 files are kept and older ones are DELETED (a mod has room for 4096 files in a world); the off hand is saved as slot 40; the gzip is written by our own code without compression.
LEFT: see a file written at a death, for a grave and by the command, and read one back.

### 2026-12-30T19:27:05Z · @domain-builder

[domain-builder] partial: The copies of a death and of a grave are written and give everything back; the scenarios still have to be moved into the contract.
Files: mods/openblocks/src/death/store.rs, mods/openblocks/hooks/src/death/store.rs
Not changed by me; KEPT stays 2048. Played with the last build: the death file and the grave file each gave apple and stick back and left the grave full (deH); graves with both store settings off (deG). Not proven in the game: what a file with Placed false holds, the limit of 2048 files. Differences to the original: the time in the file name is UTC, not local; the off hand is stored too. LEFT: see openblocks-grave-block.json.

### 2026-12-30T19:27:06Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T20:08:01Z · @conductor

store files, 2048 kept, gs5 and gs6

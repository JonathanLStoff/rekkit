---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: gravity-gun
labels:
- mod:gravrust_gun,step:3
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: a block let go inside a portal is lost with its contents

In the game (build 2b5c4c02951a, hand-driven, target/hand5.log): a held chest with 5 diamonds is held inside a Nether portal's blocks (stays held, right), then let go there. 80 ticks later there is no `gravrust_gun:block` in any level, no chest at the portal or at the portal in the Nether, and no item. A pig let go the same way goes to the Nether, whole.

## Comments

### 2026-12-29T04:59:53Z · @hook-engineer

[hook-engineer] partial: A block in flight that comes down inside a Nether portal, End portal or End gateway is set down beside it with its contents, instead of dropping as items into the portal. Not played yet.
Files: mods/gravrust_gun/hooks/src/flying_block.rs
STATUS: partial (not played in the game).
CAUSE, from the code and hand5.log, not proven live: the engine's portals never take a declared entity (GeneralRow has no portal_size, so its portal sweeps skip it; entity_travel_to_dimension is not asked for it, and entity_set_portal_cooldown does nothing on it). Let go at 1.0 102.16 8.5 the chest falls to y 101, its middle in the cell of the nether_portal block. That is not replaceable, so land() dropped chest and diamonds as items INSIDE the portal, and vanilla sends items off at once. Why the items were not seen in the Nether after 80 ticks I did not establish. No log of that run with our 'could not be set down' line was found, so that line is the missing proof.
HOOKS: general_entity_tick -> land(): a block whose landing cell is nether_portal, end_portal or end_gateway is set down in the nearest cell beside it (up to 4 across, 1 down, 4 up): with ground first, then in the air, never on top of a portal block. If it can stand nowhere, its items drop in the nearest free cell beside. With no free cell at all it stays in flight with its contents and tries again each tick. A block thrown or launched through a portal flies on past it. Living things and vanilla entities are untouched.
NOT DONE: it does not travel through portals. The exit could be had from level_find_or_create_portal_exit, but that needs a crossing without a holder; I took the simple safe way as told.
KNOWN LIMITS: the nearest cell may be one a player stands in, or be behind a wall within reach; neither is checked. Items dropped just outside a portal by an ordinary failed landing can still slide in, as in vanilla.
/execute in ... run tp of a block in flight: another path (teleport_general_tree_across), fires no entity_travel_to_dimension. From reading, only the row moves and our attachments probably stay behind, after which our tick removes it ('its block no longer exists') with its contents. Not tried live, not changed.
GAPS: the two horizon follow_ups.
CHECK: make agent-gate pass, make check-mods MOD=gravrust_gun pass, 101 unit tests pass (2 new). The version files changed by the checks (0.1.14), not by hand.
BY HAND: 1) The hand5 chest case: portal 0 101 8 to 1 103 8, chest with 5 diamonds, hold it at 1.0 102.16 8.5, let go, wait 40 ticks. Expect a minecraft:chest at z 7 or 9, y 101 (x 0 to 2) with 5 diamonds, no gravrust_gun:block, no chest or diamond item in either level, and the log line 'came down in the portal at'. 2) Same, thrown and launched from 1.0 101 5.0 facing the portal: the chest lands beyond it, or beside it if it stops inside. 3) End portal: /fill 0 101 8 2 101 10 minecraft:end_portal on stone; let the chest go above the middle: chest beside the 3x3, not on it. 4) Gateway: /setblock 0 101 8 minecraft:end_gateway on stone; same expectation. 5) Nether portal with every cell within reach filled with stone: the block stays in flight, and can be grabbed again; clear a cell and it lands there. 6) The pig cases as before: unchanged.

## Resolution

### 2026-12-29T06:45:22Z · @conductor

Proved live (hand6): a chest let go in a Nether portal, End portal or End gateway comes down beside it with its contents.

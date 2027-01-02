# Dimensional Anchors: outline of the original

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| rev3.2 (client) | Tekkit Classic, client | 1.2.5 | `assets/tekkit/client/mods/zdimensional-anchor_rev3.2_for_1.2.5-client.jar` | `assets/decompiled/zdimensional-anchor_rev3.2_for_1.2.5-client/` |
| rev3.2 (server) | Tekkit Classic, server | 1.2.5 | `assets/tekkit/mods/zdimensional-anchor_rev3.2_for_1.2.5-bukkit.jar` | `assets/decompiled/zdimensional-anchor_rev3.2_for_1.2.5-bukkit/` |

Only one version (rev3.2) ships, in both archives. Merge rule: the client build is the fuller one (adds the F9 overlay and the GUI class); the server build carries the same logic without them. Both are ported as one mod.

- Display name: Dimensional Anchor (item and block name in the original). Rekkit display name and id: see `planning/mod-names.json` (`dimensional_anchors` maps to id `dimensional_rustanchors`).
- Authors: Alex "immibis" Campbell (copyright 2012). Upstream forum page is listed in the jar's info file.
- Licence: MIT (`immibis/LICENSE.TXT` inside the jar). Compatible open-source licence: keep `LICENSE.txt` and the link in the mod README.
- Depends on immibis-core 49.1.1 (`assets/tekkit/mods/immibis-core_49.1.1_for_1.2.5-bukkit.jar`, decompiled at `assets/decompiled/immibis-core_49.1.1_for_1.2.5-bukkit/`) for the block and item base classes (`BlockCombined`, `ItemCombined`).
- Config file in the pack: `assets/tekkit/client/config/immibis.cfg` (keys `chunkloader.id=4095`, `chunkloader.logFileName=` and `chunkloader.listFileName=` blank). No server-side config file ships in the packs, so the server reads its defaults (see Config below).

## 2. Systems

### 2.1 The anchor and its chunks

The anchor is a single block. Its tile entity stores an owner name, a radius and a server-owned flag. Its world holds a `WorldSavedData` record per save folder (`ICL-<save folder>`) listing every anchor in that world. Every chunk any anchor covers is force-loaded: the chunk is not unloaded, its entities keep updating, and its active-chunk status is kept. The anchor tile itself does not tick (`canUpdate` returns false); the force-loading is done by the world's chunk-load hooks, not by the tile.

The area is a square of `(2r+1) x (2r+1)` chunks centred on the chunk the anchor sits in (`LoaderInfo#getLoadedChunks`). Radius `r` is -1 (nothing loaded, "Area: None") to 4 (9x9 chunks). A chunk counted twice by two anchors stays loaded until both release it.

Classes: `TileChunkLoader` (owner, radius, `limitRadius`, `loaderChanged`), `WorldInfo` (per-world list, quota bookkeeping, delayed removal, `tick`, save/load), `WorldInfo#LoaderInfo` (area), `Main` (chunk and entity hooks, quota, config), `Logging`.

### 2.2 Placement and radius

- A player places the anchor: owner = that player, radius 0 (one chunk, the anchor's own chunk). Then the quota is applied (2.3): if the owner has no room, radius drops to the largest value that fits, down to -1 (inert). A message goes to the log only.
- Anything else places it (a dispenser, a command, a mob's placement): owner = none, radius -1, inert. Its GUI shows owner `null` and "Area: None".
- Removing the block: the anchor is dropped from the world list after 20 ticks (about one second); its chunks then release.

Classes: `BlockChunkLoader#onBlockPlacedBy` (client `a(...)`), `WorldInfo#delayRemoveLoader`, `WorldInfo#tick`.

### 2.3 Quota

- Quota is a count of chunks per owner name, summed over every world the server has loaded (`Main#getCurQuota`). Only chunks an anchor loads count; each chunk is counted per anchor that loads it.
- Limit: `chunkloader.maxChunksPerPlayer` (server config, default 3). Operators have no limit (`Main#getMaxQuota` returns -2 for ops).
- Server-owned anchors are not counted against anyone (`isServerOwned`: the owner slot of the quota is null).
- Placement check (`TileChunkLoader#limitRadius`): while the owner's chunks plus this anchor's area exceed the limit, the radius is cut by one. With the default limit of 3, a player's first anchor is radius 0 (1 chunk); a second and third fit; a fourth comes out at radius -1; a radius-1 anchor (9 chunks) never fits for a player.
- GUI increase (`ContainerChunkLoader`, button 4): allowed when radius < 4 and `canAddQuota((r+1)*8)`, which is the cost of growing one ring of chunks, correct for r >= 0.

### 2.4 Editing and the screen

Right-click opens the anchor's screen to anyone (no owner check). The screen is 186 x 116 pixels, has no item slots, and shows:
- `Owner: <name>`, or `Owner: (server)` for a server-owned anchor (line at 6, 6).
- For the owner or an op: `Your` (or `Their`) chunk limit `<used> / <limit>`, with `unlimited` for ops, unless the anchor is server-owned (line at 6, 16).
- For the owner or an op: `Area: NxN`, or `Area: None` at radius -1 (line at 6, 36).
- For the owner or an op: `Only ops and owner can see this.` (line at 6, 46).
- Two buttons, `-` (button 3) and `+` (button 4), in the rectangles 124-147 and 153-176 by 85-108. `-` lowers the radius while above 0; `+` raises it, subject to the quota.
- For an op: a server-owner button, `Set owner to server` or `Set owner to you`, at (6, 87) and 113 by 20 pixels (button 5). It toggles server ownership; switching back to a player sets the owner to the op who pressed it.

Edit rights (`ContainerChunkLoader#canEdit`): the anchor has an owner and either the viewer owns it and it is not server-owned, or the viewer is an op. Button presses from anyone else do nothing.

The screen's layout comes from the client `GuiChunkLoader` (client build only). The server build carries the container only.

### 2.5 Redstone, items and fuel

No redstone output (`BlockCombined` power source returns the tile's output, which the anchor never sets). No inventory, no fuel, no energy. Right-click does not use the held item.

### 2.6 Persistence and offline behaviour

- The anchor works while its owner is offline: nothing checks the owner's presence.
- Across a server restart: the world's saved record lists every anchor; on load, its entries are kept, and after 40 ticks (`checkTime`) each entry is checked against the real tile. Entries with no tile are dropped. So the chunks are forced again on the first tick after the world loads.
- Across a chunk reload (`reload_chunk`): the tile's NBT (owner, radius, server flag) is saved and read back; the chunk is re-added to the world list when the tile validates.

### 2.7 Logging and the chunk overlay

- Logging (server only by default): creation, removal, edits and quota enforcement are written to `dimensional-anchors.log` (server default name; blank on the client). `chunkloader.listFileName` (blank by default) keeps a file of all active anchors.
- F9 overlay (client build only): the key 67 (F9) in the client's keymap, labelled "Show force-loaded chunks", toggles a view of every chunk the server says is forced, drawn as boxes in the world. The client asks the server for the list (`PacketShowChunksRequest`); the server answers with the anchors (`PacketShowChunksResponse`). Other players' anchors are hidden unless `chunkloader.hideOtherPlayersLoadersInF9=false`.

### 2.8 Where the port differs

- **Quota for the step from inert to radius 0.** The original's `+` button from radius -1 costs 0 chunks (its check uses `(r+1)*8`, which is 0 at r=-1), so an inert anchor can be switched on past the quota. The port charges the real cost of the new area (1 chunk at 0, i.e. `(2(r+1)+1)^2 - max(0,(2r+1)^2)`). Decision made; not a question.
- **Default config stays.** The default `chunkloader.maxChunksPerPlayer` stays 3, and `hideOtherPlayersLoadersInF9` stays true, per `planning/classic-bug-policy.md` line 124.
- **Quota across unloaded worlds.** The original sums only the worlds loaded in memory (`worlds` map). The port keeps the same rule.
- **Overlay.** The F9 overlay stays client-only, as the original; the harness cannot see it.

## 3. Machines / devices

- **Dimensional Anchor** (`chunkloader`, block id 4095, meta 0; class `BlockChunkLoader` + `TileChunkLoader`): a single block, iron material, hardness 2.0, full cube, no facing, same texture on all six faces (`immibis/chunkloader/world.png` index 0). Holds a chunk area around itself (section 2.1).

## 4. Tools, armor, items

- **Dimensional Anchor item** (`ItemChunkLoader`, the item form of the block, meta 0, display name "Dimensional Anchor"): an `ItemBlock`; max stack 64 (not set by the original); no durability; right-click places the block, nothing more.

## 5. World generation & resources

None. No ore, structure or biome feature.

## 6. Complete registry

| Rekkit id | Kind | Original id:meta | Class | Notes |
|---|---|---|---|---|
| `dimensional_rustanchors:dimensional_anchor` | block | 4095:0 (`chunkloader.id` in immibis.cfg) | `BlockChunkLoader` / `TileChunkLoader` | iron material, hardness 2.0, full cube |
| `dimensional_rustanchors:dimensional_anchor` | item | 4095:0 (item form) | `ItemChunkLoader` | the block's item, max stack 64 |

## 7. Recipes

Registered in `Main#load`, inside the block-id callback, shaped: `" G "`, `"GIG"`, `" G "`, with G = gold ingot and I = iron block, output 1 anchor. Only the one recipe. Rekkit: `minecraft:gold_ingot` and `minecraft:iron_block` (vanilla items, not ported).

## 8. Hazards

- Unlimited anchors for ops and server-owned anchors: many anchors at radius 4 keep 81 chunks each loaded forever (lag, mob farms running in forced chunks).
- Forced chunks keep their entities and their block ticks running while no player is near (the point of the block, and a lag source).
- An anchor placed by a dispenser or a command is inert, but a player can later turn it on for their owner name (section 2.3).
- Log file written in the server folder (`dimensional-anchors.log`).

## 9. Hooks needed

| Horizon API level | Entrypoint | Feature |
|---|---|---|
| block | block register, block entity | the anchor block and its tile (owner, radius, server flag) |
| world | chunk-load/ticket hook: keep the area's chunks loaded and entities ticking | section 2.1 |
| world | per-world saved data | section 2.6 |
| tick | server tick | delayed removal (20 ticks), restore check (40 ticks) |
| container/menu | screen with two buttons and one op button | section 2.4 |
| network | owner-to-client chunk list (F9 overlay), client only | section 2.7, client build only |
| command/log | file logging | section 2.7 |

Hook levels and names: see the horizon-hooks skill.

## 10. Uses from rekkit_core

Chunk forcing is not in rekkit_core. Shared pieces: block-state and tile storage, a per-world saved-data record, and the quota counter if another mod needs one. Gap: a chunk-ticket API for the world (kept loaded by owner). File a `make core-need` for it.

## 11. Open questions

None blocking. Decisions taken in section 2.8. Unproven in the harness: the F9 overlay (client only), real server restart (the harness can `reload_chunk` a patch's chunk, not restart the server), and the exact chunk-keeping proof (see the contract scenarios).

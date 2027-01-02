# Iron Chests: outline of the original

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 3.8.0.40 (client) | Tekkit Classic | 1.2.5 | `assets/tekkit/client/mods/mod_ironchests-client-3.8.0.40.zip` | `assets/decompiled/mod_ironchests-client-3.8.0.40/` |
| 3.8.0.40 (server) | Tekkit Classic | 1.2.5 | `assets/tekkit/mods/mod_ironchests-server-3.8.0.40-bukkit-mcpc-1.2.5.zip` | not decompiled (same classes) |
| 5.1.0.261 | Direwolf20 | 1.4.7 | not located by name under `assets/direwolf20/`; decompiled folder is `assets/decompiled/IronChest/` (`version.properties` says build 5.1.0.261 for 1.4.7) | `assets/decompiled/IronChest/` |

Merge rule: 1.4.7 (5.1.0.261) is the newer and wins for every shared feature. 1.2.5 contributes nothing the 1.4.7 build lacks, except the 1.2.5 config layout (block id 181, upgrade item base id 29501); the port follows 1.4.7 numbers and keeps the 1.2.5-only items under the same ids as 1.4.7 (see Versions table).

- Display name: Oxidized Chests (decision, see section 12). Every file in this outline uses the id `oxidized_chests` until the rename tool runs; the final id is `oxidized_chests`.
- Original name: Iron Chest (`mcmod.info` modid `IronChest` for 1.4.7, `mod_IronChest` for 1.2.5).
- Authors: cpw. Credits (both `mcmod.info` files): "By cpw, based on an original idea by Lishid". URL in both: `http://www.minecraftforum.net/topic/981855-`.
- Licence: NOT STATED. Neither `mcmod.info`, `version.properties`, `ironchestversion.properties`, nor the `META-INF/MANIFEST.MF` in either decompiled folder names a licence, and no LICENSE file was found. Treat as All-Rights-Reserved: write strictly from gameplay behaviour and from this outline, never from the Java. Mark as unverified until a licence is confirmed.
- Forge `Mod` ids and `@SidedProxy` are original-code details; do not port them.
- Dependencies: none (both `mcmod.info` list no dependencies). Mod-level Forge `versionDetect` in 1.2.5 is original-code only.

## 2. Systems

### 2.1 The chest tile and its storage

Every chest is one block (`BlockIronChest`) backed by one tile entity (`TileEntityIronChest` and one subclass per type: `TileEntityGoldChest`, `TileEntityDiamondChest`, `TileEntityCopperChest`, `TileEntitySilverChest`, `TileEntityCrystalChest`, `TileEntityObsidianChest` (1.4.7 only)). The tile stores its slots (`chestContents`), a facing, and a count of players who have the chest open (`numUsingPlayers`). Each slot holds an item stack with its NBT. Saved fields: slot list (slot index, stack), `facing`. Count of open viewers is not saved; it is recalculated.

Slot count and row shape per type are in section 3.

### 2.2 Placement and facing (1.2.5 and 1.4.7)

- Placed by a player or a mob: the block faces the placer. The yaw is quantised to four horizontal directions. The chest stores the facing as the side it looks out of (a 2, 3, 4 or 5 value, the same numbering as a furnace's front face).
- Only north, south, east and west. No up or down facing.
- Hitbox: the block's outline is inset 1/16 on the sides and 2/16 at the top (`setBlockBounds` 1/16, 0, 1/16 to 15/16, 14/16, 15/16 in pixels), so the outline is `[1, 0, 1, 15, 14, 15]`. Same in both versions.
- Placement via `/setblock` has no placer, so the stored facing stays at its default (side 0), which renders as the chest's bottom/side texture. Decision: the port defaults to facing north when there is no placer.

### 2.3 Opening, the lid and sounds

- Right-click (`BlockIronChest` activate handler) opens the chest's GUI for the chest's type (one GUI id per type ordinal) if the chest is not blocked. Server-side only does the open; the client returns true.
- Blocked: if the block directly above the chest is a full solid block, right-click does nothing (returns true silently, no GUI). Glass, slabs and other partial or transparent blocks do NOT block. A sitting cat or any entity above does NOT block; the original checks only the block.
- Block states (port): `facing` (north, south, east, west) and `lid` (`shut`, `open`, `closing`; `alone` is not used by these single chests). `lid=open` while a viewer has the screen up; `lid=shut` once it has closed.
- Viewer count: when a player opens the GUI the count goes up; when the GUI closes it goes down. Every 200 ticks the count is recounted from players within 5 blocks of the chest that have one of this mod's containers open. Recount runs on the server only.
- Lid animation: opens at 0.1 per tick while viewers exist, closes at 0.1 per tick when none; clamped 0 to 1.
- Sounds: `random.chestopen` (volume 0.5, pitch 0.9 to 1.0 random) when the lid starts to open (lid at 0 with a viewer); `random.chestclosed` (same volume and pitch range) when the lid crosses below 0.5 while closing. Same in both versions (1.2.5 uses the same sound names).
- Viewer count and lid state are sent to the client with a block-data update (`buildIntDataList`/`handlePacketData` in 1.4.7; a packet on connect and on change in 1.2.5). Port needs this sync or the lid stays shut for other players.

### 2.4 Redstone, comparators, hoppers

- Redstone: the block returns no power (no power method), so it neither powers nor conducts. Port: no redstone output.
- Comparator: no comparator-input method, so no signal. Port: none.
- Hoppers and other inventory access: the tile implements the base game's inventory interface (not the sided variant), so a hopper can insert or extract from any side. Slots accept any item. Port: any-side access, every slot.
- Double chests: no code joins two chests. Every chest is single. A chest beside another chest does not merge (the lids and GUIs stay separate).
- Viewer count, sounds and sync run on the tile, not on a block tick (the tile ticks, 1.2.5 `n_`, 1.4.7 `g`).

### 2.5 Breaking

- Breaking a chest drops its contents: each non-empty slot is split into random piles of 10 to 30 items (the last pile takes the remainder), each pile becomes a world item at a random spot inside the chest's block with a small random velocity. Item NBT is kept on the dropped piles.
- The chest itself drops as its own item with the same type (metadata kept). Port: the block drops the matching chest item.
- Blast: only the obsidian chest is explosion-proof (explosion resistance 10000). Other types use the base block's resistance (not set in the constructor). Hardness is 3.0 for every type (base game default for this material, the wood-like chest material).
- Tool: no harvest-tool override in the constructor; base-material default. Unverified (see section 13).

### 2.6 Cats sitting on chests (1.4.7 only)

- Config `ocelotsSitOnChests` (default true). When on, each ocelot's sit task is replaced at load with one that also allows sitting on this mod's chest block. The sit task uses speed 0.4. No effect on 1.2.5.
- Effect on chests: a cat or ocelot sitting on a chest does NOT block opening; the open check looks only at the block above.
- Engine gap, no attribute: the port has no cat sitting until Horizon has a hook (follow_up `horizon: cat sit task on custom blocks`). No scenario covers it; this section is a note only.

### 2.7 Upgrades: the in-place upgrade system

Right-click a chest with an upgrade item (`ItemChestChanger`, one item per chest step). Forge's "use first" hook runs before the block's own handler, so the upgrade happens even when the chest would open.

Rules, as the original does them:
- The upgrade applies only when the item's source type matches the chest type (`canUpgrade`). Otherwise nothing happens and the item is not used.
- The chest must have no open viewers (count 0). Open chests refuse the upgrade silently.
- The new chest keeps the old facing.
- Contents: the new chest copies the old slots in order, up to the smaller of the two sizes. Slots past the new size would drop as world items (`dropContent`), so nothing is lost. In the current table every upgrade grows or keeps the size, so no slot is ever dropped.
- The old tile is replaced by the new type at the same position, with the same contents. A block of the new type is placed.
- The upgrade item is used up (see section 12, Decisions, for the one-item rule).
- Wood upgrades take `minecraft:chest` only as their source. Right-click a vanilla chest with a wood upgrade item and its contents move into the new chest (copy up to the new size); the vanilla chest is then replaced. One half of a double chest is upgraded alone (it is one tile): the other half stays a single chest with its items. An unopened loot chest (loot table not yet rolled) is refused and nothing changes. A vanilla chest with an open viewer is refused too.
- Sneaking has no effect: the upgrade check and the chest handler do not look at the player's sneak state. Port: no sneak check (see section 12).
- Upgrade items do not use durability and cannot be stacked beyond the default stack limit; the original sets the stack to zero after one use (see section 12 for the port's one-item rule).

Upgrade chain (source to target, 1.4.7 and 1.2.5 except where noted):

| Upgrade item | From | To | 1.2.5 | 1.4.7 |
|---|---|---|---|---|
| wood to iron | plain wooden chest | iron | yes | yes |
| wood to copper | plain wooden chest | copper | yes | yes |
| copper to iron | copper | iron | yes | yes |
| copper to silver | copper | silver | yes | yes |
| iron to gold | iron | gold | yes | yes |
| silver to gold | silver | gold | yes | yes |
| gold to diamond | gold | diamond | yes | yes |
| diamond to crystal | diamond | crystal | yes | yes |
| diamond to obsidian | diamond | obsidian | no | yes |

Note: the chest's contents only move in one direction on each step; no downgrade exists in either version.

### 2.8 Crystal chest (transparent)

- The crystal type is the only transparent type (`isTransparent`). Only transparent types keep a summary of their stacks: the tile holds 8 top-stack slots (`topStacks`, sized to 8). The summary (sorted by count, largest first, identical stacks merged) is kept only for crystal chests; the renderer shows it on the lid/top. The other types leave the summary empty.
- Summary rule: merge identical stacks (same item and NBT), sort by total count (largest first), keep the first 8 with count above 0. When the chest becomes empty, the summary clears.
- The crystal chest shows its items in any light level (the original hides them above light 128; the port does not). Rendering details are for the rendering worker. This outline needs the summary rule and the 8-slot size.

### 2.9 Config (1.4.7, file `config/IronChest.cfg`)

| Key | Default | Meaning |
|---|---|---|
| `general.ironChests` block id | 975 | block id (1.2.5 key `ironChests`, default 181) |
| upgrade item base id | 19501 | upgrade items take consecutive ids from here (1.2.5 base 29501) |
| `general.cacheRenderingInformation` | true | client render cache (rendering worker) |
| `general.ocelotsSitOnChests` | true | cat/ocelot sit on chests (1.4.7 only) |

Port: Rekkit config is per-mod; keep the cache setting only as a client-side toggle if the engine has one. Block and item ids are the engine's.

### 2.10 Creative tab and item form

- One block item for all types (`ItemIronChest`): the stack's metadata picks the type. Display name is the type name (`IRON`, `GOLD`, ...) in the original's language file; the port uses the type's friendly name ("Iron Chest", "Gold Chest", ...).
- Creative list: every type that is valid for creative (types with size zero are not valid). The wood placeholder is not listed.
- Metadata out of range (or pointing at the placeholder) is read as iron (meta 0). Port: same rule.

## 3. Machines / devices (chests)

Slot count is `rows x row length`. GUI size is the 1.4.7 GUI class's `xSize` by `ySize` (1.2.5 identical except no obsidian). Another worker covers GUI pixels; this table gives counts and shape only.

| Type | Slots | Rows x row length | Tiered | Explosion-proof | Transparent | Rekkit id | 1.2.5 | 1.4.7 |
|---|---|---|---|---|---|---|---|---|
| Iron | 54 | 6 x 9 | yes | no | no | `oxidized_chests:iron_chest` | yes | yes |
| Gold | 81 | 9 x 9 | yes | no | no | `oxidized_chests:gold_chest` | yes | yes |
| Diamond | 108 | 9 x 12 | yes | no | no | `oxidized_chests:diamond_chest` | yes | yes |
| Copper | 45 | 5 x 9 | no | no | no | `oxidized_chests:copper_chest` | yes | yes |
| Silver | 72 | 8 x 9 | no | no | no | `oxidized_chests:silver_chest` | yes | yes |
| Crystal | 108 | 9 x 12 | yes | no | yes | `oxidized_chests:crystal_chest` | yes | yes |
| Obsidian | 108 | 9 x 12 | no | yes (10000) | no | `oxidized_chests:obsidian_chest` | no | yes |
| Wood placeholder | 0 | none | - | - | - | none (not a real type; meta 7 reads as iron) | yes | yes |

Per-type data (both versions unless noted):
- Iron: 2 material entries (`ingotIron`, `ingotRefinedIron`); GUI 184 x 202 (1.4.7 and 1.2.5).
- Gold: material `ingotGold`; GUI 184 x 256.
- Diamond: material gem diamond; GUI 238 x 256.
- Copper: material `ingotCopper`; GUI 184 x 184.
- Silver: material `ingotSilver`; GUI 184 x 238.
- Crystal: material glass block; GUI 238 x 256.
- Obsidian (1.4.7 only): material obsidian; GUI 238 x 256.
- Copper and silver and obsidian are non-tiered (their recipes do not chain from the previous tier).
- Copper is a 45-slot single chest, a step of the upgrade chain. Minecraft's own copper chest holds 27 and joins into doubles, so this is `not_vanilla` (features file). The block item is `oxidized_chests:copper_chest`; there is no separate chest item.

Class names: `IronChestType` (table), `BlockIronChest`, `TileEntity*Chest`, `ContainerIronChestBase`, `GUIChest` (client).

Texture: one block sheet for all types, one row per type (`textureRow` 0 iron, 1 gold, 2 diamond, 3 copper, 4 silver, 5 crystal, 6 obsidian). Faces: top and bottom share one sprite, the front (the facing side) has its own sprite, the other three sides share one sprite. Texture art is for the rendering and asset workers .

## 4. Tools, armor, items

| Item | Rekkit id | Original | What it does | Max stack | Durability |
|---|---|---|---|---|---|
| Chest block item | `oxidized_chests:<type>_chest` (one block item, meta picks type) | `ItemIronChest` | places the chest of the type | 64 | none |
| Wood to iron upgrade | `oxidized_chests:wood_iron_upgrade` | `ItemChestChanger` (WOODIRON) | upgrades a plain wooden chest to iron | 64 | none |
| Wood to copper upgrade | `oxidized_chests:wood_copper_upgrade` | WOODCOPPER | wooden chest to copper | 64 | none |
| Copper to iron upgrade | `oxidized_chests:copper_iron_upgrade` | COPPERIRON | copper to iron | 64 | none |
| Copper to silver upgrade | `oxidized_chests:copper_silver_upgrade` | COPPERSILVER | copper to silver | 64 | none |
| Iron to gold upgrade | `oxidized_chests:iron_gold_upgrade` | IRONGOLD | iron to gold | 64 | none |
| Silver to gold upgrade | `oxidized_chests:silver_gold_upgrade` | SILVERGOLD | silver to gold | 64 | none |
| Gold to diamond upgrade | `oxidized_chests:gold_diamond_upgrade` | GOLDDIAMOND | gold to diamond | 64 | none |
| Diamond to crystal upgrade | `oxidized_chests:diamond_crystal_upgrade` | DIAMONDCRYSTAL | diamond to crystal | 64 | none |
| Diamond to obsidian upgrade | `oxidized_chests:diamond_obsidian_upgrade` | DIAMONDOBSIDIAN (1.4.7 only) | diamond to obsidian | 64 | none |

Upgrade item stack size: the original never calls the stack-size setter for these, so the default stack size applies (64 for items). Upgrade items use one count per use (decision, section 12). No tools, armour or worn items.

Upgrade item class: `ItemChestChanger`; item definitions are `ChestChangerType` (source, target, item name, description, recipe pattern).

## 5. World generation & resources

None. The mod generates no ore, structure or feature.

## 6. Complete registry

Original ids: block id 975 (1.4.7) or 181 (1.2.5). Metadata is the type index (0 iron, 1 gold, 2 diamond, 3 copper, 4 silver, 5 crystal, 6 obsidian (1.4.7 only), 7 wood placeholder). Each row: original id:meta.

| Rekkit id | Original | Versions |
|---|---|---|
| `oxidized_chests:iron_chest` | block 975:0 (181:0) | 1.2.5, 1.4.7 |
| `oxidized_chests:gold_chest` | block 975:1 | 1.2.5, 1.4.7 |
| `oxidized_chests:diamond_chest` | block 975:2 | 1.2.5, 1.4.7 |
| `oxidized_chests:copper_chest` | block 975:3 | 1.2.5, 1.4.7 |
| `oxidized_chests:silver_chest` | block 975:4 | 1.2.5, 1.4.7 |
| `oxidized_chests:crystal_chest` | block 975:5 | 1.2.5, 1.4.7 |
| `oxidized_chests:obsidian_chest` | block 975:6 | 1.4.7 |
| `oxidized_chests:wood_iron_upgrade` | item 19501 (1.2.5: 29501) | 1.2.5, 1.4.7 |
| `oxidized_chests:wood_copper_upgrade` | item +1 | 1.2.5, 1.4.7 |
| `oxidized_chests:copper_iron_upgrade` | item +2 | 1.2.5, 1.4.7 |
| `oxidized_chests:copper_silver_upgrade` | item +3 | 1.2.5, 1.4.7 |
| `oxidized_chests:iron_gold_upgrade` | item +4 | 1.2.5, 1.4.7 |
| `oxidized_chests:silver_gold_upgrade` | item +5 | 1.2.5, 1.4.7 |
| `oxidized_chests:gold_diamond_upgrade` | item +6 | 1.2.5, 1.4.7 |
| `oxidized_chests:diamond_crystal_upgrade` | item +7 | 1.2.5, 1.4.7 |
| `oxidized_chests:diamond_obsidian_upgrade` | item +8 | 1.4.7 |

The chest block item (`ItemIronChest`) is the block's own item: 1.2.5 and 1.4.7.

## 7. Recipes

Registered in `IronChestType` (tiered chests, `generateTieredRecipes`), and `ChestChangerType` (upgrade items, `generateRecipes`). Symbols in the original: `m` = the type's material, `G` = glass block, `O` = obsidian, `s` = the source material, `P` = the previous tiered chest, `C` = plain wooden chest, digits 0 to 4 = the chest of that metadata (0 iron, 1 gold, 2 diamond, 3 copper, 4 silver).

Each recipe gives 1 item.

Chest recipes, shape rows top to bottom. Each row is 3 cells.

| Chest | Recipe A (8 or more of material) | Recipe B |
|---|---|---|
| Iron | `m m m / m P m / m m m` (8 iron ingots, centre = plain wooden chest) | `m G m / G 3 G / m G m` (4 iron ingots, 4 glass, centre = copper chest) |
| Gold | `m m m / m P m / m m m` (8 gold ingots, centre = iron chest) | `m G m / G 4 G / m G m` (4 gold ingots, 4 glass, centre = silver chest) |
| Diamond | `G G G / m P m / G G G` (6 glass, 2 diamonds, centre = gold chest) | `G G G / G 4 G / m m m` (5 glass, 3 diamonds, centre = silver chest) |
| Copper | `m m m / m C m / m m m` (8 copper ingots, centre = `minecraft:chest`; the same grid as Minecraft's copper chest, and the original grid wins) | none |

Shapeless (port addition, decision 18): one `oxidized_chests:copper_chest` gives one `minecraft:copper_chest`, so Minecraft's copper chest stays obtainable.
| Silver | `m m m / m 3 m / m m m` (8 silver ingots, centre = copper chest) | `m G m / G 0 G / m G m` (4 silver ingots, 4 glass, centre = iron chest) |
| Crystal | `G G G / G P G / G G G` (8 glass, centre = diamond chest) | none |
| Obsidian (1.4.7) | `m m m / m 2 m / m m m` (8 obsidian, centre = diamond chest) | none |

Upgrade items:

| Item | Pattern (rows) |
|---|---|
| Wood to iron | `m m m / m s m / m m m` (8 iron ingots, centre = plank) |
| Wood to copper | `m m m / m s m / m m m` (8 copper ingots, centre = plank) |
| Copper to iron | `m G m / G s G / m G m` (4 iron ingots, 4 glass, centre = copper ingot) |
| Copper to silver | `m m m / m s m / m m m` (8 silver ingots, centre = copper ingot) |
| Iron to gold | `m m m / m s m / m m m` (8 gold ingots, centre = iron ingot) |
| Silver to gold | `m G m / G s G / m G m` (4 gold ingots, 4 glass, centre = silver ingot) |
| Gold to diamond | `G G G / m s m / G G G` (6 glass, 2 diamonds, centre = gold ingot) |
| Diamond to crystal | `G G G / G O G / G G G` (8 glass, centre = obsidian; source diamond not used) |
| Diamond to obsidian (1.4.7) | `m m m / m G m / m m m` (8 obsidian, centre = glass; source diamond not used) |

Ore names used (to be mapped to `c:` tags, see section 12): `ingotIron` (also `ingotRefinedIron`), `ingotGold`, `gemDiamond`, `ingotCopper`, `ingotSilver`, `blockGlass`, `obsidian`, `plankWood` (1.4.7) / `blockPlanks` (1.2.5). Vanilla chest, glass and obsidian are base-game items.

Duplicate recipes: the iron material list has two entries, so the iron recipes and every upgrade that targets or sources iron register twice. The port registers each distinct recipe once.

## 8. Hazards

- Breaking a chest with contents scatters them (no loss, but items on the ground).
- Explosions: only the obsidian chest survives; other chests and their contents are destroyed by blasts like any block, and their contents scatter.
- Upgrades on a chest with an open viewer are refused (no loss).
- Old saves with metadata 7 or any out-of-range value load as iron (no crash).

## 9. Hooks needed

| Horizon API level | Entrypoint | Feature |
|---|---|---|
| base | block placement and right-click activation | chest open, placement facing |
| base | block break (drop contents) | scatter contents on break and on explosion |
| base | tile entity with inventory and sync | slots, viewer count, lid, sound |
| base | item "use first" on block | upgrades |
| base | creative tab listing | item list |
| gap (1.4.7) | ocelot/cat sit task | cats sit on chests (`ocelotsSitOnChests`); needs a hook or a gap follow_up `horizon: ...` |

## 10. Uses from rekkit_core

- Inventory and slot helpers (stack, slot count, drop-on-break split).
- Side config is not needed (hoppers use any side).
- Frequency keys, energy, tanks, grids and multiblocks are not used.
- Gaps for core: none. Gap for horizon: cat sit task (see section 9).

## 11. Versions

| Feature | 1.2.5 | 1.4.7 | Used |
|---|---|---|---|
| Iron, gold, diamond, copper, silver, crystal chests | yes | yes | 1.4.7 numbers |
| Obsidian chest (explosion-proof) | no | yes | 1.4.7 |
| Diamond to obsidian upgrade | no | yes | 1.4.7 |
| Cat sitting on chests | no | yes (config) | 1.4.7 |
| Config keys | block id, cache setting | block id, cache setting, cat setting | 1.4.7 |
| Upgrade item base id | 29501 | 19501 | port id scheme (own) |
| Block id default | 181 | 975 | port id scheme (own) |
| Recipes for shared types | same | same | same |
| Upgrade chain (shared steps) | same | same | same |
| Hardness, facing, hitbox, sounds | same | same | same |

## 12. Decisions

1. Display name "Oxidized Chests"; every id in this outline is `oxidized_chests` until the rename. Final id `oxidized_chests`.
2. Upgrade item consumption: one item per upgrade (the original zeroes the whole held stack). Upgrading must never lose items; one item per use is the cleanest playable default.
3. Sneaking has no effect on upgrades or on opening (matches the original; no change).
4. Recipes: keep the original recipe patterns; ore names map to `c:` tags: `ingotIron`/`ingotRefinedIron` to `c:ingots/iron`, `ingotGold` to `c:ingots/gold`, `gemDiamond` to `c:gems/diamond`, `ingotCopper` to `c:ingots/copper`, `ingotSilver` to `c:ingots/silver`, `blockGlass` to `c:glass_blocks`, `obsidian` to `#c:obsidians`, `plankWood`/`blockPlanks` to `#minecraft:planks`. Iron, gold, copper and silver ingot tags are `#c:ingots/<metal>` and diamond is `#c:gems/diamond`, the names compact_solrust and inrustrialcraft_2 recipes use (`#c:ingots/copper`, `#c:ingots/silver`). The silver ingot item is `thermal_rustpansion:silver_ingot` (another mod: its scenarios need `"with": ["thermal_rustpansion"]`).
17. Upgrade sources: wood upgrades take `minecraft:chest` only. One half of a double chest is upgraded alone; the other half stays a chest with its items. An unopened loot chest is refused.
18. Copper: the grid above is the original's and wins over Minecraft's copper chest recipe (same ingredients). A shapeless recipe turns one `oxidized_chests:copper_chest` into one `minecraft:copper_chest`.
19. Crystal chest shows its items in any light (the original hides them at light 128 and above; the port does not).
20. Cats sitting on chests: engine gap. No attribute, no scenario; a note in section 2.6 only.
21. Block above: a full solid block stops opening; glass and slabs do not.
22. Block states: `facing` and `lid` (`shut`, `open`, `closing`). Duplicated recipes register once.
5. The diamond-to-crystal and diamond-to-obsidian upgrade recipes do not use the source item. Kept as in the original (it is a crafting cost, not a bug); flagged in section 13.
6. Shrinking upgrades never happen in the table; the drop-surplus path stays so a future shrink would scatter, not delete.
7. Facing with no placer (`/setblock`): north. Original stores side 0 by default; the port picks north.
8. Solid block above blocks opening; cats and entities do not. Kept.
9. Cats sitting on chests: kept behind a config flag for 1.4.7 only; the port default is on (matches the original) and needs a hook (section 9).
10. Obsidian chest and its upgrade: kept (union of versions, newest wins).
11. Blast resistance: obsidian 10000; others the base default. Hardness 3.0 for all.
12. Drops on break: stacks split into piles of 10 to 30 items, NBT kept. Kept.
13. Metadata out of range (or 7) loads as iron. Kept (no crash).
14. Hopper access: any side, every slot, any item. Kept.
15. Upgrades refuse an open chest and a vanilla chest with a viewer. Kept.
16. Crystal top summary: 8 slots, only for crystal. Kept.

## 13. Open questions

- Licence of the upstream (not stated anywhere in the files): unverified. Treat as All-Rights-Reserved until confirmed.
- The 1.4.7 archive zip was not located by name under `assets/direwolf20/`. The decompiled folder is the source of truth here.
- Blast and hardness: the original's material and harvest tool are base-game defaults that are not set in the constructor; their exact game values are unverified, so the port's tool and resistance need a check against the original in game.
- Ocelot/cat sit: needs a Horizon hook or a gap follow_up (`horizon: cat sit task on custom blocks`).
- The 1.2.5 server jar was not decompiled; it is assumed to carry the same classes (client jar is the source).
- Whether the upgrade item should consume all of a held stack (original) or one (decision 2): one chosen.
- Tag names are set (decision 4): `#c:ingots/*`, `#c:gems/diamond`, `#c:glass_blocks`, `#c:obsidians`, `#minecraft:planks`. Glass and obsidian tag resolution is unverified against the 26.x tag set until the port builds.

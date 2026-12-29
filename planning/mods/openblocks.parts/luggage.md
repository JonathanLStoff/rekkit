# OpenBlocks: group `luggage` (part luggage)

One item (`ItemLuggage`), one mob (`EntityLuggage`, a tameable with a 27 or 54 slot inventory), its screen (`GuiLuggage`, `ContainerLuggage`), its model and renderers, its two AI tasks, and the drop handler that keeps a luggage item from despawning on the ground. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`.

Registrations (`OpenBlocks.java`): item `luggage` at 558-559 (default texture, the item's own name); entity `EntityRegistry.registerModEntity(EntityLuggage.class, "Luggage", 702, ...)` at 341 (tracking range 64, update every 1 tick, velocity sent); spawn-egg name read at 368-369 for the MineFactory Reloaded auto-spawner blacklist (another mod's interface: left out); drop handler registered at 370-372 when the item exists. Client (`ClientProxy.java` 181-183): item renderer `ItemRendererLuggage`, entity renderer `EntityLuggageRenderer`. Screen: `OpenBlocksGuiHandler` 20-25 (container) and 56-59 (GUI); the mob opens it with its entity id. Recipe: `Config.java` 653-654, only when the item exists.

Vanilla names: no field or method of this group is in `openblocks.names.md`; the ones the code needs are listed under "Names not checked" below.

## Overview of the parts

- Item `luggage`: a bag you place. Right click spawns the mob.
- Mob `luggage_mob`: owned by the player who placed it. Sneak click puts it back into the item. Plain click opens its screen. Lightning changes it to the special form.
- Screen: 27 slots, or 54 for the special form.
- AI: swims, follows its owner, collects dropped items near it.
- Drop handler: a luggage item with a saved tag on the ground is invulnerable and never expires.

## luggage (item)

### luggage
- Class `ItemLuggage` (extends `Item`). Registry name `luggage`, creative tab OpenBlocks, stack size 1 (`func_77625_d(1)`).
- Recipe (Config.java 653-654, shaped, result 1): `"sds" / "scs" / "sss"`. `s` = `c:rods/wooden` (`stickWood`), `d` = `c:gems/diamond` (`gemDiamond`; the ore-name table in the groups file does not list it: standard common tag, base confirms), `c` = `c:chests/wooden` (`chestWood`).
- Use in the air (`func_77659_a`, onItemRightClick), server side only; the client returns the stack unchanged:
  - Position: the player's feet position plus the look vector times 2; x and z each get +0.5; y is the feet height, not the eye. Yaw 0, pitch 0.
  - A new `EntityLuggage` is made at that spot, its owner is set to the player's UUID (text form), `restoreFromStack(stack)` gives it the contents and name, it is added to the world, and the stack count goes down by one. The stack is returned. No check for a block in the way: classic, kept.
- Durability: none. Max stack 1 means it cannot be stacked.

## luggage_mob (entity)

### luggage_mob: shape, speed, owner
- Class `EntityLuggage` (extends `EntityTameable`, implements the inventory provider and the spawn-data interface).
- Size 0.5 x 0.5 (`func_70105_a(0.5F, 0.5F)`). Height a rider sits at: 0.825 (`func_70042_X`; when a rider is possible is not checked here).
- AI move speed 0.7 (`func_70659_e(0.7F)`). Two navigator flags set to true (`func_70661_as().func_75491_a(true)` and `func_75495_e(true)`: names not checked).
- Owner: set by the item (text UUID of the player). Breeding: none (`func_90011_a` returns null: no child).
- Never despawns: the despawn checks return "no despawn required" and "cannot despawn" (`func_70650_aV` true, the protected `func_70692_ba` false). Port: persistence required on the mob, which cannot be cleared.
- Health: `setHealth` (`func_70606_j`) is empty. Damage does not lower the health; the invulnerable flag (`func_85032_ar`, returns true) is set. Lightning (`func_70077_a`) does not call the base class; it only changes the form.
- Sitting flag set to true in the constructor (`func_70903_f(true)`). If that is the tameable's "sit" setter, the vanilla follow task does not run while sitting. Open question 1.
- Steps: plays `openblocks:luggage.walk` at volume 0.3 and pitch 0.7 to 1.2 on each step (`func_145780_a`, playStepSound).
- Ticks (`func_70636_d`, every tick, both sides): on the client, when the synced inventory size (data watcher slot 18) differs from its inventory, the inventory is rebuilt with the new size. On both sides `lastSound` counts up by one each tick (no cap: wraps only after 2^31 ticks, harmless).

### luggage_mob: inventory
- One `GenericInventory` named `luggage`, 27 slots normal (3 rows of 9), 54 slots special (6 rows of 9). Accepts any item. Usable by a player who is alive and within 8 blocks (`player.getDistanceSq < 64`, `func_70300_a`).
- Size goes to the synced data (slot 18) on the server, so the client sees it: `setSpecial()` copies the old contents into the new 54-slot inventory and writes the new size.
- `isSpecial()`: on the client, inventory size above 27; on the server, the flag.
- Spawn data (`writeSpawnData` / `readSpawnData`): one int, the inventory size; the client builds the inventory from it at spawn.

### luggage_mob: special form
- Lightning (`func_70077_a`, `onStruckByLightning`): calls `setSpecial()`, once per strike, and nothing else (no damage, no fire check by this class).
- The special form has: a 54-slot inventory; the special body texture `textures/models/luggage_special.png` instead of `luggage.png`; a blue tint on the body, `(0.6 + 0.4 * a, 0.6 + 0.4 * a, 1.0)` with `a = |sin((age + partial tick) * 0.05)|`; and the creeper armour overlay on render pass 1 (see the renderer).
- Special is kept in the save (`shiny` flag) and comes back on load; the load calls `setSpecial()` before it reads the contents.

### luggage_mob: saving
- Writes (`func_70014_b`, writeEntityToNBT): `shiny` (the special flag), the inventory (`writeToNBT`: its item list and size), and `ItemTag` when the item tag is set (the extra NBT the item carried in; see the item form).
- Reads (`func_70037_a`, readEntityFromNBT): `shiny` first (calls `setSpecial()`), then the inventory, then `ItemTag` (null when the key is absent).
- Port: the save writes the same three things; the inventory size is 54 when `shiny` is set.

### luggage_mob: plain click (screen) and sneak click (pick up)
- `func_70085_c` (`interact`), per click, not dead:
  - Held item is a name tag: returns false at once, so the name tag names the luggage (vanilla naming). Port: the name-tag use passes through.
  - Client, sneak held: 50 `portal` particles at the top of the mob, spread over its width, falling at -1 in y (`spawnPickupParticles`). Client, no sneak: nothing.
  - Server, sneak held: makes the item (below) and adds it to the player's inventory (`addItemStackToInventory`). The mob is removed only when the whole item fits (one stack of one: all or nothing). Plays `random.pop` at volume 0.5 and pitch 0.9 to 1.0 on every sneak click, fit or not.
  - Server, no sneak: plays `random.chestopen` at volume 0.5 and pitch 0.9 to 1.0, then opens the screen (the GUI id `luggage`, with the mob's entity id).
  - Returns true in every case except the name tag, so the click is used up.
- Dupe check: the item is a copy taken from the inventory before removal, the mob is removed only after the copy is in the inventory, and a copy that does not fit is thrown away with the mob kept. No duplicate.
- Creative middle-click (`getPickedResult`, `entity_pick_result`): gives the same item as a sneak pick, without removing the mob. Creative only (vanilla's entity pick is creative only). Kept.

### luggage_mob: item form (both ways)
- Mob to item (`convertToItem`, private): a new `luggage` item; its tag is a copy of `ItemTag` (or empty) with the inventory written in (`writeToNBT`); a custom name on the mob becomes the item's custom name. Always has a tag, even when empty: this matters to the drop handler.
- Item to mob (`restoreFromStack`, public, called by the item's use): reads the inventory from the stack tag; when it holds more than 27 slots the mob becomes special; keeps the rest of the tag (minus `size` and `Items`) as `ItemTag` (null when nothing is left); a custom name on the stack becomes the mob's name.
- Round trip: contents, the extra tag and the name survive a mob-to-item-to-mob cycle. The special form survives too, from the inventory size.

## Screen

### screen (GuiLuggage, ContainerLuggage)
- The screen opens on the server through the GUI handler (case `luggage`): the entity with the id sent is looked up in the world; if it is a luggage the container is made, else no screen.
- Container (`ContainerLuggage`): the mob's inventory as a grid of 9 columns at (8, 18); the player's inventory at y 85 (normal, 27 slots) or y 139 (special, 54 slots). The player's hotbar follows the inventory grid (base's helper).
- Valid for the player while the mob is alive and the player is within 8 blocks (`func_75145_c`).
- Screen size: width 176; height 167 (normal, 3 rows) or 221 (special, 6 rows).
- Title: the mob's custom name if it has one, else the lang key `openblocks.gui.luggage` (the lang text is in the jar's `en_US.lang`, not read here; base copies it).
- Server decides every slot change; the client draws. No extra buttons, no tabs.

## Model and renderers

### model (ModelLuggage)
- Texture size 128 x 64. Coordinates in 1/16 block; the model origin is the mob's feet.
- Body: box 16 x 7 x 8 at (-8, 0, -4) from the point (0, 13, 0), texture offset (0, 0).
- Lid: box 16 x 2 x 8 at (-8, -2, -8) from the point (0, 13, 4), texture offset (0, 23). Its pitch while walking: `min(0, cos(walk * 0.6662) * 1.4 * speed)`, so the lid only lifts, never drops below the body.
- Legs: a 1 x 4 x 1 box, texture offset (0, 41), drawn 21 times: x from -6 to 6 in steps of 2 and z from -2 to 2 in steps of 2 (a 7 x 3 grid) at height 20. Each leg's pitch is `cos(walk + x * z * 0.6662) * 1.4 * speed`.
- Mirror flag set on all three parts (`field_78809_i`: true), no other rotation.

### entity renderer (EntityLuggageRenderer)
- Shadow radius 0.5. Model: the luggage model above.
- Texture: `openblocks:textures/models/luggage.png` normal, `luggage_special.png` special.
- Special form, pass 1 only when special and the mob has an owner name (`func_152113_b`, name not checked): draws the creeper armour texture `textures/entity/creeper/creeper_armor.png` over the body with the model again, scrolled by `age * 0.01` in x and y, grey 0.5 colour, additive blend, lighting off. Pass 2 restores the state. Other passes: none.
- Tint of the body when special: see the special form.
- No extra render passes (`func_77035_b` returns -1).

### item renderer (ItemRendererLuggage)
- Draws every item type (handle and helper both true): the mob model in the item's place, translated by 0.5 in x and z, with a fresh mob whose inventory is cleared to 27 slots and then read from the stack's tag. The lightmap is turned off after the draw.
- So the item never has a flat icon: it is the 3D bag in every place (hand, slot, ground).
- The special look of the item depends on the size its tag gives after the read (not checked here: the inventory's read is not in this dump).

## AI

### follow owner (vanilla task, priority 2)
- `EntityAIFollowOwner(this, moveSpeed, 10.0F, 2.0F)`: the arguments give a start distance of 10 blocks and a stop distance of 2 blocks, at the mob's AI move speed (0.7).
- The task is vanilla 1.7.10 (`EntityAIFollowOwner`, not in this dump): its teleport to the owner when far is not checked here. Open question 2.

### swim (vanilla task, priority 1)
- `EntityAISwimming`: floats in water. Vanilla, nothing to port beyond the task.

### collect items (`EntityAICollectItem`, priority 3, `luggage/collect`)
- Starts only when the navigator is idle (no path).
- Search: the luggage's box grown by 1 and then by 10 on each side, so 11 blocks each way (a 23 x 23 x 23 region, bounded).
- Candidates: an item entity that is alive, on the ground (`onGround`), not in water, and that the inventory takes at least part of (`testInventoryInsertion > 0`). The closest wins; the first found wins a tie.
- Moves to the item's position at path speed 0.4.
- Continues while the luggage is alive, its path is not idle and the target is alive.
- Each tick within 1.0 block of the target (server only): inserts the item's stack into the inventory (`insertItemIntoInventory`, partial inserts allowed; the rest stays on the ground). When anything went in: a sound if more than 15 ticks passed since the last one (`openblocks:luggage.eat.food` for food, `openblocks:luggage.eat.item` otherwise; volume 0.5; pitch 1.0 + random * 0.2), then `lastSound` is reset to 0. When the stack is empty the item entity is removed.
- Stop: the path stops and the target clears.
- Takes any item, including other players' drops and another luggage item (a luggage can hold a luggage). Bounded: one search per tick, 23^3 region.

## Drop handler (`LuggageDropHandler`, only when the item exists)

- A dropped item whose stack is a luggage with a tag (`hasTagCompound`) is made invulnerable on joining the world (`EntityUtils.setEntityInvulnerable(entity, true)`): fire, lava and explosions do not hurt it.
- When it would expire (the default 6000 ticks, `ItemExpireEvent`), the same stacks get 19880127 extra ticks and the expiry is cancelled. Each expiry adds another 19880127 ticks (about 11.5 days at 20 ticks a second): effectively never.
- A new luggage from a recipe has no tag, so it expires like any item. Any luggage made from a mob has a tag (the item form always writes one), so it is kept.
- Port: the invulnerable flag is set (host `entity_set_invulnerable`). The join check has no engine hook (see Hooks). The expiry cannot be cancelled or extended (`item_expire` only listens). Gap: follow-up to horizon.

## Recipes

| Output | Config.java | Inputs |
|---|---|---|
| luggage x1 | 653-654 | shaped `sds / scs / sss`: `c:rods/wooden`, `c:gems/diamond`, `c:chests/wooden` |

The mob has no recipe. Its item is the only way to get it (and the mob's spawn is by the item only).

## Hazards

- Lightning makes the mob special and never reverts. Classic, kept.
- The mob cannot be killed by damage or by lightning's damage; the only exits are the sneak pick (to the item) and whatever removes entities outside damage (void, `/kill`: not checked). Not a dupe: an unpicked mob keeps its contents.
- Creative middle-click gives a copy of the contents while the mob keeps them. Creative only, as vanilla's entity pick. Not a survival dupe; the conductor should know.
- Items are held by any luggage in range: other players' drops end up inside the bag. Classic, kept.
- Luggage placed on a block in the way is not checked: it is spawned in place (classic, kept).
- The collect search, the follow task and the lightning are all bounded; no recursion; nested luggage is data, not a loop.

## Hooks and engine features (`make hook-find`)

| Need | Hook or host call |
|---|---|
| Entity kind with goals (follow, swim, collect) | `entity_part_with_state` (registrar: each mob keeps its own `P::Data`), its `register_goals` |
| Goal add and remove | `mob_add_goal`, `mob_remove_goal` (host) |
| Persistence (never despawn) | `mob_set_persistence_required` (host; cannot clear) |
| Invulnerable, no damage | `living_incoming_damage` (hook server cancel) for the damage; `living_set_health` (host) |
| Invulnerable item (drop protection) | `entity_set_invulnerable` (host, on the item entity) |
| Lightning on the mob | `entity_struck_by_lightning` (hook server cancel; before the bolt hits) |
| Right click on the mob | `entity_interact` (hook both replace), `entity_interact_specific` (hook server cancel, with the point) |
| Name tag passes through | the same hook: returns without handling when the held item is a name tag |
| Open the screen on the mob | `player_open_mod_menu` (host, with the mob's id), `player_back_mod_menu_slots` (for storage that is not a block entity) |
| Entity's inventory slots | `entity_container_size` (host ItemsBackend) |
| Sneak state of the player | `entity_is_shift_key_down` (host), `player_set_sneaking` (host, not needed) |
| Put the item in the player's inventory | the item's own add and the player's inventory host (not checked: name not in this dump) |
| Item right click in the air | `use_item` (item part) |
| Spawn the mob from the item | `level_spawn_entity` (host) |
| Owner of the mob | `living_owner` (host read) only; no set. Gap, see below |
| Tame flag | `living_set_tamed` (host) |
| Sounds on each step | `entity_footstep` (hook client cancel, play a replacement) |
| Pickup particles | `level_send_particles` (host) |
| Item stack from the mob (middle click) | `entity_pick_result` (host) |
| Stack's tag (the item's extra data) | the item's data components (engine) |
| Entity save and load of mod data | `entity_part_with_state` (typed state saved with the entity; the save hook name not checked) |
| Entity renderer and layers (the creeper overlay) | `register_entity_renderers` (client), `register_entity_layers` (client), `living_model_posed` (client) |
| Item model (draw the mob in the item's place) | `register_special_model_renderer` (client) |
| Item entity expiry | `item_expire` (listen only: cannot cancel or extend). Gap |
| Item joins the world | no hook found: `make hook-find` "item join" gave nothing. Gap |

Gaps (follow-ups to horizon):
1. Item expiry: cancel it or extend the item's lifetime (the `ItemExpireEvent` cancel and extra life). The drop handler needs it.
2. Item join: a hook when a dropped item enters the level, to set its invulnerable flag at once.
3. Owner set: a host call to set a tameable's owner (`living_owner` is read only). The item sets the owner on spawn.

## Names not checked (not in `openblocks.names.md`)

Not read by name here; the port uses the behaviour, and the names are checked before a ticket codes them:
- `func_70657_f(0.0F)`, `func_110163_bv()`, `func_70903_f(true)`, `func_70661_as` flag setters, `func_152115_b` (owner set), `func_152113_b` (owner read), `func_94057_bL` / `func_94058_c` (custom name read and write), `func_82837_s` / `func_82833_r` (item name).
- `func_85032_ar` (returns true: read as invulnerable), `func_70650_aV` and `func_70692_ba` (no-despawn pair).
- `func_70042_X` (mount height 0.825).
- `ItemDistribution.testInventoryInsertion` and `insertItemIntoInventory`, `GenericInventory.readFromNBT` / `writeToNBT` (the `size` and `Items` keys: read from the code that removes them, the library is not in this dump).
- Vanilla sounds `random.pop`, `random.chestopen`, and the particle `portal` (their port ids are not in the table).
- The follow task's teleport (vanilla class).

## For base

Shared files that base owns (the data tickets do not edit them):
- `en_us.json`: `luggage` display name (the lang text of the jar's `en_US.lang`, base copies it); the screen title key `openblocks.gui.luggage`; the mob's name "Luggage" (the registry name; the display text from the lang, not read here).
- Creative tab OpenBlocks: the item `luggage` (one entry, stack size 1).
- `mods/openblocks/asset-map.json`: textures `luggage.png`, `luggage_special.png`, `textures/entity/creeper/creeper_armor.png` (vanilla path, the port's copy), the item's own texture (the default name `luggage`, not checked in the jar), and the sounds `openblocks:luggage.walk`, `openblocks:luggage.eat.food`, `openblocks:luggage.eat.item`.
- Tags: the recipe's inputs use `c:rods/wooden`, `c:gems/diamond`, `c:chests/wooden` (base's tag rules).

## Open questions

1. `func_70903_f(true)` in the constructor: if it is the tameable's sit setter, the vanilla follow task does not run while sitting, which would stop the following the mob is meant to do. Check the vanilla name before the follow task is coded; the port follows its owner by the vanilla rule.
2. The follow task's teleport: vanilla 1.7.10 `EntityAIFollowOwner` is not in this dump. Its distance and teleport rule is "not checked"; the port states it after checking the vanilla class.
3. Sound and particle ids: the port's ids for `random.pop`, `random.chestopen` and `portal` are base's choice.
4. The item's special look (inventory size from the stack tag): depends on `GenericInventory.readFromNBT`, not in this dump.

## Conductor's answers (they win over the open questions above)

- `func_70903_f(true)` is `setTamed(true)`, not sitting: the luggage follows its owner from the start.
- Never despawning, the invulnerable item and the owner: see "Engine features already found" in openblocks.names.md; no engine gap.
- In the game the mob's id is `openblocks:luggage_mob`; the item keeps `openblocks:luggage`.

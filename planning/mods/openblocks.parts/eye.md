# OpenBlocks: group `eye` (part eye)

The golden eye: one item (`golden_eye`, `ItemGoldenEye`), one entity that flies from it (`golden_eye`, `EntityGoldenEye`, entity id 707), one recipe that recharges it (`golden_eye_recharge_recipe`, `GoldenEyeRechargeRecipe`, id `openblocks:golden_eye_recharge`). No block, no block entity, no screen. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`:

- `common/item/ItemGoldenEye.java` (27-131)
- `common/entity/EntityGoldenEye.java` (13-107)
- `client/renderer/entity/EntityGoldenEyeRenderer.java` (14-35)
- `common/recipe/GoldenEyeRechargeRecipe.java` (13-67)
- `common/entity/EntitySmoothMove.java` (9-99, the base class; its smoother is crane's code, see Flight)
- The structure lookup is in OpenModsLib: `openmods/world/StructureRegistry.java` (`getNearestStructures` 139-157, `visitStructures` 114-126, `identifyStructure` 128-137), under `assets/decompiled/OpenModsLib-1.7.10-0.10.1`.

The eye part is the only owner of these four classes. Its settings: `eyeDebug` (base's table, `debug/goldenEyeDebug`, default false: a chat line when a structure is learned) and `golden_eye.structures` (new, see Settings).

## Engine features already found

- A right click in the air: `use_item` (both sides, the server decides). Sneaking on the server: `player_is_secondary_use_active`.
- The tooltip lines of the item: `tooltip` (item part, client).
- The stored structure name and the eye's damage on the stack: `rekkit_hooks::bridge::{custom_data, set_custom_data}` (the tag `Structure`), the stack's damage through the item's durability (see Open questions for the setter).
- The nearest structure of a kind: `level_find_nearest_structure` (an id or `#tag`, a radius in chunks, server).
- The flying entity: `declare_general_entity` (registrar), `level_spawn_entity` (server spawn), `general_entity_tick` (server tick of the entity row), `entity_move_self` (collision-resolved move by a delta: the smoother), `entity_teleport_to` (the snap), `entity_set_velocity`, `entity_bounding_box`, `entity_set_render_bounding_box`, `entity_remove` (reason `Discarded`), `entity_nbt` / `entity_merge_nbt` (its saved stack).
- The dropped item at the end: `level_spawn_item` (an item entity at a point, server).
- The sound at the entity: `level_play_sound` and `level_play_seeded_sound` (host, the players in range; the entity's position as the point).
- The drawing: `register_entity_renderers` (client, the renderer of the type) and the item's icon as a flat sprite.
- The recharge: `register_crafting_recipe_serializer` (registrar, a crafting kind), the recipe sorter entry `openblocks:golden_eye_recharge`.
- The creative tab's two stacks: `build_creative_mode_tab_contents` (client collect), through base's tab.
- Unloads and ends: `entity_leave_level` (server listen; the entity leaves for any reason), `server_stopping` / `server_stopped`, `player_changed_dimension`.

## Items

### golden_eye (class `ItemGoldenEye`)

- Registered as `goldenEye` (unlocalized `golden_eye`), texture `golden_eye` (`Items 594` in the registration), creative tab `OpenBlocks` (base's place). Stack size 1. Max damage 100 (its durability; the bar shows the damage).
- Creative tab: two stacks, damage 0 (a full eye) and damage 100 (used up).
- Damage 100 means no more flights. A recharge adds 10 per pearl, up to 0 (the recipe).
- Stored data: the `Structure` tag, the name of the structure the eye learned. Absent until a learn finds one.

#### Right click (`onItemRightClick`, 37-48, server only; the player is an `EntityPlayerMP`)

- Sneaking: `tryLearnStructure` (50-81). One search of the structure list (see Settings) around the player. The nearest by squared distance is stored in `Structure`, replacing any earlier one. Nothing found: nothing happens (no tag, no message; with `eyeDebug` a debug chat line). The item stays in the hand.
- Not sneaking: `trySpawnEntity` (83-116). Needs damage under 100 and a `Structure` tag. Then one search for the stored structure around the player: if it is found (the stored name is still the nearest of its kind, as the Java asks the same map), the damage goes up by 1 (written before the entity copies the stack), an `EntityGoldenEye` is spawned holding a copy of the stack, the sound `random.bow` plays at the player with volume 0.5 and pitch `0.4 / (rand * 0.4 + 0.8)`, and the hand's stack is set to size 0 (the eye leaves the hand, the entity keeps the copy). It returns true (the use is consumed).
- Not found, or no tag, or damage 100: nothing happens; the eye stays in the hand.
- The client returns the stack unchanged (the server decides).

#### Structure list (the port's version of "every structure of the dimension")

The original takes the nearest instance of every structure generator of the dimension (villages, strongholds, mineshafts, temples, and the Nether fortress), by squared distance from the player. The port's list is the setting `golden_eye.structures` (default below). One click asks the engine once for each entry (at most eight searches, each `level_find_nearest_structure` with radius 100 chunks, as `/locate`) and keeps the nearest by squared distance. A click is never a per-tick search. None found: the click does nothing.

The eye stores the entry of the list that won (for example `#minecraft:village`), and the tooltip says only `Locked`, without a name.

#### Tooltip (`addInformation`, 125-130)

- With `Structure` set: one line, the lock text `openblocks.misc.locked` with the stored entry's name (the lang text is copied by base; its wording is not checked here).
- Without `Structure`: no line.

#### Recharge (see Recipes)

The eye's damage is the only thing a recharge changes. The `Structure` tag is kept by the recipe's copy.

### Settings

- `golden_eye.structures`: list of structure ids and `#tags`, default `#minecraft:village`, `minecraft:stronghold`, `#minecraft:mineshaft`, `minecraft:desert_pyramid`, `minecraft:jungle_pyramid`, `minecraft:swamp_hut`, `minecraft:fortress`. Not in the Java (the Java's list is the generators of the dimension); the port's choice, from the conductor.
- `eyeDebug` (base's table): debug chat for every structure found on a learn, and on a throw that found its structure, default false.

## Entities

### golden_eye (class `EntityGoldenEye`, extends `EntitySmoothMove`, entity id 707)

- Declared as a general entity of the mod (`declare_general_entity`, the path `golden_eye`). Size 0.02 (the box).
- Built from the item's stack (its `SpawningItem` compound: the stack with its damage and its `Structure` tag). The stack is the only saved field. Its target is not saved.
- Life: `timeToLive` 60 ticks, not saved; the entity is removed on the 62nd tick. On the server, the end drops one item (`level_spawn_item`) holding the stack (a copy with the damage). The drop is the end of the eye's life: it is never lost.

#### Where it goes (`targetStructure`, 77-101)

- Spawn point: 0.75 blocks in front of the owner (`-sin`, `cos` of the owner's yaw), at the owner's y + 1.62 minus `yOffset`.
- The structure's position comes from the search made by the throw.
- Horizontal distance from the owner to the structure under 16 blocks: the target is the owner's x and z, the start height (owner y + 1.62 - yOffset) minus 4, pitch 90 (the eye goes down).
- Otherwise: the target is the owner's x and z plus 6 blocks toward the structure, yaw toward it; y is the start height in both cases (minus 4 when near). The target's y is not in the notes: the entity ticket reads `EntityGoldenEye#targetStructure` (lines 77-101) once for it.
- The target is set by the server only. After a reload there is no target (not saved).

#### Time and end (the server tick)

- Each tick: the smoother (see Flight) moves the eye toward its target.
- At the 62nd tick, or as soon as the entity has no target after a reload, or when its owner is gone: the eye drops one item at its place (the stack copy) and is removed. The conductor's decision: after a reload the eye drops as its item at once, as the original does.
- Every other end leaves exactly one item too: a player who changes dimension, the chunk unloading, the server stopping (`server_stopping`), the entity leaving the level for any reason (`entity_leave_level`). The ends that remove the entity without the drop (an entity removed by a command or a kill) are the same end: drop, then remove.
- Sound: the `random.bow` sound was played when it was thrown (the item), not at the end.

### Flight

The smoother is the one in crane's `EntitySmoothMove` (`MoveSmoother`). The eye uses it as a small copy in `src/eye/flight.rs` (pure Rust), because the crane part has no ticket for it yet; when crane gets one, the eye uses that and this copy goes. Numbers:

- Server: damp 0.5, cutoff 5.0 blocks, snap (teleport to the target) above 128.0 blocks, minimal 0.01 (snap and zero velocity under it).
- Client (the drawing side only): damp 0.25, cutoff 1.0, snap 8.0, minimal 0.01.
- Each tick: the position moves with collision (`entity_move_self`) by motion + clamped delta * damp; the result is never stored in the motion fields, so no speed builds up: each tick covers half of the way left, at most 2.5 blocks. No drag, no velocity cap: the speed is bounded by the cutoff and snap (the conductor's decision, no extra guard).

## Recipes

### golden_eye_recharge_recipe (class `GoldenEyeRechargeRecipe`, id `openblocks:golden_eye_recharge`)

- Shapeless: one golden eye (any damage) plus one or more ender pearls (`Items.field_151079_bi`, `minecraft:ender_pearl`).
- Valid when the eye's damage minus 10 times the pearls is at least 0.
- Result: a copy of the eye with damage minus 10 for each pearl. The `Structure` tag is kept.
- Registered as a crafting kind (`register_crafting_recipe_serializer`) in the recipe sorter.

### The crafted eye, used up (from the merged outline, `openblocks.md` Recipes)

- Shaped: 8 gold nuggets (`c:nuggets/gold`) around one ender eye (`field_151061_bv`, `minecraft:ender_eye`), one eye with damage 100 out: used up, it has to be charged with ender pearls first (Config.java 782-786).

## Drawing

- `EntityGoldenEyeRenderer` (14-35): the eye's icon 0 (the item's sprite) drawn flat, 13 by 13, scale 1/6. Its yaw and pitch are interpolated between the ticks. The texture is the block atlas. Rendering draws the item's sprite at the entity's position; no model.
- The client's copy moves with the client smoother (the constants above).

## Hooks

| Piece | Java | Hook (kind) | Side |
|---|---|---|---|
| Right click in the air, sneak check | `ItemGoldenEye#onItemRightClick` | `use_item` (item), `player_is_secondary_use_active` | server |
| Learn the nearest structure of the list | `tryLearnStructure` | `level_find_nearest_structure` (once per list entry) | server |
| Throw: the same check, the spawn | `trySpawnEntity` | `level_find_nearest_structure`, `level_spawn_entity` | server |
| Throw sound | `playSoundAtEntity` | `level_play_sound` (or `level_play_seeded_sound`) | server |
| Tooltip | `addInformation` | `tooltip` (item) | client |
| Structure tag, damage | the NBT | `custom_data`, `set_custom_data` | both |
| Max stack 1, max damage 100 | `ItemGoldenEye` constructor | `items` (the item's declaration) | both |
| Creative stacks | the tab | `build_creative_mode_tab_contents` | client |
| The flying entity | `EntityGoldenEye` | `declare_general_entity`, `general_entity_tick`, `entity_move_self`, `entity_teleport_to`, `entity_set_velocity`, `entity_remove` | server |
| Its box (size 0.02) | `setSize` 0.02 | `declare_general_entity` (the size), `entity_set_render_bounding_box` (the draw box) | both |
| The end's drop | `setDead`, `dropItem` | `level_spawn_item` | server |
| Drawing | `EntityGoldenEyeRenderer` | `register_entity_renderers` | client |
| Recharge | `GoldenEyeRechargeRecipe` | `register_crafting_recipe_serializer` | both |

## For base

- Display names, from the jar's lang file (copied by base-content, not checked here): the item `Golden Eye`, the recipe's name as shown in the book (lang not checked).
- Lang key `openblocks.misc.locked` (the tooltip line, text not checked).
- Creative tab: `OpenBlocks` (base's place). Two stacks of the item: damage 0 and damage 100.
- Texture: the item's sprite `golden_eye` (texture name `golden_eye`; the file path in the jar not checked). The flying eye draws the same sprite.
- Sound: `random.bow` (a vanilla sound; the port's sound id not checked).
- Recipe tags: `c:nuggets/gold` (the names file).

## Open questions

- The eye's damage: the port writes it through the item's durability (the damage of the stack). The engine's setter for the damage value is not checked (the hook search found only wear and the default durability). If no setter exists, the damage goes into the tag `Damage` and the item bar is drawn with `item_bar`. Engine gap to check before the code ticket.
- The radius for the structure search: 100 chunks (conductor's decision, as `/locate`).
- One click asks the list's entries one by one (at most eight searches). The conductor said one search per click; the port reads it as one click, eight engine calls, none per tick. Confirm.
- The eye's target y (`targetStructure` 77-101): not in these notes; the entity ticket reads it once.
- The lang texts (the name, the lock text, the recipe name) are not checked: base-content copies them.
- Crane's smoother: the eye keeps its own copy in `src/eye/flight.rs` until a crane ticket for `EntitySmoothMove` exists.
- The sound call: `level_play_sound` takes the players in range (16 blocks); the Java's `playSoundAtEntity` is the entity overload. Whether the port needs the entity overload is not checked.

## Conductor's answers (they win over the open questions above)

- Damage: `ItemStack::set_damage`. No engine gap.
- One click asks the list's entries one by one; then the item rests for 20 ticks (the engine's item cooldown), because each search may take long.
- The target: eye height; under 16 blocks of horizontal distance eye height minus 4 above the owner's own column, pitch 90; else 6 blocks toward the structure, yaw atan2(dx, dz). A distance of 0 counts as near (the Java divides by 0).
- The smoother is crane's (`crate::crane::smooth`, ticket `crane-smooth-move`); no copy.
- The client shows portal particles around the eye each tick.

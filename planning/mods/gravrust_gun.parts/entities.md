### Block in flight entity
`EntityBlock` (`gravrust_gun:block`). 0.925 x 0.925, fire immune, solid, can be picked and pushed; shadow radius 0.5 in the original; deferred, Horizon draws no shadow for declared general entities (follow-up horizon-declared-general). Tracked 160 blocks, every 5 ticks. The original's position is its middle; Horizon's is its feet, 0.4625 lower.
- **Made from a block** (`EntityBlock(world, i, j, k, dummy)`): copies block, state and block entity, empties the original's block entity so nothing spills, sets air. It starts with its feet on the block's floor, in the middle of the cell. `dummy` is only ever false here (Portal Gun, deferred).
- **Each tick** (`#j_`): age + 1; move by its velocity, with collision; if not held and age above 0: y velocity - 0.04, then the landing check; last, all velocity times 0.98, held or not.
- **Landing check** by `grabBlockMode`: 1 on the ground; 2 touching anything; 3 always. x and z velocity times 0.7. The cell is the floor of its middle. A moving piston there: wait. Else the entity goes, and:
  - the cell can take the block (its content is replaceable and the block may stand there) and does not hold the same block: placed with its state and block entity;
  - else one item of the block drops, and an inventory's contents spill: stacks in lots of 10 to 30, each 0.1 to 0.9 into the cell, velocity gaussian times 0.05, y + 0.2, components kept.
- It goes without a drop below y -500 or if its block no longer exists.
- Saves `block`, `meta`, `tileEntity`; not its age, so after a reload it starts at 0 and is held by no one.

### Block in flight on Horizon
- `declare_general_entity("block", GeneralEntityCategory::Misc, 0.925, 0.925, GeneralSavePolicy::Save, true, 10, 5, 1, &[])`, then `set_general_entity_pickable` and `set_general_entity_collidable`, both true. 10 chunks is the original's 160 blocks.
- A general entity does not move by itself: the part's `general_entity_tick` moves it with `entity_displace(entity, velocity, cause)`. What it returns, against what was asked, tells what it touched: less on y while falling is "on the ground", less on any axis is "touching".
- State in two places. `entity_part_with_state` (server only, it must not sync): age, block entity data. An `AttachmentType` with a codec and `sync: true`: the block state, which reaches the renderer on the client through `register_entity_render_state_modifiers`.
- Taking a block, in one call: `block_entity_data`, `level_remove_block_entity`, `level_set_block` to air, `level_spawn_entity`, then the state. If the spawn fails, put block and data back.
- Setting it down: replaceable is `#minecraft:replaceable` (or air), standing is `level_can_survive`; `level_set_block`, then `block_entity_replace_data`. `entity_discard` comes first, and the data is used once.
- Modern states: half of a double chest is taken as `type=single` (the other half becomes single by its neighbour update). A waterlogged block leaves its water behind and is taken dry.
- Contents to spill are the `Items` of the block entity data, with `level_spawn_item_with_motion`. A chest whose loot is not rolled yet has `LootTable` (and `LootTableSeed`) in place of `Items`: when it cannot be placed, roll that with `level_roll_loot` first and spill the result (decided). Placed, it keeps its table unrolled. All other data (a spawner's mob, a machine's state) is kept when placed.
- It has no health, so nothing burns or hurts it. `/kill` and `/tp` do nothing to it (`planning/harness.md`): tests wait for it to land.
- Drawing it (`RenderBlock`) is the `blocks` part's.

### Targeting
`EntityHelper#getEntityLook(living, range)`, `#getPosition`, `#rayTrace`. From the eyes along the look. The clip against blocks uses their outline, so tall grass and torches stop it too, and passes through fluids. An entity counts only nearer than the block hit, with its box grown by its collision border.
- Only entities that can be picked. Candidates come from the ray's box grown by 1.
- An entity whose box the eyes are inside is at distance 0. In the original a later entity in the list then replaces it; the port takes the nearest.
- The result is an entity, a block or nothing, and the caller must tell "nothing" (starts the pull) from "a block that cannot be taken" (does nothing).
- `#canGrab`: never paintings, the ender dragon or its parts. Players only with `grabablePlayers` 1, and also subject to `grabEntityMode`. A block in flight always. Others with mode 1; only living ones with mode 2.
- `#isLookingAtMoon` is called by nothing in this mod: not ported.
- **Horizon**: `level_clip_typed` (outline, no fluids), then `level_ray_trace_entities` with the holder excluded, plus `level_entities_in` around the eyes for boxes the ray starts in.

### Which blocks the gun takes
`EntityHelper#tryGrab`. All must hold; the distance pull (2.5) uses the first two as well (decided: the same lists and hardness rule as a near pick up).
1. Hardness 0 or more.
2. The lists: with `grabBlockWhitelist` 0 a listed block is refused; with 1 only a listed one is taken. `#gravrust_gun:cannot_grab` always refuses, also with the whitelist.
3. A zombie also needs `mobGriefing` (for blocks only, not for entities).
4. Its shape: a normal full cube (`block_state_solid_render`); or in `#gravrust_gun:chest_type` with `grabChestTypeAllowed` 1; or in `#gravrust_gun:grabable_shapes`.

Tags (ours, a pack may extend them):

| Tag | Holds |
|---|---|
| `gravrust_gun:chest_type` | chest, trapped chest, ender chest (decided) |
| `gravrust_gun:grabable_shapes` | glass (plain only, decided), glowstone, cake, TNT, ice, `#minecraft:slabs`, `#minecraft:anvil` |
| `gravrust_gun:pullable_shapes` | glass, glowstone, cake, TNT: the distance pull's shorter list |
| `gravrust_gun:cannot_grab` | empty, for other mods |

### Picking up
`EntityHelper#tryGrab(living, isGun)`. Range 4 for both guns. The use key's press calls it when nothing is held.
- Nothing hit: a player joins the pulling list (once) and nothing else happens. A zombie does nothing.
- A block that passes the rules above, then fuel, then it becomes a `block` entity and is held.
- An entity: not the holder's mount or rider, and `canGrab`; then fuel; then it is held. If it rides something, the thing it rides is held (one level up, not checked with `canGrab`).
- Fuel is taken only when everything else passed. Then `pickup` (0.3, 1) at the holder. A failure is silent (decided: `fail` stays silent as the original).

### Launching
`EntityHelper#tryThrow(living, isGun)`.
- Fuel first, 3 times the amount, also with no target; without it nothing happens. Then `fire` (0.3, 1), always.
- Target: what is held (let go first), else an entity looked at within 10 blocks (15 supercharged) that `canGrab`. A block that is not held stays.
- Added to its velocity: x, z `(target - holder) * 0.3 * P / d`, `P` 10, supercharged 12; y `(middle of its box - eyes) * 0.52`. `d` is the distance between the two positions, at least 3.
- A player is sent the new velocity. A creeper notes which gun threw it. A fireball's acceleration becomes velocity / 8, y / 8 - 0.03.
- It joins the thrown list (2.8), with its speed and thrower, only if it is touching nothing at that moment. A mob standing on the ground when it is launched therefore neither hurts nor explodes; one that was held in the air does.
- **Horizon**: `entity_push`; for players `player_set_velocity` with the sum. Touching: `entity_on_ground`, and for living things `entity_horizontal_collision` and `entity_vertical_collision`.

### Fuel counting
`EntityHelper#hasFuel`, `#consumeInventoryItem`. Counts one item over the main inventory (hotbar included, not armour or offhand), adding stacks up; takes it from the first slots on, and takes nothing if there is not enough. An amount of 0 or less always succeeds.
- Default: fuel off, everything free. On: glowstone dust (`up.aT`), 1 for a pick up, 3 for a launch. With `customFuel` 1: `customFuelAmount` (1) of `customFuelId`, whose default is redstone (`up.aC`), and 3 times that for a launch.
- Zombies never need fuel.
- Decided: with fuel on, creative players and all players under `keepInventory` use the gun free (the original refuses them, 2.13).

### Hook modules
`mods/gravrust_gun/hooks/src`. `entities-wiring` writes `lib.rs` first; every ticket that adds a hook to it comes after that one.

| Module | Holds |
|---|---|
| `settings.rs` | the grab and fuel options of 2.14 with their defaults, read through one function; the `other` part loads them from the file |
| `held.rs` | who holds what, the pulling list, the thrown list with speed and thrower, the creepers' gun; keyed by UUID, since a handle goes stale when an entity changes level |
| `targeting.rs` | Targeting |
| `flying_block.rs` | Block in flight |
| `gun.rs` | Which blocks the gun takes, Picking up, Launching |

Arithmetic and rules without a host (launch velocity, hold point, list rule, fuel count) are in the domain crate, `mods/gravrust_gun/src/rules.rs`.

### Engine proofs
Proved by `entities-wiring`, the first ticket to move an entity, with `held.rs` and a throwaway trigger that is removed again:
1. `entity_set_velocity` every tick to the hold point on a boat, a minecart, an item frame and primed TNT. It refuses what Horizon does not simulate; `entity_displace` names item frames as such. Fallback: `entity_teleport_to` (it refuses wall-mounted entities).
2. A fireball: does velocity set each tick hold it, and does it fly on along a new velocity after a launch? There is no call for its acceleration.
3. How smoothly a client sees a held pig, minecart and `block` entity move while the player turns. Renderers get the pose of this tick and the last, but `block` is only sent every 5 ticks: if that shows, declare it with interval 1.

What fails is a `horizon:` follow_up, with the kind of entity named.

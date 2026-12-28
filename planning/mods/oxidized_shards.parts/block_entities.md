### Soul cage block entity
- **Entity cap (the port's own, `planning/classic-bug-policy.md` 17):** a cage of tier 3 or more needs no player and its mobs never despawn, and those that walk out of the crowd box are no longer counted, so a cage left alone would fill the world until the game stops. A wave is lost (its tick not counted, as for a full crowd) while 200 or more living cage-made mobs are within 128 blocks of the cage, at any height. Counted only when a wave is due. Slimes and magma cubes that split off are not marked and not counted (accepted: something must kill the large ones first).
- **A lost wave costs a tick more.** `TESoulCage#g` returns before `count++` when no player is near (tiers 1 and 2) and when the crowd is full, so the next wave comes `delay + 1` ticks later. So it does when the kind does not exist. All three are asked before the signal: a tier 5 cage under a signal with a full crowd loses the tick too. Otherwise a wave stopped by the signal or by a bad place counts its tick.
- The mob whose room is tested is the mob that spawns: a slime or magma cube keeps the size it was tested with.
`TESoulCage`. Corrections and additions to 2.6, whose table is right. Every tick on the server:
- **Timer**: a wave each `delay` ticks (400, 200, 100, 100, 40 for tiers 1 to 5). Filling sets the counter to `delay`: the first wave is at once. A wave ends the wait whether or not any mob appeared.
- **Player**: tiers 1 and 2 need a player within 16 blocks of the cage's centre (the vanilla spawner's check). Without one the wave is lost, not kept back.
- **Per mob, in this order** (`mobCount` times): the crowd check, a position, the rules, the spawn. The crowd check is made again before each mob: a wave stops the moment the count reaches twice `mobCount`, so there are never more than that (4, 8, 8, 12, 12).
- **Crowd**: the cage's block box grown by 8 sideways and 4 up and down. It counts by class: only cage-made blazes, skeletons and zombies for those three, wild ones too for the rest, and a subclass counts for its parent: cave spiders for a spider cage, magma cubes for slime, mooshrooms for cow (not the other way round).
- **Position**: x and z are the block's **corner** plus `(random - random) * 4`; y is the cage's plus -1, 0 or 1; random yaw. One try per mob: a bad place loses that mob.
- **Rules**: "Soul cage spawn rules". Tier 5 with a redstone signal spawns nothing; the signal has no effect on tiers 1 to 4.
- **Spawn**: first setup (equipment) as for any spawner's mob, the mark, joins the world, level event 2004 at the cage, the puff at the mob. From tier 3 it never despawns.
- It ignores the dimension (only filling checks it), the `doMobSpawning` rule and the difficulty.
- **Saves** mob, special flag, `mobCount`, `delay`, tier and signal. The counter is written but never read back (`tier` is read from it, then overwritten): after a reload the full delay runs again.
- The signal is read on a neighbour's change (`BlockCage#a`) and when a shard fills the cage (`ItemShard#a`, line 65): "Soul cage signal".
- No inventory, no GUI, no sides, no energy.

### Soul cage spawn rules
What the original asks. `TESoulCage#g`: tiers 1 to 4 `mob.getCanSpawnHere()`, the mob's own rules; tier 5 the same **or** `TESoulCage#getCanSpawnHere`, which is only: no entity in the way in the mob's box, no block collision, no liquid. There is no class check in it.

**Horizon cannot be asked.** No host method runs `SpawnPlacements.checkSpawnRules`, `Mob.checkSpawnRules` or `Mob.checkSpawnObstruction` for a kind and place a mod chooses. `mob_spawn_placement_check` and `mob_spawn_position_check` only listen when the game itself asks (natural spawning, vanilla spawners), and `level_spawn_mob` says that no spawn rules apply. The mob it returns has already joined.

**Replacement**: the original's rules as our own table, in pure Rust, over reads Horizon has. Being 1.4.7's (monsters by light 0 to 7, not today's block light 0) it is closer to the original than asking the game would be. Those classes are vanilla's and not in our archives: the numbers are from knowledge of 1.4.7.

"Room" is the mob's box, feet at the position: no block collision, no liquid, no mob, player, boat, minecart, lit TNT or falling block in it. "Dark" is: sky light not above `nextInt(32)`, and light not above `nextInt(8)`, at the feet. "Light" is the larger of block light and the sky's light less the darkening of the hour and weather; "dark" alone takes a fixed 10 for a thunderstorm instead (`EntityMob#isValidLightLevel`). "Full light" is the same without any darkening (`World#getFullBlockLightValue`): animals spawn on open grass at night too. **The End has no sky light here:** 1.4.7's had none, today's has it at full strength, which would stop every enderman cage of tier 1 to 4 in the open. There the sky's light, darkened or full, reads 0.

| Mob | Rule |
|---|---|
| zombie, zombie villager, skeleton, wither skeleton, spider, cave spider, creeper, witch, enderman | room, dark |
| blaze | room, light 12 or less (11 in the Nether) |
| silverfish | room, light 12 or less or stone below, no player within 5 blocks |
| zombified piglin, magma cube | room, not peaceful; always a grown piglin without a chicken |
| ghast | room, not peaceful, 1 in 20 |
| slime | room, and either: swamp, y 51 to 69, 1 in 2, by the moon's fullness, light not above `nextInt(8)`; or: slime chunk, y below 40, 1 in 10. On peaceful only size 1. On a superflat world only 1 try in 4, before all this |
| bat | room, y below 63, 1 in 2, light not above `nextInt(4)`; from 20 October to 3 November no 1 in 2, and light not above `nextInt(7)` (the original by the computer's local date, the port by the UTC date: a mod gets no time zone; a few hours at each end) |
| sheep, cow, mooshroom, chicken, pig, wolf | room, grass block below, full light above 8 |
| ocelot | room, 2 in 3, y 63 or higher, grass block or leaves below |
| any other | room; dark if `entity_type_is_enemy`; grass and full light above 8 if `entity_type_is_animal` |

Reads: `entity_type_dimensions` (box; a slime or magma cube 1, 2 or 4 times 0.52, at random), `level_has_collisions`, `level_fluid_state` over the box's cells, `level_entities_in`, `level_brightness` for both layers, `level_get_sky_darken`, `level_difficulty`, `level_biome_at`, `chunk_is_slime_chunk`, `level_block_state`, `level_online_players`. The moon's fullness from the day time.

### Soul cage on Horizon
- `block_entity_ticks` and `block_entity_tick` for the timer; spawning only through the functions of "Cage mob functions" (`kind_for`, `counts_as`, `spawn`), after "Soul cage spawn rules" said yes. The three subclass pairs of the crowd are added by the cage.
- `level_level_event` 2004 at the cage; `entity_broadcast_event` 20 on the mob is the puff.
- `neighbor_changed` and `fill` read `level_has_neighbor_signal` and keep it in the block entity.
- The client needs the mob and tier (it never draws the special form, see *Soul cage look*): `block_entity_update_tag`, and `block_entity_sync` when filled.

### Soul cage look
- **The special flag is not drawn.** `TESoulCage#setMobType` (34-38) gives the spawner's renderer the plain name only: a wither skeleton cage shows a skeleton, a zombie villager cage a zombie. Kept.
`TESoulCage#g` on the client, and the vanilla spawner's renderer (vanilla, not in our archives). Only when filled, whether or not a player is near or a signal stops it:
- One smoke and one flame each tick at the same random point in the block, no speed: `block_entity_client_ticks`, `add_particle`.
- The mob spins inside: angle +4.5454545 a tick, drawn times 10 (45.45 degrees a tick, about 8 ticks a turn), between ticks interpolated. In order: to the block's bottom centre, up 0.4, turn about y, tilt -30 about x, down 0.4, scale 0.4375.
- Port: `block_entity_submit`, with `bake_layer("minecraft:zombie#main")` once per kind (it knows vanilla's layers), `keep_model`, and `kept_model` with the mob's vanilla texture, in the model's own frame (as `model_part` describes). A kind without a layer draws nothing.

### Soul forge block entity
- **The front stays lit** when the fuel ends in the tick that finishes a smelt: `TESoulForge#g` (123-124) does not redraw the block then, and the next tick lights new fuel if there is any and something to cook. Without them it goes dark a tick later. (Deliberate: with no input left the original forgot that redraw too, and its front looked lit until something else updated the block.)
`TESoulForge#g`, `#canCook`, `#burnFuel`, `#doBurnRecipe`. The recipes and times of section 7 are right. Two counters: fuel left (`burnTime`, of `currentItemBurnTime` 1600) and progress (`cookTime`, of the input's time).
- **Lighting**: at fuel 0, with a recipe whose output fits, it takes one `corrupted_essence`: fuel 1600. The tick that lights it cooks nothing; each tick after takes 1 fuel and adds 1 progress. A long smelt takes its next essence without a lost tick: a diamond is 8 essence exactly, 12801 ticks from cold.
- **Done**: at full progress, in the same tick: one input less, the output added, progress 0. When the fuel ends in that very tick, the next one relights: 8 iron ore an essence, 1601 ticks.
- Only the item counts, not its damage. The output must be the same item and fit in 64.
- **Input runs out**: progress to 0, the fuel burns on to waste. No new fuel is lit without an input.
- **Output full or another item in it**: progress to 0 at once (not held), the fuel burns on to waste, none is lit.
- **Fuel runs out**: progress to 0; the input stays, the essence already burnt is lost.
- **Fault**: another input put in by a swap keeps the progress; if that is past the new input's time (a diamond half done, then iron), it never finishes and burns fuel until the input is taken out. Port: progress above the input's time goes to 0. Nothing else changes.
- Saves the three slots, `burnTime`, `cookTime`, `currentItemBurnTime`, `itemCookTime`. The block shows lit while fuel is left.

### Soul forge sides
`TESoulForge` is a plain `IInventory` with no sided access: no face differs, whichever way it faces.

| Face | Takes | Gives | Energy, fluids |
|---|---|---|---|
| front, back, left, right, top, bottom | any item into any slot, in slot order: input, fuel, output | any slot, in the same order | none |

A pipe therefore fills the input first (essence too, if the input is empty), and one that takes out takes the input first. Limit 64 a slot.

### Soul forge GUI
- Shift-click asks the game's own furnace list, as the original did (`ContainerSoulForge#b`, 43). Today's list is longer than 1.4.7's, so for example stone goes to the input slot too, where the forge does nothing with it. Accepted: only stone bricks are left out.
`ContainerSoulForge`, `GUISoulForge`. 176 x 166 on vanilla's `gui/furnace.png`. "Soul Forge" at (60, 6), "Inventory" at (8, 72), both 0x404040, no shadow. Slots: input (56, 17), fuel (56, 53), output (116, 35); the player's at (8, 84) and (8, 142).

| Gauge | At | From | Size | Shows | Grows |
|---|---|---|---|---|---|
| flame | (56, 36) | (176, 0) | 14 x 14 | a store: fuel left of the last essence's 1600 | up; height `fuel * 12 / 1600 + 2`, its bottom edge fixed at y 50 |
| arrow | (79, 34) | (176, 14) | 24 x 16 | a progress: `cookTime` of the input's time | right; width `progress * 24 / time + 1`; only while fuel is left |

- All three slots take any item by hand, also the output.
- **Shift-click** (`ContainerSoulForge#b`): out of the forge to the player's inventory, from the output into the hotbar first. Into it: what a vanilla **furnace** smelts goes to the input, what is vanilla **fuel** to the fuel slot, all else swaps between hotbar and the rest. So diamonds, ingots, stone bricks and essence are not moved in, and coal goes to the fuel slot, where it does nothing.
- Usable within 8 blocks of the centre.
- Port: a mod menu and `screen_draw_v2` with vanilla's furnace sprites; data slots for the four counters; `menu_quick_move`. Vanilla's `minecraft:furnace` menu would refuse items in the output slot.

### Soul crystal block entity
`TESoulTower`. Does nothing: on the client it counts ticks and would print its `charge` when that changes, which nothing ever does. Saves nothing, has no inventory, GUI or sides. The print is not ported.

### Soul crystal look
`TESRSoulTower#drawCrystal`, `ModelSoulTower`. The same cube drawn three times (a = 0, 1, 2), with `crystal.png` (64 x 32), alpha blending, brightness 220. `t` is the player's age in ticks; the random numbers come from a generator seeded each frame with `x * y + z` of the block, so they are constant for a crystal.
- Model: a 16-pixel cube from (-16, -16, 0), pivot (0, 32, 0), not mirrored (the Java sets the flag after adding the box), turned 0.7071 rad about x and about z.
- Each layer: moved to (0.5, bob, 0.5) of the block, bob = `sin(t / 14) * 0.066`; turned about y by `(nextInt(5) + 45) * a + partial tick + t % 360` degrees (1 a tick); scaled `0.35 + r * 0.05`, `0.9 + r * 0.1`, `0.35 + r * 0.05`, each r a new `nextFloat`.
- Colour: red and blue `0.9 + p`, green `0.2 + p`, p = `sin(t / (10 + a)) * 0.1`: pink, each layer pulsing at its own pace.
- Port: `block_entity_submit`, `register_layer_definitions` or a `ModelPart` with `keep_model`. The random numbers are Java's `Random`: a small port of it gives each crystal its own look.

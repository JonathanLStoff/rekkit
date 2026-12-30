# Blocks (2.3.2B1)

### Ore block class
`BlockNetherOres` (constructor; index 0 holds ores 0 to 15, index 1 the rest). 32 ores, one behaviour: netherrack material, hardness 5, blast resistance 0.6 (`setResistance(1)` is stored as 3 and divided by 5), stone sounds. It has no block entity, redstone, light or facing. In the port: 32 blocks from one table (id, texture, D, X, drop item).

### Ore break order
What happens, by how the ore goes (`BlockNetherOres#removedByPlayer`, `#func_149749_a` (breakBlock), `#onBlockExploded`):

| The ore goes by | Arm the neighbours | Anger |
|---|---|---|
| Player, no Silk Touch | once, plus `random(0..fortune-1)` more times when Fortune is above 0 | on the miner |
| Player, Silk Touch | no (Silk Touch and Fortune exclude each other) | no |
| Explosion | once | no |
| Anything else (command, piston, quarry) | once | with no target |

- A creative player's break counts as a player's: `removedByPlayer` runs for it too.
- The arming check looks at the neighbours only, never at the block that went. The fuse sound plays at the block that went, once per neighbour armed.
- The per-thread flags `explode` and `willAnger` only tell the three cases apart. `willAnger` stays true on a thread after an explosion, which silences later machine breaks: a bug, not ported (decision Q4).

### Anger without a target
`BlockNetherOres#angerPigmen(World...)` passes no player to the piglin's `becomeAngryAt`. In Minecraft 1.7.10 that starts the anger timer (400 to 799 ticks) with no target, and an angry piglin then looks for the nearest player it can see within 16 blocks. (From vanilla 1.7.10, which is not in our decompiled archives.) Today's zombified piglin does not look for one by itself, so the port gives each piglin in the box the nearest player within 16 blocks of it, if it can see one.

### Drop formula as data
`BlockNetherOres#quantityDropped`: `k = random(0..fortune) + 1`, count = `random(0..D*k-1) + k`. This is a loot table with no code: for Fortune level L, L+1 entries of equal weight, entry k (1 to L+1) with `set_count` uniform k to `k + D*k - 1`. Conditions on the entries choose the level, so 1 + 2 + 3 + 4 = 10 entries cover no Fortune to Fortune III (III also serves higher levels), and one more gives the block for Silk Touch. An explosion drops each item with a chance of 1 / power (`explosion_decay`), as the original's did.

### Drop items from other mods
`Ores#setDropItem`: the drop is an item only if some mod has it. Coal, diamond, lapis, redstone and emerald always do. The rest, by the first item that exists:

| Ore | Item | D | X |
|---|---|---|---|
| Nikolite | `rustpower_2:nikolite` | 7 | 2 |
| Ruby | `rustpower_2:ruby` | 2 | 3 |
| Peridot | `rustpower_2:green_sapphire` | 2 | 3 |
| Sapphire | `rustpower_2:sapphire` | 2 | 3 |
| Sulfur | `railcraft:sulfur`, `thermal_rustpansion:sulfur_dust` | 8 | 1 |
| Saltpeter | `railcraft:saltpeter`, `thermal_rustpansion:niter_dust` | 3 | 1 |
| Uranium | `inrustrialcraft_2:refined_uranium` (its `ingotUranium`) | 1 | - |
| Iridium, Magnesium (ingots), Amber, Salt | no ported mod has it: the ore block | 1, 1, 2, 4 | -, -, 2, 1 |

A loot table cannot fall back to the block when the item is missing, so these ores' tables drop the block and a `block_drops` hook swaps the item in. Port decisions: with two suppliers installed the order above wins (the original took whichever registered first), and in an explosion the whole count survives or not with the one block (the original rolled each item; the average is the same).

### Experience ranges
`BlockNetherOres#getExpDrop`, for ores with D above 1 whose drop is an item: X = 1 gives 1 to 3; X = 2 gives 2 to 5 plus 0 to 1 (2 to 6); X = 3 gives 3 to 7 plus 0 to 2 (3 to 9). Both parts are uniform draws, added.

### Override block
`BlockNetherOverrideOre`: 63 methods, nearly all handing on to the block it wraps. Only `removedByPlayer`, `func_149749_a`, `onBlockExploded` and `isFireSource` add anything, and they repeat `BlockNetherOres`. Drops, experience, light, hardness and look stay the wrapped block's. In the port nothing is wrapped: the ore behaviour asks "is it one of our ores, or in `rusty_nether_ores:acts_as_nether_ore`", and that tag holds `minecraft:nether_quartz_ore`.

### Endless fire
`isFireSource` is true for the top face, in every dimension, for the ores, the overridden blocks and `BlockHellfish`. Data alone does it: put them in `minecraft:infiniburn_overworld`, which the Nether's and the End's tags include. No `is_fire_source` hook is needed.

### Hellfish block
`BlockHellfish`: netherrack with hardness 0.4 (blast resistance 0.4) and stone sounds. It drops nothing and cannot be silk-touched (`func_149700_E` is false). `spawnHellfish` runs on every removal, explosions included: the hellfish appears at x + 0.5, y, z + 0.5 with yaw and pitch 0, and the spawn puff. Not while the chunk generates. Ore veins may replace it as they do netherrack (`isReplaceableOreGen`).

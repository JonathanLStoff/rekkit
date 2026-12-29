# Oxidized Shards (`oxidized_shards`) for Horizon

A Rust port of Soul Shards by ShadwDrgn (version 1.26, from Direwolf20 1.4.7), on Minecraft 26.4.1 and the Horizon engine. Killing mobs fills a soul shard with their souls. A shard with enough souls, put in a soul cage, makes a spawner for that mob.

## Blocks and items

| Name | How to get it | What it does |
|---|---|---|
| Soul Cage | 8 iron bars in a ring | Spawns the mob of the shard inside it |
| Soul Forge | 3 stone on top, corrupted essence in the middle, 5 obsidian around it | A furnace that burns only corrupted essence |
| Soul Crystal | creative only | A light. A soul forge draws enchanting glyphs from crystals two blocks away |
| Vile Dust | soul sand in a furnace | Used for corrupted essence |
| Corrupted Essence | vile dust and glowstone dust | The soul forge's fuel |
| Corrupted Fragment | soul forge | 9 make a corrupted ingot |
| Corrupted Ingot | soul forge, or 9 fragments | Used for the Vile Sword |
| Vile Sword | 2 corrupted ingots and a stick | As strong as an iron sword; the only item that takes Soul Stealer |
| Soul Shard (blank) | diamond in the soul forge | Becomes a filled shard at the first kill |
| Soul Shard | a kill with a blank shard | Holds up to 1024 souls of one mob |

## Collecting souls

1. Carry a soul shard in the hotbar or in the first slot of the inventory above it. The first shard that fits is used.
2. Kill a mob yourself, by hand or with a projectile. A blank shard turns into a shard of that mob, and later kills of the same mob add to it.
3. Each kill gives 1 soul, and 1 more for each level of Soul Stealer (I to V) on the Vile Sword.

The shard's tooltip shows its mob, tier and souls. Mobs made by a soul cage give no souls.

These mobs give souls:

- **Nether:** blaze, ghast, zombified piglin, magma cube, wither skeleton.
- **End:** enderman.
- **Elsewhere:** cave spider, silverfish, skeleton, spider, slime, zombie, zombie villager, creeper, witch, sheep, cow, mooshroom, chicken, bat, ocelot, wolf, pig.

A data pack can add mobs through the entity type tags `oxidized_shards:gives_souls`, `oxidized_shards:home_nether` and `oxidized_shards:home_end`.

There are two other ways to gain souls:

- Use a shard on a monster spawner of the same mob. The spawner is destroyed and the shard gains 200 souls.
- Combine two shards in an anvil. This adds their souls and 122 more, up to 1024. The result keeps the left shard's mob, whatever the right one holds.

## Soul cage

Use a shard of tier 1 or higher on a cage. The shard is used up and the cage starts at once.

| Tier | Souls | Mobs per wave | Seconds between waves | Needs a player within 16 blocks | Dimension |
|---|---|---|---|---|---|
| 1 | 64 | 2 | 20 | yes | the mob's own |
| 2 | 128 | 4 | 10 | yes | the mob's own |
| 3 | 256 | 4 | 5 | no | the mob's own |
| 4 | 512 | 6 | 5 | no | any |
| 5 | 1024 | 6 | 2 | no | any |

- Tiers 1 to 4 follow the mob's own spawning rules, such as darkness for monsters and grass for animals. Tier 5 ignores them and only needs room without liquid, so it also puts monsters in lit places.
- A redstone signal stops a tier 5 cage. It does nothing to lower tiers.
- A wave stops while twice its number of the same mob is within 8 blocks sideways and 4 blocks up or down of the cage.
- From tier 3 the mobs never despawn.
- Breaking a filled cage drops the cage and the shard. The shard keeps only the souls its tier needs; the rest are lost.
- Using a shard on a filled cage replaces the shard inside, and the old one is lost.

**Limit of 200 mobs:** from tier 3, a cage skips its wave while 200 or more living cage-made mobs are within 128 blocks of it, at any height. Mobs of every kind and from every cage count. The original has no such limit. It was added because these cages run with no player near and their mobs never despawn, so mobs that wander away from the cage could pile up until the game crashed. The cage goes on when there are fewer than 200.

## Soul forge

The forge has a slot each for input, fuel and output. One corrupted essence burns for 1600 ticks (80 seconds).

| Input | Output | Time |
|---|---|---|
| Diamond | 3 blank soul shards | 640 seconds (8 essence) |
| Iron ore or iron ingot | 3 corrupted fragments | 10 seconds |
| Gold ore or gold ingot | 1 corrupted ingot | 10 seconds |
| Stone bricks, any kind | 1 nether bricks block | 10 seconds |
| Cobblestone | 1 netherrack | 10 seconds |

If the fuel runs out, the progress goes back to 0. Pipes can reach every slot from every side.

## Settings

`config/oxidized_shards.toml` has one setting:

```toml
[general]
between_Tiers = 200
```

It is the number of souls a shard gains from a monster spawner. The name is the original's; it does not change the tiers. A negative or unreadable value counts as 200.

## Differences from the original

- The limit of 200 cage-made mobs described above.
- The cage checks light and place with its own table of the 1.4.7 rules, because Horizon cannot be asked for a mob's rules. Monsters therefore spawn at light 0 to 7, not only at block light 0 as in today's game.
- Deepslate iron and gold ore work in the soul forge too.
- Shift-click puts what the soul forge uses into it, also ingots, diamonds, stone bricks and corrupted essence, and nothing else: no coal, for example.
- A soul cage shows the mob it spawns, also a wither skeleton or a zombie villager. The original showed a plain skeleton or zombie.
- Thaumcraft's Brainy Zombie and Firebat are left out, as there is no such mob to name.
- Mobs newer than 1.4.7 give no souls unless a data pack adds them.
- The block and item id settings are gone, as ids are names now.
- The original's log line at each kill is gone.
- Blocks and items that the original never registered are not ported.

## Testing

```bash
cargo test --manifest-path mods/oxidized_shards/Cargo.toml
make check-mods MOD=oxidized_shards
```

In the game, this gives a pig shard of tier 3 to use on a soul cage:

```text
/give @s oxidized_shards:soul_shard[damage=768,custom_data={mobtype:"minecraft:pig"}]
```

## Layout

- `src/`: the rules, without the engine.
- `hooks/`: what connects them to the game.
- `content/`: the mod's data for the engine.

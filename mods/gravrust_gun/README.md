# GravRust Gun (`gravrust_gun`) for Horizon

Rekkit port of iChun's **Gravity Gun** (1.4.7v2 for Minecraft 1.4.7, from the Direwolf20 pack).

It is Half-Life 2's gravity gun: pick up a block, a mob or a player, carry it in front of you, then put it down or launch it.

## The two guns

Both are called "GravRust Gun" in the game; the supercharged one says "Supercharged" in its tooltip.

| Item | Launch and pull range | What it adds |
|---|---|---|
| `gravrust_gun:gravity_gun` | 10 blocks | Pulls mobs and other entities towards you |
| `gravrust_gun:supercharged_gravity_gun` | 15 blocks | Launches harder, also pulls blocks out from a distance, and creepers it throws explode |

Both pick things up directly from up to 4 blocks away.

Both have the same shaped recipe, apart from the middle:

```
D E I      D diamond         E ender pearl
E G E      I iron ingot      O obsidian
I E O      G glowstone block (normal) or nether star (supercharged)
```

Lightning striking near a player also turns the normal guns they carry into supercharged ones. It still hurts.

## Controls

The gun uses your attack and use keys, whatever they are bound to, while it is in your main hand.

| Key | What it does |
|---|---|
| Use | Picks up the block or entity you look at. If you are holding something, puts it down. |
| Use, kept down with nothing in reach | Pulls the target towards you until you let go of the key. Opening a screen also ends the pull. |
| Attack | Launches what you hold, or the entity you look at. A block has to be held first. |

- Thrown things hurt what they hit, and themselves when they land.
- A block you let go falls and becomes a block again, with its contents: chests, spawners and machines can be carried. If it cannot be placed where it lands, it drops as an item and its contents spill.
- What you hold follows you through a portal to another dimension, and back. If the thing itself is sent to another dimension, by `/tp` for example, you let go of it and it stays there.
- A block you let go inside a portal is set down beside it, with its contents.
- Blocks that cannot be broken, such as bedrock, cannot be picked up. Most blocks that are not full cubes cannot either.
- A zombie holding a gun uses it too. It takes blocks only when the `mobGriefing` game rule is on.
- On 25 December, spiders you let go of spin in the air.

## Settings

A saved change takes effect within a second or two, without a restart. A bad value falls back to its default, and a warning goes to `logs/latest.log`.

An item, block, state or tag that does not exist gets a warning there too, but the name is kept and matches nothing. These names are checked only while a world runs on this computer: someone who only joins servers gets no such line.

`config/gravrust_gun-common.toml` (the rules; the server's file counts):

| Key | Default | Meaning |
|---|---|---|
| `grabablePlayers` | 1 | Players can be grabbed |
| `grabBlockMode` | 1 | A block let go: 1 falls, 2 settles when it touches anything, 3 stays where it is |
| `grabEntityMode` | 1 | 1 most entities, 2 living ones only |
| `grabBlockListIDs` | empty | Blocks the gun refuses: names, `#tags` and states, separated by commas, such as `minecraft:dirt, #minecraft:logs, minecraft:oak_log[axis=x]` |
| `grabBlockWhitelist` | 0 | 1 makes that list the only blocks the gun takes |
| `grabChestTypeAllowed` | 1 | Chests can be grabbed |
| `enableChargedGrabbing` | 1 | The supercharged gun pulls blocks from a distance |
| `creeperExplosion` | 2 | Thrown creepers explode: 0 never, 1 from both guns, 2 from the supercharged gun only |
| `graviGunFuel` | 0 | 1 makes the gun use fuel |
| `customFuel` | 0 | 1 uses the fuel below instead of glowstone dust |
| `customFuelId`, `customFuelAmount` | `minecraft:redstone`, 1 | The other fuel, and how much each use takes |

With fuel on, a pick up costs 1 glowstone dust, a launch 3, and pulling 1 every half second.

`config/gravrust_gun-client.toml` (your own game only):

| Key | Default | Meaning |
|---|---|---|
| `enableSounds` | 1 | Play the mod's sounds |
| `equipGraviGunSound` | 1 | Play a sound when you take the gun in hand |
| `customModel` | 1 | 0 shows the flat sprite in hand |
| `forceCustomModel` | 0 | 0 and 2 use the detailed model, 1 the simple one |

## Block tags for data packs

| Tag | What it does | Holds |
|---|---|---|
| `gravrust_gun:cannot_grab` | Always refused, whatever the settings say | Nothing; it is for packs and other mods |
| `gravrust_gun:chest_type` | Taken while `grabChestTypeAllowed` is 1 | Chest, trapped chest, ender chest, copper chests, shulker boxes |
| `gravrust_gun:grabable_shapes` | Can be picked up although not a normal full cube | Glass (also stained and tinted, not panes), glowstone, cake (also with a candle), TNT, spawner, ice (also frosted and brittle), slabs, anvils, slime, honey, copper grates, mangrove roots |
| `gravrust_gun:pullable_shapes` | The same, for the supercharged gun's pull from a distance | Glass, cakes, slime, honey, copper grates and mangrove roots as above, glowstone, TNT, spawner |

## What differs from the original

- A carried block keeps all its data, and a spawner keeps its mob.
- The pull from a distance obeys the same block list and hardness rule as a near pick up. The original could pull unbreakable blocks and ignored part of the whitelist.
- With fuel on, creative players and players with `keepInventory` use the gun free. In the original they could not use it at all.
- Opening a screen ends a pull. In the original the pull went on.
- Lightning also changes a gun in the off hand, which 1.4.7 did not have.
- The Christmas spiders go by the server's date, not each player's.
- Newer blocks are treated like their old counterparts: stained and tinted glass, copper chests, shulker boxes, slime, honey, copper grates, mangrove roots, cakes with a candle, frosted and brittle ice. Trial spawners, vaults and chorus flowers cannot be picked up.
- The two guns are separate items, not one item with a damage value.
- Block names and tags replace the numbered block ids. `customFuelMetadata` is still accepted but does nothing.
- A block in flight is shown by a `minecraft:block_display` beside it. Selectors without a type, such as `@e`, count both.

## What is left out

- The link with Portal Gun, which is not ported yet.
- The original's interface for other mods. The `gravrust_gun:cannot_grab` tag takes its place.
- The shadow under a block in flight. Horizon does not draw entities that a mod adds, and offers no shadow for them.
- The `itemId` setting and the packets that sent item ids, settings and held things to each player. Ids are names now and the server applies the rules.

The original's archive holds no licence, so a person must decide whether its art and sounds may be used.

## Playing it

```bash
make play MOD=gravrust_gun
```

This opens Horizon in a window with the mod and a showcase world.

## Tests

The 316 scenarios in `planning/mods/gravrust_gun.contract/` were played in the running game on 2026-12-29, except two that need a second player: `grabablePlayers` 1 and 0.

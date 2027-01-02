### Golem base entity

`EntityGolemBase` (`EntityGolemWorker` adds only its step sound offset and a missing-items hook). Box 0.4 x 0.95, step height 1. Health 10; the Top Hat adds 5 (10 on the Iron Guardian). Speed 0.28, or 0.36 with the speed core; Bowtie x1.1, Iron Plating x0.88. Work range from home 16 blocks, 24 with the perception core, x1.2 with Spectacles. Carries 16 items, 32 with the strength core.

- `setup(type, colour, side)`: type is the core (0 basic, 1 speed, 2 intelligence, 3 perception, 4 strength). Home is the block it was placed at, `homeFacing` the clicked side; its home container is home minus that side's offset.
- Regenerates 1 health every 200 ticks (Iron Guardian 100; halved by the Fez), each costing 2 vis from the closest aura node; no vis, no healing.
- 48 or more blocks from home, or stuck inside a block, it teleports to a free spot with solid ground beside home and drops its path. Never despawns, does not drown, ignores one damage source (`lh.g`, read as cactus). While `paused` its AI stops; damage unpauses it.
- Right-click (`customInteraction`): an accessory is fitted and used up; the food `up.bc` (read as a cookie) is eaten, heals 5 and gives Speed I (600 ticks per pass, three passes that add up while under 2400); anything but a casting wand opens its GUI: 0 clay, 1 wood, 2 stone, 3 tallow, 4 advanced clay, 5 advanced stone, 6 iron; straw has none.
- Accessories exclude each other in pairs: Fez/Top Hat, Spectacles/Visor, Bowtie/Iron Plating. Dart Launcher, Visor and Iron Plating fit only the Iron Guardian.
- Saved: home, facing, colour, type, accessories, carried stack, owner, `Watched` (its filter or work inventory). On death it drops its inventory (`InventoryMob#dropAllItems`) and the carried stack. The experience duplication named under Golems is a bug to leave out: give no experience.
- Port: engine navigation, not a copy of `TCPath*`, the original's own copy of the 1.4.7 path finder. A golem that makes no progress towards its target gives that target up and goes home.

**Corrected from the Java (2026-12-27):** Saved under the original's keys: GolemType, Decoration, ItemCarried, Owner, Targets, TallowType. 16 / 24 blocks is getRange:160-167 only; tasks have their own reach: looking for items is 10, 16 with perception, x1.2 rounded down with Spectacles (AIGotoItemEntity:29-32). The other AIGoto classes have their own numbers too: read each.

### Wood golem entity

`EntityGolemWood`: gatherer. 10 health, 2 filter slots. Goals in order: avoid swelling creepers, swim, put the carried stack in the home container, pick up an item within reach, walk to a dropped item, open doors, return home. Sounds `golemwood`.

### Clay golem entity

`EntityGolemClay`: supplier. 15 health, 3 filter slots with amounts. Works out what the home container lacks (`getMissingItems`): the first filtered stack whose count there is below the wanted amount; both halves of a double chest count, a sided container is read through the home side. With `toggle` on it fetches every filtered item without counting. Takes from marked containers, puts into the home container. Sounds `golemstone`.

### Advanced clay golem entity

`EntityGolemClayAdvanced`: the clay golem with 6 filter slots, each with its own marker colour (-1 any) (`getColors`, `setColors`, `AITakeSupplyInvAdv`, `AIGotoSupplyInvAdv`). 15 health.

### Stone golem entity

`EntityGolemStone`: distributor. 15 health, 3 filter slots. Takes from the home container and carries to marked containers (`AITakeHomeInv`, `AIGotoProvideInv`, `AIPlaceProvideInv`). No creeper avoidance. Sounds `golemstone`.

### Advanced stone golem entity

`EntityGolemStoneAdvanced`: 6 filter slots, each with its own marker colour (`AIPlaceProvideInvAdv`, `AIGotoProvideInvAdv`). 15 health.

### Straw golem entity

`EntityGolemStraw`: harvester. 8 health, sound volume 0.3, no GUI. Walks to a grown crop (`AIGotoGrownCrops`) and harvests it (`AIHarvestCrop`). Sounds `step.grass`.

**Corrected from the Java (2026-12-27):** It replants only with the intelligence core, from the drops, also onto free farmland around the crop (AIHarvestCrop:83).

### Tallow golem entity

`EntityGolemTallow`: 10 health; its job is fixed when placed. Against a crucible it fills it with water (`AIFillCrucible`, `AIGatherWater`, `AIGotoWater`). Against an alembic it empties it (`AIEmptyAlembic`), fills jars (`AIPlaceInJar`, `AIGotoJar`), then takes phials to marked containers, and fetches glass phials (`getMissingItems`: up to 64). The job (`tallowType` 0 or 1) is saved.

**Corrected from the Java (2026-12-27):** Decided: one slot whatever its core. The original draws a second one past the end of its one-slot inventory (EntityGolemTallow:32, ContainerGolemTallow:12-14).

### Iron golem guardian entity

`EntityGolemWarrior` and `EntityGolemIronGuardian`: 40 health, armour 8 (+1 Visor, +4 Iron Plating, 20 at most), melee 4 (6 with the strength core), attack speed 20 ticks. Sounds `golemiron`.

- Targets are four switches in its GUI: hostiles, animals, players, creepers. Never its owner; the animals switch spares tamed animals and golems.
- Visor: its hits count as a player's (`recentlyHit` 60), so victims drop experience and player-only loot.
- Dart Launcher: adds `AIDartAttack`; a dart's damage is set to 0.4 x the melee strength, speed 1.6, spread 7.0 (3.5 with the perception core), sound `golemironshoot`.

**Corrected from the Java (2026-12-27):** The four target switches show and work only with the intelligence core (GuiGolemIron:47, :95). Darts are always 30 ticks apart with a range of 12, whatever the core (AIDartAttack:12-19 reads the core before it is set).

### Golem dart entity

`EntityDart`: an arrow with five smoke particles at launch and its own model (`RenderDart`).

### Angry zombie entity

`EntityBrainyZombie`: 25 health, 6 melee damage, armour 3 above a zombie's (20 at most), 1.25 x speed (and 1.5 x more as a baby). Hunts players and villagers within 24 blocks. Skin `bzombie.png`, `bzombievil.png` when a villager. Drops 0-3 rotten flesh (three even chances) and, half the time, a zombie brain, more often with Looting. Does not spawn in the Nether or the two mushroom biomes. Spawn weight 6, groups of 1.

### Giant angry zombie entity

`EntityGiantBrainyZombie`: 60 health, 15 experience, 8 damage plus up to 5 with anger. Anger starts at 1.0, rises 0.1 per hit to 2.0, falls 0.002 a tick; its size is (1.2 + anger) x a zombie's, so 2.2 to 3.2 times. Leaps at its target. Drops 12 even chances of 2 rotten flesh, a brain half the time, and as rare drop one of thaumium ingot, carrot, potato, amber. Only flux events make it (`AuraManager`).

### Wisp entity

`EntityWisp`: flying, 22 health, 5 experience, box 0.9. Drifts between waypoints within 16 blocks, only where the way is clear, not over liquid, with ground within 11 blocks below. Its aspect (`Type`, flux by default) sets its colour and whether it attacks first; any wisp turns on what hurts it. Within 16 blocks and in sight it zaps every 20 to 40 ticks: 4 damage at 66% on a still target, 3 at 40% on a moving one, with a bolt drawn to the target. A fire wisp is immune to fire. Gone on Peaceful. Drops wisp essence of its aspect. Made by flux events.

### Firebat entity

`EntityFireBat`: 5 health, box 0.5 x 0.9, immune to fire and explosions, takes 1 damage when wet. Always bright, trails smoke and flame. Hangs from blocks until a player comes within 4, then attacks players within 12. At reach, every 20 ticks: 10% it blows up (1.5, no block damage or fire) and dies, else half the time bites for 1, else sets fire for 2 seconds. Summoned ones (Rod of the Nine Hells, flux events) bite for 2 plus `damBonus`, burn for 4 seconds, take 2 damage while they have no target and drop nothing; others drop gunpowder. Spawns in the Nether, weight 10, groups of 1, light 7 or less.

**Corrected from the Java (2026-12-27):** Natural ones drop gunpowder; summoned ones drop nothing and take 2 damage while without a target (EntityFireBat:153-156).

### Alumentum projectile

`EntityAlumentum`: thrown by the alumentum item and by dispensers (`BehaviorDispenseAlumetum`). Explodes 1.5 on hitting anything; breaks blocks only when `mobGriefing` is on. Trail of `wispFX2` and sparkles; no model (`RenderAlumentum` draws nothing).

### Frost shard projectile

`EntityFrostShard`: shot by the Wand of Frost at speed 1 + Potency / 2. Damage is speed x its `damage`; twice `damage` squared against Firebats and two vanilla mobs (`qa`, `qd`, read as blaze and Enderman). In still water it turns that block to ice and is spent. Off a wall it bounces at about a tenth of its speed; on a floor it rests and goes after 200 ticks. A block of hardness 0 to 0.33 it hits (glass, leaves) breaks. Gravity 0.05, drag 0.99, 0.1 in water.

**Corrected from the Java (2026-12-27):** The shard flies at 1.5 x the speed it is given (EntityFrostShard:78); its damage field stays 1.0 (:20).

### Magic and following items

`EntitySpecialItem` is a dropped stack with its own gravity (0.04), 5 health and 6000 ticks of life; the crucible and the wand's Thaumonomicon conversion make it. `EntityFollowingItem` flies to an entity or point, faster as its `age` counts from 20 to 1, through blocks on the way to an entity, then falls as a magic item; it trails sparkles of its type, or bubbles for type 10. The elemental axe and shovel make it.

**Corrected from the Java (2026-12-27):** A magic item at rest hangs in the air: gravity is taken off only while its vertical speed is above 0 (EntitySpecialItem:58-60).

### Flying carpet entity

**Deferred** by the person, 2026-12-27: left out for now, with its item. No ticket builds it.

`EntityFlyingCarpet`: box 1.5 x 0.6, one standing rider. The rider's motion x 2.3 is added each tick, jump adds 0.03 up, sneak 0.03 down; at most 0.5 a tick on each horizontal axis, drag 0.9 (0.91 vertical), turning 20 degrees a tick at most. While moving it takes 1 vis from the closest node about every 41 ticks; it flies without vis too. Damage x 10 adds up and falls 1 a tick; above 40 it breaks and drops its item, at once for a creative player. It clears snow layers and lily pads it touches and pushes living things aside. Sparkle trail. Sneak lowers the carpet, so it must not also dismount.

### Falling flux goo

`EntityFallingFluxGoo` is not in `Config#initEntities`, and nothing refers to its renderer, `EntityFallingFluxGooRenderer`. `BlockFluxGoo` makes it. It takes one layer from the goo it starts in, falls at 0.04 a tick, and adds one layer to goo of fewer than 8 layers where it lands. New goo is placed only above a cell goo can fall into (`BlockFluxGoo#canFallBelow`); on any other ground the layer is lost. It goes after 300 ticks. Port: a general entity that is also drawn.

**Corrected from the Java (2026-12-27):** It carries the block's `layers` property, 1 to 8.

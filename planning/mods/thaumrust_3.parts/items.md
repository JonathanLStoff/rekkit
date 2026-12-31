Items of Thaumcraft 3 for 1.4.7. Sprites are `<sheet>#<index>`, `core` = `thaumcraft/resources/ss_core.png`, `world` = `thaumcraft/resources/ss_world.png`. "1 vis" means 1 vis from the closest aura node (`AuraManager#decreaseClosestAura`); nothing happens when no node can give it. Timers the original reads from the wall clock are given in ticks, 50 ms each.

### Casting wands

`ItemWandCasting` and its three tiers. Stack 1, no durability of its own, not repairable, held like a tool.

| Wand | Most vis | 1 vis every | Rarity | Sprite |
|---|---|---|---|---|
| Apprentice | 50 | 10 ticks | uncommon | core#128 |
| Adept | 250 | 7 ticks | rare | core#129 |
| Thaumaturge | 1000 | 5 ticks | epic | core#130 |

- Vis is on the stack (NBT `vis`). It charges in any inventory slot, held or not. A wand without the tag becomes full on its first tick; one crafted at damage 50 starts at its maximum minus 50, so a crafted Apprentice starts empty.
- Tooltip: "This wand currently holds N vis".
- `WandManager#spendCharge`: cost x (100 - discount) / 100, rounded; the discount is the sum over worn gear, at most 50. Creative players need the vis but keep it. Sound `wand`, 0.5. Too little: "The wand does not have enough charge to do that."

**Corrected from the Java (2026-12-27):** Vis is saved as `vis` in `minecraft:custom_data`.

### Casting wand actions

`ItemWandCasting#onItemUseFirst`, `#a` (on a golem). Right-click on:
- a plain table: it becomes the arcane worktable with the wand in slot 10 and out of the hand; no vis.
- a warded block, warded glass, pressure plate or arcane door of the player's: taken back as an item (Owned blocks).
- an arcane bore: turns its head to the clicked face if the block on that side is free and it is not the face away from its base; a bore base (side faces only): turns its output there. Sound `tool`. No vis.
- a bookshelf: 25 vis, becomes a floating, motionless Thaumonomicon.
- a cauldron: 25 vis, becomes the crucible.
- obsidian, nether brick or iron bars: 100 vis, the infernal furnace, with research INFERNALFURNACE.
- a cosmetic solid block or a crystal cluster: 300 vis, starts the crystal core, with CRYSTALCORE.
- an arcane stone of a 2x2: 25 vis, the infusion altar, with MAGBLOCK.
- an alembic: pours all its essentia into the crucible behind it if that boils (heat above 150, water); sneaking spills it as flux. No vis.
- a crucible with water, heat above 150 and aspects: crafts for `getCrucibleOutputCost`; sneaking spills the aspects.
- a golem: it becomes its item again, with its core and accessories, sound `zap`. The original checks no owner, and what the golem carried or was set to is lost.

A failed structure match costs nothing.

**Corrected from the Java (2026-12-27):** The side a bore refuses is the one towards its base, not the one away from it (ItemWandCasting:193, TileArcaneBore:197): a bore on its base can be turned up.

### Charged wands

`ItemWandBasic`: stack 1, enchantability 5, rare, not repairable on an anvil. Each unit of wear is skipped with Frugal at 20% a level (`EnchantmentFrugal#doDamage`). With Charging, in any slot, 1 vis every 50 ticks gives back 5 wear (Equal Trade 4). `getPotency` and `getTreasure` read Potency and Wand Fortune.

| Wand | Uses | Sprite |
|---|---|---|
| Fire | 2000 | core#131 |
| Lightning | 2000 | core#132 |
| Frost | 2000 | core#133 |
| Excavation | 2000 | core#134 |
| Equal Trade | 1500 | core#135 |
| Nine Hells (deferred) | 9 charges, durability 1 never used | core#136 |

The streams (fire, lightning, excavation) are used by holding right-click, 50 ticks a pull, the bow pose; a pull ends when the ticks used exceed the uses left. The original counts them in one field of the item shared by all players: the port counts per player.

### Wand of Fire

`ItemWandFire`. Range 17, through everything the player can see along the look line (`getTargets`, box grown by 1 to 1.25): each living or hittable thing in sight, not fire-immune, burns 4 + Potency seconds and takes 2 + Potency "inFire" damage every tick it can be hurt. Players only when the server allows PvP. Sound `fireloop` 0.25 every 10 ticks. Client: 3 scorch particles a tick (`UtilsFX#shootFire`).

Wear: 1 a tick of use, whether the pull runs its full 50 ticks or is let go early. A deliberate change by the person, 2026-12-27: in the original a pull let go early costs nothing, because `chargecount` is zeroed before it is charged, which looks like a bug. Test: `{"use_item": 1}` on a new wand leaves about 20 wear.

Hitting something: 5 s of fire and 1 wear.

### Wand of Lightning

`ItemWandLightning`. The one thing nearest the look line within 20 blocks (`Utils#getPointedEntity`) takes 3 + Potency player damage every tick it can be hurt. Sound `shock` 0.25 and a new bolt every 2 ticks; the bolt goes to the thing, else to the block looked at within 10, else 20 blocks out, with 5 sparkles at its end. Wear: 1 a tick, also when let go early. Hitting something: 4 damage, 1 wear. The original does not check PvP here.

### Wand of Frost

`ItemWandFrost`. Each right-click throws a frost shard (Frost shard projectile) with damage 1 + Potency / 2, 1 wear, sound `ice` 0.4. No cooldown.

**Corrected from the Java (2026-12-27):** 1 + Potency / 2 is only the shard's speed factor, multiplied by a further 1.5; it is not its damage (ItemWandFrost:24, EntityFrostShard:78).

### Rod of the Nine Hells

**Deferred** by the person, 2026-12-27: creative only in the original, so it is not built for now. No ticket builds it.

`ItemHellrod`. Holds up to 9 charges (NBT `charges`, new ones at 0). In any slot it gains one every 50 ticks (25 with Charging) for 6 vis. Right-click with something living within 32 blocks on the look line, other than a firebat: a summoned firebat leaves the wand and hunts it, with Potency as bonus damage; 1 charge; sound `wandfail`. Players only with PvP on. No target: nothing.

How to get it: creative only. It is in the creative tab and nowhere else: `Config:641` is the only code naming it, with no recipe, loot, research or wand action.

### Wand of Equal Trade

`ItemWandTrade`, `WorldTicker#swapTicks`. Sneak and right-click a block without a block entity: the wand remembers it (NBT `blockid`, `blockmd`; the port keeps the block state). It never breaks blocks.
- Right-click a block: it and the same blocks touching it (26 ways, only those with an open face) turn into the remembered one, 3 + Potency steps out. Left-click: only that block.
- One swap a tick for each dimension. Each needs the block still there, one of the remembered block in the inventory (used up) and the wand still in its slot; it costs 1 wear. What the old block drops goes to the player, or falls if there is no room, with Wand Fortune as Fortune.
- Never unbreakable blocks (hardness below 0), blocks with a block entity, or a block onto itself.
- Sound `wand` 0.25, sparkles and the break effect. The remembered block is shown over its hotbar slot (HUD).

**Corrected from the Java (2026-12-27, third round):** Decided: a remembered block is paid for with its item whatever its rotation (the original can never pay for a sideways log).

### Wand of Excavation

`ItemWandExcavation`. Digs the block looked at within 10 blocks. Each tick adds 0.1 + 0.1 x Potency; stone, grass, dirt and sand 1 + 0.25 x Potency; obsidian 50 + 5 x Potency. The block goes when the sum reaches (hardness / the player's relative digging speed with this wand) / 100. Looking at another block or away starts again. Drops as mined, with Wand Fortune as Fortune. Unbreakable blocks stay. Wear: 1 a block, charged on letting go or at the next pull. Sound `rumble` 0.3 every 24 ticks. A green beam (65382) from the hand to the point, thicker on a hit, with the crack stages on the block.

### Portable Hole

`ItemPortableHole`, `TileHole`. Stack 1, 321 durability used as charge, not repairable, sprite core#208. In any slot with 10 or more wear, 1 vis gives back 10 every tick.
- Right-click a face: counts blocks inward up to 33, stopping at a blacklisted block, bedrock, another hole, air or an unbreakable block. Costs 10 charge a block; too little: "The portable hole does not have enough charge to do that." So a full one reaches 32 blocks. Then the first hole is made and digs on 1 block a tick, each opening the 8 blocks round it: a 3x3 tunnel. It closes after 120 ticks. Sound: the enderman's teleport, also when it fails.
- `createHole` refuses, one block at a time: a block with a block entity; one on the blacklist; bedrock; another hole; air or an unknown id; a block things can walk through (`getBlocksMovement`: plants, fluids, torches); an unbreakable one (hardness -1). The tunnel ends there. The count above does not look at block entities or walk-through blocks, so the charge for the full distance is spent anyway. Kept.
- Blacklist (`CommonProxy:92-212`, plus the config list): flux goo, infernal furnace, infusion altar, the wooden blocks (`blockWooden`), bed, wooden door, iron door. The port reads a block tag `thaumrust_3:portable_hole_blacklist`.

### Axe of the Stream

`ItemElementalAxe`. Elemental material: harvest 3, 1500 uses, speed 10, damage +3, enchantability 18; rare; sprite core#195. All elemental and thaumium tools are repaired with thaumium ingots on an anvil.
- Breaking a log (any log the mod's oredict list or "can sustain leaves" knows) without sneaking breaks instead the farthest connected log of the same kind (26 ways, up to 1024 counted). Its drops fly to the player as following items (type 10, bubbles). 1 wear.
- Right-click on a log does the same without breaking time, for 2 then 1 wear in turn (1.5 on average). Sound `bubble` 0.15, boil effect at both ends.
- Sneaking: an ordinary axe.

**Corrected from the Java (2026-12-27, third round):** All vanilla overworld logs count as one kind, as in the original, where they shared one id (ItemElementalAxe#findBlocks); greatwood and silverwood are their own kinds.

### Pickaxe of the Core

`ItemElementalPickaxe`, core#194. Same material.
- Mining iron, gold, copper, tin, silver or lead ore, not sneaking and not in creative: chance 27.5% + 7.5% a Fortune level that the drop is the native cluster instead (`Utils#findSpecialMiningResult`), same count, with an orb ping 0.2. The clusters smelt to two ingots.
- Right-click a face: looks at the 3x3 column of 8 blocks behind it and shows on the face the strongest aspect among what they would drop, with its amount. 5 wear, sound `wand` 0.1.
- Hitting something sets it on fire for 2 s (players only with PvP).

The original pays no wear for a block mined as ore this way, and cancels normal breaking for any ore it knows, giving its plain drop by hand. In 26.4.1 the ore drops raw metal: match the ore block tags, not the dropped item.

### Shovel of the Earthmover

`ItemElementalShovel`, core#193. Same material.
- Digging a block a shovel is good for also digs the other 8 of the horizontal 3x3 that a shovel is good for; each costs 1 wear and its drops fly to the player (following items, type 3). Fortune counts. Sneaking digs one.
- Right-click a block: on the 3x3 above the clicked face (always spread in x and z) puts blocks of the clicked kind from the inventory into air, vines, tall grass, dead bushes, fluids, snow and replaceable blocks; grass blocks also take dirt. 1 wear each.

**Corrected from the Java (2026-12-27):** When not sneaking the struck block costs no wear, so a full 3x3 costs 8 (ItemElementalShovel:86-124).

### Hoe of Growth

`ItemElementalHoe`, core#196. Same material. Not sneaking, right-click tills the 3x3; sneaking one.
If nothing could be tilled it works as bone meal on the block for 5 wear. If that also fails, a greatwood sapling grows for 20 wear and a silverwood sapling for 150, only when that much is left. Sound `wand` 0.75.

**Corrected from the Java (2026-12-27):** Its enchantability is 5, not the material's 18 (ItemElementalHoe:20-22).

### Sword of the Zephyr

`ItemElementalSword`, core#192. Same material.
- Hitting something also hits every other living thing within 1.1 blocks of it with a full attack (criticals, enchantments, 1 wear each), except the player's own golems and pets. Sound `swing`.
- Holding right-click (blocking in the original): the player falls slower (speed / 1.2 a tick, and the fall distance with it) and everything within 2.5 blocks is pushed away, harder the closer. 1 wear every 20 ticks, also at the start; sound `wind` 0.5 every 20 ticks; smoke spiral.

### Thaumium tools and armour

`ItemThaumium*`. Tools: harvest 3, 400 uses, speed 7, damage +2, enchantability 22; sword core#149, shovel #150, pickaxe #151, axe #152, hoe #153. Armour: factor 25, 2/6/5/2 points, enchantability 25, helm core#145, chestplate #146, leggings #147, boots #148; layers `thaumium_1.png`, `thaumium_2.png` (leggings). Uncommon. Repaired with thaumium ingots. No powers of their own.

Uses by slot are the vanilla armour base x 25: helm 275, chestplate 400, leggings 375, boots 325.

**Corrected from the Java (2026-12-27, second round):** The hoe's enchantability is 5, not 22 (ItemThaumiumHoe:18-20). The sword hits as hard as an iron one, 6 in the original (ThaumcraftApi:22). Decided: it does not block on right-click, as no sword does in the current game.

### Repair by vis

Everything `IVisRepairable` (thaumium and elemental gear, robes, goggles, Traveller boots) with the Repair enchantment mends by itself in any slot, worn or not: 1 wear for 1 vis every 40 ticks at level I, 20 at level II (`EventHandler#doRepair`).

### Goggles, robes and Traveller boots

"Special" armour: factor 25, 1/3/2/1 points, enchantability 25.
- Goggles of Revealing (`ItemGoggles`): head, 350 uses, 5% vis discount, rare, core#144, layer `goggles.png`. Worn, they show the aura HUD and nodes in the world, and on the block looked at the aspects in a warded jar, alembic or crucible (`RenderEventHandler#blockHighlight`).
- Robe, leggings, boots (`ItemRobeArmor`): 2, 2 and 1% discount, uncommon, core#162, #163, #164, layers `robes_1.png`, `robes_2.png` (leggings), repaired with enchanted fabric. Uses 400, 375, 325.
- Boots of the Traveller (`ItemBootsTraveller`, `EventHandler:251-288`): 350 uses, rare, core#224, layer `bootstraveler.png`. Not while flying: walking speed 0.155 instead of 0.1, air speed 0.033 instead of 0.02, steps up whole blocks, x1.133 a tick in water, fall distance shrinks 0.25 a tick, jumps 0.275 a tick faster upward (about two blocks more). The Haste enchantment is applied once, by its own file ("Enchantment definitions"), not again here; the original gives 0.007 a level with these boots and 0.015 on others.

All goggles and robes together give 10%.

### Thaumometer

`ItemThaumometer`. Stack 1, uncommon, not repairable; two layers, core#209 and the needle #210. Its only use is how it is drawn in the hand (`HandheldItemRenderer#renderThaumometer`): the needle turns to the closest known aura node in this dimension, moving 1/33 of the way each frame, and rests upright when there is none. Right-click does nothing.

### Phials and wisp essence

- `ItemEssence`: empty phial core#176; with an aspect the overlay #177 tinted in its colour, "Essentia <aspect>", its meaning as tooltip. Stack 64.
- Empty on an alembic or warded jar with 8 or more: takes 8, gives a filled phial (drops it when there is no room). Filled on a jar with room for 8 and the same aspect or none: puts 8 in. Sound: swimming 0.25. The original gives no empty phial back.
- `ItemWispEssence`: "Wispy Essence" for every aspect, core#179 tinted. Aspects: 4 of its own, 1 spirit, 1 flux. Wisps drop it.
- 48 aspects: one item each with an aspect component.

### Jar of Essentia

`ItemJarFilledItem`, `ItemJarFilledRenderer`. What a warded jar with essentia drops: tags `amount` and `tag`. Named "Jar of <aspect>", tooltip the aspect's meaning and "Holds N essentia"; drawn as the jar with its fluid. Placing it puts the jar down with its contents, by the usual rules.

### Resources and shards

- `ItemResource`, `world` sheet, index 208 + meta: alumentum #208, nitor #209 (block), thaumium ingot #210, quicksilver #211, magic tallow #212, zombie brain #213, amber #214, enchanted fabric #215, flux filter #216, knowledge fragment #217, mirrored glass #218. Stack 64.
- Alumentum: right-click throws it (Alumentum projectile), used up outside creative, the bow's sound 0.3. A dispenser throws it too (`BehaviorDispenseAlumetum`, 0.1 up). Burns 6400 ticks. The others only craft.
- `ItemShard`: one sprite core#178, tinted by `BlockCustomOreItem.colors[meta + 1]`: air, fire, water, earth, vis, dull.

### Nuggets, clusters and food

- `ItemNugget`, `world` sheet, index 144 + meta: tin #146, silver #147, lead #148, quicksilver drop #149, iron cluster #160, copper #161, tin #162, silver #163, lead #164, gold #175. Iron and copper nuggets (metas 0, 1) are vanilla's now. Nine quicksilver drops make quicksilver.
- Iron and gold clusters smelt to 2 ingots with 1 xp (`Config:612-613`). The other metals only appear when another mod has the ore; their smelting is in the compatibility code.
- `ItemNuggetEdible`: chicken `world`#176, beef #177, pork #178: 2 food, 0.3 saturation, eaten in 10 ticks, wolves eat them.
- Triple Meat Treat `world`#192: 6 food, 0.8 saturation, can be eaten when full, wolves eat it, 66% chance of 5 s of Regeneration I (`ll.l`).

### Research items

- Research notes and Discovery (`ItemResearchNotes`): stack 1; notes core#141 with overlay #139, discovery #142 with overlay #140, both tinted by the main aspect; notes rare, discovery epic. Not in the creative tab. Tooltip: the research's name from 20% progress, "Unknown theory" before; "N% complete" on notes above a third.
- Right-click at full progress: learns the research, with any sibling whose requirements are met, uses the item, sound `learn` 0.75. Requirements missing: "You do not have all the knowledge required to understand this." Already known: nothing.
- Scribing Tools (`ItemInkwell`): 50 uses, core#143. On a table beside another table they form the research table (Table and Research Table). Refilled by crafting with an ink sac.
- Thaumonomicon (`ItemThaumonomicon`): stack 1, core#158, uncommon; right-click opens the map screen with the sound `page`. With `allow_cheat_sheet` a second one, epic, "Cheat Sheet", teaches everything on opening.

**Corrected from the Java (2026-12-27, second round):** Decided: notes and discoveries save their research key, aspects and progress as the list `tcr` in `minecraft:custom_data`; the cheat sheet is the item with `cheat_sheet: 1b` there. Empty Scribing Tools stay, at damage 50, and an ink sac refills them: they never break (ResearchManager#consumeInk). Only the overlay sprites 139/140 are tinted, white at progress 0, never the base 141/142 (ItemResearchNotes:55-62).

### Golem placers

`ItemGolemPlacer`: stack 16, core#213 + kind (wood, clay, stone, tallow, straw, advanced clay, advanced stone, iron guardian), overlay #196 + core for cores 1-4. Tooltip "Fast", "Smart", "Perceptive", "Strong", and the names of its accessories in dark green.

Port: one item for each kind, its core and accessories as components. The original's 30 variants are in the creative tab: every core except tallow with intelligence and straw with strength; the advanced ones have only the basic.

Right-click on a block puts the golem in the block on that side, facing at random, owned by the player, home there (half a block up on top of a fence and on a nether fence); one item used outside creative.
- Straw and iron guardian: any block. Tallow: only a crucible or alembic, else "The golem cannot be placed here."
- The rest: only a block with an inventory, not the arcane worktable, and on a furnace's sides only the stone kinds (the others only its top and bottom), else "Not a valid inventory."

**Corrected from the Java (2026-12-27):** Component: `minecraft:custom_data` with `core` (0 to 4) and `deco` (a string of the accessory letters HGBFRVP).

### Golem cores and accessories

- `ItemGolemCore`, "Golem Animation Core", stack 64, rare, core#181 to #185, tooltip Basic, Speed, Intelligence, Perception, Strength. Only for crafting golems.
- `ItemGolemDecoration`, "Accessory: <name>", stack 64, core#229 to #235: Top Hat (H), Spectacles (G), Bowtie (B), Fez (F), Dart Launcher (R), Visor (V), Iron Plating (P). Right-clicking a golem fits one (Golem base entity); the letter is what the golem and its item save.

**Corrected from the Java (2026-12-27, third round):** The item's name is 'Accessory: Top Hat' and so on.

### Arcane keys

`ItemKey`: iron core#42, gold #58, stack 64, uncommon, glint and a tooltip once linked: "This key grants access to the / arcane door (arcane pressure plate) at / x X, z Z, y Y". Linking and using them is in Owned blocks.

### Magic Hand Mirror

`ItemHandMirror`: stack 1, uncommon, core#116, glint when linked, tooltip "Linked to x,y,z in <dimension>".
- Right-click a magic mirror: links to it, "Link established.", sound `jar`.
- Right-click otherwise: opens its screen (Hand mirror container) if the linked mirror is there; if not the link is wiped, sound `zap`, "Destination mirror is missing or misplaced. Link broken." Unlinked, or a dimension that is not loaded: nothing.

### Flying Carpet item

**Deferred** by the person, 2026-12-27: left out for now, with its entity. No ticket builds it.

`ItemFlyingCarpet`: stack 1, epic, core#211, not repairable, and nothing else. The class has no use method, `new EntityFlyingCarpet` is nowhere in the mod, and the item has no recipe, loot, research or wand action and is not even in the creative tab (its constructor sets none). In the original no player can get or place it without commands: the carpet was left unfinished. Its entity works once spawned, and gives the item when broken.

### Not registered items

`ItemRunicArmor` is never registered (nothing constructs it); `ItemInterface` and `ItemApi` are lookups for other mods. Left out.

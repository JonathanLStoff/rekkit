# Tinkers' Construct (mod id `tconstruct`)

Outline of the original, written from its behaviour. The per-feature ids are in `planning/mods/tconstruct.features.json`; part workers add their detail under the part headings. Java names are kept in that JSON only.

Status of this map: **partial.** Sections 2 to 9 list what was read; section 10 names what is left. Nothing below is a guess: a value is listed only where the decompiled source states it.

## 1. Overview & Version Target

| Version | Minecraft | Pack | Archive | Decompiled folder |
|---|---|---|---|---|
| 1.8.8 build 991 | 1.7.10 | Agrarian | `assets/agrarian/mods/TConstruct-1.7.10-1.8.8.build991.jar` | `assets/decompiled/TConstruct-1.7.10-1.8.8.build991/` |

- Only one version is in our packs. Only one build exists here, so there is nothing to merge.
- Licence: the archive states none in the files read. **Decision:** treat as All-Rights-Reserved; write everything from gameplay behaviour. No textures, sounds or code copied.
- Mod name in Rekkit: see `planning/mod-names.json`.
- Lang file used for display names: the en_US strings of the archive (kept outside the repo in the fleet scratch folder).
- Size: about 560 source files in the decompiled tree. This map read the registration sites, the tool, bow and arrow material tables, the modifier constructors and the entity registrations.

## 2. Systems

One line each. Class names are in the features JSON.

- **Tool building.** A tool is built from parts (heads, rods, bindings, guards, plates, blades) that each carry a material. Parts are made by a part crafter from a wood pattern (blank) or a metal cast. Tools are assembled at the tool station; the tool forge and crafting station handle other recipes.
- **Materials.** Each tool material has a numeric id, a display name, a colour and base numbers (section 4). Parts come in one material each; a tool's stats come from its parts' materials and the tool's own weights.
- **Modifiers.** Items added to a finished tool (or a part) add a modifier with a limit per tool; see section 6.
- **Smeltery.** A multiblock of blocks that melts items and holds fluids; faucet and drain move fluid out; casting basins and tables turn fluid into items (section 7).
- **Alloys.** Two or more molten metals mixed in fixed ratios (section 7).
- **Casting.** Molten metal poured into pattern-shaped moulds; a basin or table makes one item per cast.
- **Drying rack.** Turns items into dried food or armor-dry items with a fixed time.
- **Armor and travel gear.** Wood armor, travel gear (goggles, vest, wings, boots, gloves, belt), knapsack, heart canisters and a diamond apple; extended inventory slots.
- **Weaponry.** Bows (short, long, crossbow), arrows, bolts, javelin, shuriken, throwing knife, dagger and potion launcher. Bows, arrows, bowstrings and fletching each have their own material tables (section 4).
- **Landmines and punji traps.** Mechanical traps: a landmine with behaviours, a punji stake, barricades in four wood types.
- **World.** Ores in stone and gravel, oreberry bushes, slime islands and slime trees, slime grass, blue slime and king blue slime mobs, a metal slime, soil, glass and decorations.
- **Villages.** A smeltery house and a tool workshop house, with trades (sections 8 and 10).
- **Achievements.** One achievement per crafting milestone.
- **Manual.** An in-game book with pages per material, tool, modifier and block.
- **Integration.** Optional support for other mods (section 11).

## 3. Blocks, machines and devices

- Smeltery (two variants: overworld and nether): multiblock controller; holds fluids; gui shows temperature and contents.
- Smeltery drain and faucet: move fluid out of the smeltery; the faucet's output is one fluid per tick.
- Casting table, casting basin and casting channel: molten metal to cast items; the channel carries fluid between machines.
- Lava tank (two variants): stores lava in the nether and overworld variants.
- Seared blocks (block, nether block, slab) and speed blocks (block, slab): the seared-stone building set.
- Tool station: builds tools from parts; has a result slot and a gui.
- Tool forge: a tool station variant for repairs and modifiers.
- Crafting station: a workbench with extra slots and a result slot.
- Furnace slab and frypan: furnace and frying pan machines.
- Part crafter: builds tool parts from a pattern and material.
- Pattern shaper: builds pattern pieces from a shape.
- Pattern chest: stores patterns.
- Battlesign: a sign-shaped tool block with a gui.
- Drying rack: food and item drying block.
- Landmine: see section 2.

## 4. Tools, armor, items

### 4.1 Tool materials (all numbers as in the source)

Field order: id, name, harvest level, durability, mining speed, attack, handle modifier, reinforced, stonebound, style colour code, colour (RGB int).

| id | name | harvest | durability | mining speed | attack | handle | reinforced | stonebound | style | colour |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | Wood | 1 | 97 | 350 | 0 | 1.0 | 0 | 0.0 | yellow | 7690273 |
| 1 | Stone | 1 | 131 | 400 | 1 | 0.5 | 0 | 1.0 | gray | 8355711 |
| 2 | Iron | 2 | 250 | 600 | 2 | 1.3 | 1 | 0.0 | white | 14342874 |
| 3 | Flint | 1 | 171 | 525 | 2 | 0.7 | 0 | 0.0 | dark gray | 4737096 |
| 4 | Cactus | 1 | 150 | 500 | 2 | 1.0 | 0 | -1.0 | dark green | 1206539 |
| 5 | Bone | 1 | 200 | 400 | 1 | 1.0 | 0 | 0.0 | yellow | 15592394 |
| 6 | Obsidian | 3 | 89 | 700 | 2 | 0.8 | 3 | 0.0 | light purple | 11173877 |
| 7 | Netherrack | 2 | 131 | 400 | 1 | 1.2 | 0 | 1.0 | dark red | 8598072 |
| 8 | Slime | 0 | 500 | 150 | 0 | 1.5 | 0 | 0.0 | green | 7254117 |
| 9 | Paper | 0 | 30 | 200 | 0 | 0.3 | 0 | 0.0 | white | 16777215 |
| 10 | Cobalt | 4 | 800 | 1400 | 3 | 1.75 | 2 | 0.0 | dark aqua | 2324189 |
| 11 | Ardite | 4 | 500 | 800 | 3 | 2.0 | 0 | 2.0 | dark red | 10825728 |
| 12 | Manyullyn | 5 | 1200 | 900 | 4 | 2.5 | 0 | 0.0 | dark purple | 7551141 |
| 13 | Copper | 1 | 180 | 500 | 2 | 1.15 | 0 | 0.0 | red | 13394960 |
| 14 | Bronze | 2 | 550 | 800 | 2 | 1.3 | 1 | 0.0 | gold | 13277526 |
| 15 | Alumite | 4 | 700 | 800 | 3 | 1.3 | 2 | 0.0 | light purple | 16754665 |
| 16 | Steel | 4 | 750 | 1000 | 4 | 1.3 | 2 | 0.0 | gray | 10526880 |
| 17 | Blue Slime | 0 | 1200 | 150 | 0 | 2.0 | 0 | 0.0 | aqua | 6729392 |
| 18 | Pig Iron | 3 | 250 | 600 | 2 | 1.3 | 1 | 0.0 | red | 15771812 |
| 31 | Thaumium | 3 | 400 | 700 | 2 | 1.3 | 0 | 0.0 | purple (§5) | 5325692 |

- Material 31 is added only when the Thaumcraft item is found; otherwise it is absent.
- Materials 0 to 18 are always added.
- Reinforced: the level of unbreakable-by-wear reinforcement the material gives to a tool's head or handle slot.
- Stonebound: the bonus the material gives when worn in stone-type harvest.

### 4.2 Bow, arrow, bowstring and fletching materials

Bow material: id, draw speed, maximum speed. Listed for every id that the mod registers (Thaumium id 31 is conditional, see 4.1).

| id | draw speed | max speed |
|---|---|---|
| 0 | 18 | 3.0 |
| 1 | 90 | 1.0 |
| 2 | 54 | 5.2 |
| 3 | 90 | 1.0 |
| 4 | 20 | 3.4 |
| 5 | 38 | 3.0 |
| 6 | 109 | 1.0 |
| 7 | 80 | 1.0 |
| 8 | 28 | 4.2 |
| 9 | 10 | 1.1 |
| 10 | 45 | 5.3 |
| 11 | 55 | 4.9 |
| 12 | 50 | 5.0 |
| 13 | 40 | 4.9 |
| 14 | 45 | 5.1 |
| 15 | 45 | 5.0 |
| 16 | 60 | 5.5 |
| 17 | 21 | 4.0 |
| 18 | 42 | 5.2 |
| 31 | 35 | 4.75 (Thaumcraft only) |

Arrow material: id, mass, break chance.

| id | mass | break chance |
|---|---|---|
| 0 | 0.69 | 0.5 |
| 1 | 2.05 | 1.0 |
| 2 | 3.3 | 0.8 |
| 3 | 1.325 | 1.0 |
| 4 | 0.76 | 1.0 |
| 5 | 1.69 | 1.0 |
| 6 | 2.4 | 1.0 |
| 7 | 1.5 | 1.3 |
| 8 | 0.22 | 0.0 |
| 9 | 0.69 | 10.0 |
| 10 | 3.0 | 2.0 |
| 11 | 1.25 | 2.0 |
| 12 | 2.25 | 1.0 |
| 13 | 2.7 | 1.1 |
| 14 | 3.2 | 1.2 |
| 15 | 1.1 | 0.7 |
| 16 | 3.6 | 0.9 |
| 17 | 0.22 | 0.0 |
| 18 | 3.0 | 0.5 |
| 31 | 1.8 | 0.5 (Thaumcraft only) |

Bowstring material (id, value, durability, draw speed, flight speed, colour): 0 (2 value; 1.0, 1.0, 1.0; 15658734); 1 (Thaumcraft only, value 2; 1.0, 0.8, 0.9; 6536409); 2 (Natura only, value 2; 1.2, 1.1, 1.2; 15941967).

Fletching material (id, value, accuracy, break chance, mass or durability modifier, colour): 0 (value 2; 95.0, 0.05, 1.0; 16777215); 2 (value 2; 100.0, 0.005, 0.8; 8570995); 3 (value 2; 100.0, 0.005, 0.8; 7653575); 4 (value 2; 98.0, 0.02, 1.4; 7661767). Fletching id 1 is a leaf material (accuracy 75.0, break chance 0.0, mass 2.5).

Arrow shaft material (id, mass-like value, flight value, ratio, colour): 0 (1.0, 1.0, 0.15; 8807718); 1 (0.95, 1.8, 0.02; 15591103); 2 (1.5, 0.5, 0.66; 13107079); 3 (1.2, 0.9, 0.08; 16773933). Shafts 0 and 1 are also made from the tool rod. The meaning of the middle parameters is not confirmed from the source; the numbers are copied as they are.

### 4.3 Tools and parts (section left: see section 10)

- Tools: pickaxe, shovel, hatchet, broadsword, longsword, rapier, frying pan, battlesign, dagger, chisel, scythe, lumber axe, cleaver, excavator, hammer, battleaxe, cutlass, mattock, shortbow, longbow, crossbow, arrow, javelin, shuriken, throwing knife, potion launcher.
- Parts: rod, pickaxe head, shovel head, axe head, sword blade, large guard, medium guard, crossbar, binding, tough binding, frying pan head, battlesign head, knife blade, chisel head, large rod, broad axe head, scythe blade, excavator head, large blade, hammer head, large plate, bowstring, fletching, arrowhead, arrow shaft, shuriken part, bow limb, crossbow limb, crossbow body, bolt.
- Which parts each tool takes and the base numbers per tool: NOT YET READ (section 10).

### 4.4 Armor, food and items

- Wood armor set (helmet, chestplate, leggings, boots), armor pattern.
- Travel gear: goggles, vest, wings, boots, gloves, belt; knapsack; heart canister; diamond apple.
- Food: jerky (beef, pig, chicken, sheep, fish, zombie, blue slime, blood), golden head, strange food, special food, oreberries (iron, gold, copper, tin, aluminum, essence).
- Materials: ingots, nuggets, dusts and crystals for each metal (copper, tin, aluminum, bronze, alubrass, alumite, steel, cobalt, ardite, manyullyn, obsidian, pig iron, iron), blue slime crystal, slime crystal, lava crystal, mossball, necrotic bone, paper stack, silky cloth, silky jewel, glue ball, essence crystal, seared brick.
- Patterns: blank pattern and wood patterns per part; metal patterns per part plus ingot, gem and nugget casts; gear cast.
- Manual, title icon, filled buckets, creative modifier, glove.

## 5. Recipes and registry

- Tool recipes are assembled from the part items by the tool station (section 3); the part recipe is a pattern plus a fluid or material.
- Part mapping: each material id maps to a pattern output for each part pattern (the registry calls this part mapping).
- Default part and shard materials are set for the materials that the mod adds.
- Weapon recipes (shuriken, throwing knife, javelin, shortbow, longbow, crossbow, arrow, bolt) are the same shape: fixed parts plus the bow or ammo parts.
- Exact crafting grids for the non-tool recipes: NOT YET READ (section 10).

## 6. Modifiers

Modifiers are added by an item. Only those with their item and limit read so far are listed; the rest are in section 10.

- Redstone: item and block; limit 2 (modifier id "redstone", each item adds 2 to a tool's cap).
- Lapis: item and block; limit 10.
- Piston: piston item; limit 3.
- Windup: redstone item and block; limit 2.
- Diamond: diamond item; durability bonus 500, level 3 (diamond tier).
- Reinforced: obsidian plate; limit 16, level 1.
- Smite: holy soil; limit 14.
- Blaze: blaze powder; limit 7.
- Butter touch: silky jewel; limit 12.
- Auto-smelt (lava): material 7 (netherrack item); limit 6.
- Moss: material 6; limit 4 (level 3).
- Necrotic: material 8; limit 8 (level 1).
- Beheading: skull-type items; limit 13.
- Anti-spider: spider eye; limit 15.
- Ammo restock, tool repair, flux, creative tool modifier: no item limit read yet.
- Glove modifiers: speed (redstone items, levels 1 and 9); climb.
- Armor modifiers: boolean and integer kinds, lead boots, thaumic vision; travel modifiers: double jump, repair.
- Tier modifiers: "Tier1Free", "Tier1.5Free", "Tier2Free" (extra modifier tokens).

Modifier-to-item mapping for all other modifiers: NOT YET READ (section 10).

## 7. Smeltery, alloys and casting

- Smeltery: a multiblock; the size rules and capacity are NOT YET READ (section 10).
- Molten fluids (registered): aluminum, alumite, ardite, bronze, cobalt, copper, electrum, emerald, ender, enderium, gold, glass, iron, invar, lead, lumium, manyullyn, mithril, nickel, obsidian, platinum, signalum, silver, steel, seared stone, tin, pig iron, blue slime.
- Blood, glue and liquid slime are separate fluids (a blood fluid, a glue fluid, a slime fluid).
- Molten fluid temperatures: NOT YET READ (the registration calls carry numbers, but their meaning and values are not confirmed; section 10).
- Alloys, melting amounts and casting amounts: NOT YET READ (section 10).

## 8. World and entities

- Entities: arrow, bolt, dagger, javelin, shuriken, throwing knife, launched potion, fancy item, primed slime explosive, landmine firework, crystal, crystal guardian, blue slime, king blue slime, metal slime, cart.
- Blue slime has a natural spawn entry (the spawn call's numbers are 4 and 20; their exact meaning and the biome set are not yet read). King blue slime is a boss-type mob (not yet read in detail).
- Entity tracking ranges: 32 blocks for projectiles, 64 for slimes, 3 for crystals and potions, 5 update ticks for most.
- Ores, oreberry bush generation, slime islands, slime trees, surface ore generation, plant generation, villages: NOT YET READ (section 10).

## 9. Hazards and things to keep

- Molten metal burns: fluid in the smeltery and channels damages entities that touch it (a custom damage source exists).
- Slime explosives and landmines break blocks when primed.
- Punji stakes and barricades: their effect on entities is not yet read.
- Tools never vanish at 0 durability: they break and can be repaired, as in the original.
- Never lose or double an item or fluid: smeltery and casting must keep totals.
- Villager trades and the workshop house: NOT YET READ.

## 10. Hooks needed and what is left

Hooks needed (kind only, no names):
- Block and item registration with per-meta variants (materials, ores, glass and paint variants).
- Tile entities for the smeltery, drain, faucet, casting, lava tank, tool station and forge, crafting station, furnace, frying pan, battlesign, pattern shaper, part crafter, pattern chest, drying rack, landmine and servant blocks.
- Fluid registration and a fluid-block per molten metal; a fluid-container item.
- Entity registration for projectiles, mobs and the primed explosive; spawn table entries for blue slime.
- Custom damage sources for molten fluid and smeltery burns.
- Gui containers and screens (section 3 list, features JSON).
- World generation hooks for ores, slime islands and trees, oreberries and villages; village trade hooks.
- Achievements and the manual book.

Left for the next map pass (in order, as the brief requires):
1. Tools: parts each tool takes and its base numbers (durability, mining speed, attack per tool).
2. Modifiers: items and limits for every remaining modifier.
3. Molten fluids: temperatures and units.
4. Alloys, melting and casting amounts.
5. Smeltery size rules.
6. Ores and oreberries with generation numbers.
7. Slime islands.
8. Villager houses and trades.
9. Non-tool crafting grids (tool station, crafting station, drying rack).

## 11. Integration (optional other mods, not ported)

One line each; none is ported. Each is an optional support path in the original, gated on the other mod being present (the plugin names are as the source lists them; what each does beyond its name is not yet read):
- Thaumcraft: adds the Thaumium material and its bow and arrow numbers (section 4).
- Natura: adds a second bowstring material.
- Forge Multipart (fmp): multipart support.
- Gears: gear integration.
- IC2: integration.
- Applied Energistics 2, BuildCraft, Mystcraft, RF Tools (imc plugins): inter-mod messages.
- Mine Factory Reloaded (mfr): integration.
- NEI and Waila: recipe display and tooltips only.
- Thermal Foundation (te4): integration.
- ubc: integration (not yet read).
- OpenBlocks: a dev null item is looked up.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### block_entities

# tconstruct: block entities (part `block_entities`)

Source read: the decompiled 1.7.10 build 991 logic and GUI classes listed in the part file, plus the smeltery controller, drains, faucet, casting, tool station, part builder, stencil, pattern chest and drying rack logic the brief names. Not read in this pass: the library recipe tables (smeltery melt temperatures, fuel values and duration, casting recipes, drying recipes, pattern values), the smeltery container and slot positions, the tool station and stencil slot grids, the config flags, and the part builder's recipe lookups. Anything below marked "not read" is open.

## Smeltery controller (multiblock master)
Class: SmelteryLogic (InventoryLogic, active, facing, fluid tank, multi-servant master).
- Structure: a rectangle of smeltery bricks (smeltery or nether variant) on the bottom layer, each bottom brick at metadata 2 or higher; the rectangle's size constant is 7 a side (enforcement not read). Layers stack up from the bottom, and servant tanks (lava tanks) count as structure. A placement check runs every 20 ticks while invalid; the controller is inactive until the whole shape checks out.
- Capacity: 1440 mB per block of the cross-section, times the number of layers. One inventory slot per block of the cross-section and layer (maxBlockCapacity = blocks per layer * layers).
- Tick: every 4 ticks, fuel burns down by 4, then items heat. Every 60 ticks it scans the interior for entities.
- Fuel: when the burn timer runs out and the smeltery is in use, it drains 15 mB of a smelting fuel from the active lava tank (the bottom-first tank that holds fuel, else the first tank). Each refill adds that fuel's duration to the timer and sets the heat to the fuel's power. No fuel left: the timer stays at 0 and nothing heats (items freeze, nothing is lost). With no valid structure the temperature reads 20.
- Melting: each slot has a melting temperature (the item's liquify temperature, times 10). Heat per step adds (heat / 100) to the slot's stored temperature, capped at the fuel heat. At melting temperature the item is removed, its metal is added to the molten list (no room: it stays), and the molten list is re-mixed into alloys. A melted slot resets to 20.
- Items that cannot melt (melting temperature 200 or less) are ignored; the controller is in use only while a meltable item sits in a slot.
- Molten storage: one list of fluids, total limited by capacity. Fill adds or merges into an existing fluid; drain takes from the first fluid in the list.
- Dropped items: with no molten metal, item entities inside the interior are pushed into empty slots, one item per slot, the rest stays on the ground.
- Mob damage (every 60 ticks, only when molten metal is present and there is room): entities inside take 5 damage with the smeltery damage source and are melted into fluid:
  - villager: 40 mB adult, 5 mB baby, emerald fluid (config flag);
  - enderman: 125 mB, ender fluid;
  - iron golem: 40 mB, iron fluid;
  - horse: 108 mB, glue fluid (config flag);
  - other living, not a player: 40 mB adult, 5 mB baby or player, blood fluid.
  The config flags decide villagers and horses; decision: both on (the original default is not read).
- Reads: the controller's gauges are drawn by the smeltery GUI at the lines read (a 52x52 tile at texture (176, 76), a scrolling molten list, and the fuel and temperature bars); their meaning is not confirmed in this pass.

## Smeltery drain (multi-servant output)
Class: SmelteryDrainLogic. Facing block on the smeltery wall. Only works while its master is valid; it reports a fluid only when that fluid is in the master's molten list. Fill, drain and comparator strength read in the outline only.

## Lava tank (multi-servant fuel store)
Class: LavaTankLogic. Holds 4000 mB of one fuel. Fill, drain and the comparator strength (0 to 15 from the fill level) are routed through the master. Counts as structure and as the fuel source.

## Faucet
Class: FaucetLogic. Facing block with a redstone-powered active flag. Pulls up to 144 mB from the fluid handler in front of it at the same height and pushes it into the handler below. Each tick it lowers its buffer by 6 mB; when empty, it tries to pull again, and stops (active false) when nothing can move.

## Casting table and casting basin (single-slot casting, shared logic)
Class: CastingBlockLogic, subclasses CastingTableLogic and CastingBasinLogic (each just selects its own casting events). Slot 0 is the cast (pattern or mold), slot 1 is the result.
- Capacity: the recipe's casting amount, else 144 mB; a pattern cast scales that by its cost * 0.5.
- Pouring: when the liquid fills the cast to capacity, a casting delay starts (the recipe's cool time). Fill is refused when a result already sits in slot 1, or when no recipe matches.
- Cast: at zero delay, the recipe result goes to slot 1 and the cast is consumed unless the event keeps it. A pattern result swaps into slot 0 and the old cast moves to slot 1.
- Render offset drops 6 per tick for the pour animation.
- Interaction: right click with an empty held hand and no liquid inserts the held stack into slot 0 (stack limit applies); with a result or cast present it removes slot 1 (or slot 0) to the player.

## Casting channel (fluid splitter)
Class: CastingChannelLogic. Internal tank 432 mB, 144 mB moved per tick. Splits its fluid evenly among connected outputs (down is excluded, and the side it was fed from is excluded). Per-side sub-tanks hold what each output takes. Clicking changes which sides are outputs (changeOutputs, not read in detail).

## Drying rack
Class: DryingRackLogic (one slot). Each tick while a drying time is set, the counter rises by 1; at the time, the slot item becomes its drying result. Setting or taking the item resets the time to that item's drying time (0 if empty). Recipe values are not read.

## Tool station (base) and tool forge
Classes: ToolStationLogic (output slot 0, base tool slot 1, part slots 2 and 3), ToolForgeLogic (same, with a 4th part slot 4).
- Base is a modifiable tool: any listed part is applied as a modifier (output = modified copy). With no parts, the output is a plain copy.
- Base is not modifiable (a part set): build a new tool from base and parts with the given name. The station only replaces an existing output when that output lacks the "built" tag. The forge always replaces the output.
- A non-empty name renames the output.
- Slot layouts beyond the logic indexes (slot coordinates, slot classes) are not read.

## Part builder (part crafter)
Class: PartBuilderLogic. Two halves: top and bottom.
- Inputs: slot 0 top pattern at (40, 27), slot 1 bottom pattern at (40, 45); slot 2 top material at (58, 27), slot 3 bottom material at (58, 45).
- Outputs: slots 4 and 5 (top) at (102, 27) and (120, 27); slots 6 and 7 (bottom) at (102, 45) and (120, 45). Output slots are take-only.
- Build: the top parts come from the top pattern, the bottom pattern and the top material (PatternBuilder lookup); the bottom likewise.
- Cost: taking a part (click on an output) removes ceil(pattern cost / material value) of the matching material from slot 2 or 3. Once both outputs are empty, the half is ready to craft again.
- Chest side variant: the same slots at (156, 27), (156, 45), (174, 27), (174, 45) and outputs (218 and 236, 27 and 45).

## Stencil table
Class: StencilTableLogic. One selected pattern (selectedStack) chosen by a button grid; the table's slot takes a stack from slot's side. A drawn 18x18 tile at (47, 34) in its GUI (whether it is a slot is not confirmed); buttons 18x18 on a grid. Slot logic beyond selection is not read.

## Pattern chest
Class: PatternChestLogic. Accepts pattern items only. Slot grid at x = 8 + 18*row, y = 18 + 18*column (10 rows per column in the container); the column count is not read.

## Furnace (tool side)
Class: FurnaceLogic. Slot 0 input at (56, 17), slot 1 fuel at (56, 53), slot 2 output at (116, 35) (take only). Smelts with the furnace recipes. Flame gauge is 14 wide at (56, 36 + 12 - h) and grows with the burn time; progress arrow at (79, 34) grows with cook progress across 16 pixels. Gauge scale constant is 200. Sides: top input 0, bottom outputs 2 then fuel 1, side fuel 1.

## Frypan
Class: FrypanLogic. Fuel slot 1 at (26, 45). Cook grid of 8 slots (2 to 9) at (70 + 18x, 27 + 18y), x 0 to 3, y 0 to 1. Cooks each cook-grid item into its result, stacks it into a matching slot up to the stack limit, else into an empty grid slot; consumes one input per cook. Fuel gauge at (+27, 40 - fuel). Progress arrow at (+140, +8).

## Crafting station (tinker table)
Class: CraftingStationLogic. Links a chest on each side, a double chest, a pattern chest and a furnace nearby (fields). Can mark itself a tinker table or a stencil table. Container slot grid at (8 + 18x, 19 + 18y) for linked chests; not read beyond that.

## Battlesign
Class: BattlesignLogic, five lines of text, set and read by the sign GUI. Not read beyond the outline.

## Equip logic (base)
Class: EquipLogic. One equipped item held by a tool block; the base of the tool station variants.

## Liquid texture helper
Class: LiquidTextureLogic. Stores which liquid texture a block shows (one index), saved with the tile and sent to clients.

## Gauge and slot notes for the GUIs
- Smeltery: texture regions read at lines 137 to 245 of its GUI (the side panel, the 52x52 tile, the scrollable molten list and item grid, the scroll bar). The container slot placements are in the smeltery inventory package, not read.
- Tool station: background 176 x field height, a 112 x 22 bar, and icon slots at slotX/slotY (arrays not read).
- Part builder, furnace, frypan, pattern chest, stencil table, crafting station: positions above.

### blocks

# Tinkers' Construct: blocks part

Source: assets/decompiled/TConstruct-1.7.10-1.8.8.build991, the block classes of the world, smeltery, mechworks and slime packages (17 files read, one pass each). Registration names come from the registration calls in the smeltery, world and tools setup classes (grep of `GameRegistry.registerBlock`, not a full read). Not read: the tile entities, item blocks, the landmine's explosion class and screen, the glass pane subclasses, the renderers, the fluid helper.

## Slime plants

### slime_leaves (SlimeLeaves)
Leaves block, one variant (metadata 0). Full cube, no tint. Hardness 0.3. Fancy and fast sprites chosen by the graphics setting. Breaking it drops a slime sapling with chance 1 in 35 (fortune lowers it, floor 1 in 15), and strange food with chance 1 in 80 when metadata bits 0-1 are 0 (fortune lowers it, floor 1 in 20). Creative list: one entry. Counts as leaves for tree decay.

### slime_sapling (SlimeSapling)
Sapling, one variant (metadata 0, texture "slimesapling_blue"). Cross-plane sprite; box x 1.6-14.4, y 0-12.8, z 1.6-14.4 px. Hardness 0.0, grass sound. Plants on grass, dirt, slime grass and crafted soil. Random tick: at 1 in 10, when light 9 or more is above, sets metadata bit 8 (stage 1); at the next such tick it grows a slime tree (tree generator with parameters 5, 4, 1, 0; the generator is not in this part). Bone meal, or a player with creative mode, does the same step at once. Failed tree growth restores the stage. Harvest: the sapling itself.

### slime_grass_tall (SlimeTallGrass)
Tall plant, one variant. Cross-plane box as the sapling, y to 12.8 px. Hardness not set here (inherits the plant's default). Harvest drops ground seed from the grass-seed helper with chance 1 in 8. The item it would drop by itself is none. Sheared: drops itself with its metadata.

## Slime fluids

### liquid_slime (SlimeFluid, registered "liquid.slime")
Fluid block of blue slime, still and flowing sprites "slime_blue" and "slime_blue_flow" (flow on the four sides). Flows like a classic fluid. Random tick: at 1 in 100, when the source (metadata 0) has space in a 3-block cube, spawns a blue slime at the block above; 1 in 300 of those is a king blue slime. Creative list: none.

### liquid_glue (GlueFluid, registered "liquid.glue")
Finite fluid, still and flowing sprites "liquid_glue" and "liquid_glue_flow". Entities inside: horizontal and vertical velocity multiplied by 0.1 each tick (x and z only; the vertical multiplier is not in this code). Living entities get two potion effects: one for 20 ticks at amplifier 4 and one for 30 ticks at amplifier 4. Effect ids are read as constants of the potion class; their names are not confirmed here. Decision: use the movement-slowing and mining-slowing effects of the port's own potion set.

### molten_metal (LiquidMetalFinite, one class per metal, texture name passed in)
Molten metal fluid, finite. Sprites "tinker:<texture>" (still) and "<texture>_flow" (flow). Light 0. Living entities inside: horizontal velocity x0.4. Non-item entities not fire immune take 4.0 damage (lava-type) and are set on fire for 15 seconds. The list of metals and their textures is set where the molten fluids are made (not read here; open).

## Smeltery blocks

### casting_channel (CastingChannelBlock, registered "CastingChannel")
Container block with a tile entity (block_entities part). Not opaque, no normal-cube light, light passes. Hardness 1.0, resistance 10.0. Box y 6-10 px, full x and z (0,6,0,16,10,16); drawn by the channel renderer (model id from the renderer, not read here). Sprite "searedstone" on every face. Right-click: when the held item is the casting channel item, the click does nothing (the item is placed); otherwise it changes the channel's output side, through the tile entity (`changeOutputs`). No screen. No facing.

### lava_tank (LavaTankBlock, registered "LavaTank"), lava_tank_nether (registered "LavaTankNether", texture prefix "nether")
Tank container with a tile entity holding one fluid tank (block_entities part). Hardness 3.0, resistance 20.0. Not opaque, light opacity 1, custom model (tank renderer, model id from it), rendered per pass. Light value from the tile's brightness. Nether variant: same, sound set to the stone-type constant, sprites prefixed "nether_" (e.g. "nether_lavatank_side").

Variants by metadata (metadata 3 and above act as 0):
- 0 "Lava Tank": sides "lavatank_side", top and bottom "lavatank_top".
- 1 "Gauge Tank": sides "searedgague_side", top "searedgague_top", bottom "searedgague_bottom" (the sprite name is spelled "gague" in the original; the variant is a fluid-level gauge by its name).
- 2 "Window Tank": sides "searedwindow_side", top "searedwindow_top", bottom "searedwindow_bottom".

Creative list: metadata 0, 1, 2. Right-click with a held item: a fluid container (bucket or fluid item) that the held item can fill: the whole amount must fit, then fills, consumes one item (or returns its container), and survives in creative. A held empty bucket: drains the tank into it when the tank holds a fillable fluid; with a stack of more than one, the filled bucket goes to the inventory or drops at the player's feet. Always consumes the click when the held item is a fluid container or bucket; does nothing otherwise.
Breaking (player): costs the player 0.025 exhaustion; drops the tank item with its metadata; if the tank holds fluid, the item carries an NBT "Fluid" tag with the fluid. Dropped only when the player is not in creative, or is sneaking. Drop: a single item with pickup delay 10 ticks, only when the game rule for tile drops is on. Placing a stack with a Fluid tag restores that fluid into the new tank.
Neighbour update: tells its servant logic the master changed. Comparator: has an override; the output is the tank's comparator strength.

## Molten and pane blocks

### pane_base (PaneBase, base of the glass panes)
Stained glass pane family, one subclass per colour set. Sprites from a folder and a list of names, "<folder><name>" and "<folder><name>_side" per entry (side sprite on the thin edges). Not opaque, not normal cube. Renders with the pane model (model id from the pane renderer). Creative: one entry per name. Connect rules come from the stained-pane base; not read. Concrete panes ("GlassPane", "GlassPaneStained") are in the smeltery package and are not in this part (open).

## World blocks

### ore_gravel (GravelOre, registered as the gravel block of the world)
Falling sand-type block, six variants by metadata: 0 iron, 1 gold, 2 copper, 3 tin, 4 aluminum, 5 cobalt. Sprites "ore_<metal>_gravel". Hardness 3.0 for variants 0 to 4 and 10.0 for variant 5 (cobalt). Sand sound. Material is the falling-block material. Drops: the ore-gravel item, damage value equal to the metadata. Falls when unsupported, as sand does. Creative: all six. Harvest tool and level: inherited from the sand base (not set here).

### meatblock (MeatBlock, registered "tconstruct.meatblock")
Wood-type block, hardness 1.0, a sound constant of the base (named by the field, not by its sound). Sprites: "ham_skin" and "ham_bone"; the bone sprite is drawn on the two faces along its axis, skin on the rest. Metadata: bits 0-1 kind, bits 2-3 axis (0 vertical, 1 north-south axis, 2 east-west axis). Placement sets the axis from the clicked face. Drops itself. Breaking it runs the leaves-decay check on every block within 4 blocks. Beacon base. Not replaceable by placement. Decision on variants: the original indexes its two sprites with kind times 2 (0, 2, 4, 6), so kinds 1 to 3 read past its array, and only kind 0 is listed in creative. The port keeps one variant (kind 0, named "Meat Block") and ignores the other kinds.

### oreberry_bush (OreberryBush, the cave berry bush class; instances are made in the world setup, not here)
Leaves-base plant, not opaque, grows in the dark. Stages by metadata: 0-3 small (box x 4-12, y 0-8 px), 4-7 medium (x 2-14, y 0-12 px), 8-11 full (x 1-15, y 0-16 px), 12-15 ripe (same box as 8-11, with berries). Random tick: at 1 in 20, when the light level is below 10, adds 4 to the metadata (stages 0 to 4 to 8 to 12) up to 12. Right-click or breaking a ripe bush: returns the bush to stage metadata minus 4 and spawns 1 to 3 cave berries (damage value = type plus the bush's berry offset); an unripe bush gives nothing. Walking into it hurts non-item entities for 1 point (cactus-type damage). Planting: a bush can be planted on a cave plant base; stage 8 and up. Sprites "crops/<name>_fast" and "crops/<name>_fancy" per bush type. Creative: stages 8 up to 8 + the bush's subtype count. Hardness 0.3. Harvest: none (the harvest action gives the berries).

### stone_ladder (StoneLadder, registered "decoration.stoneladder")
Ladder with one sprite "ladder_stone" on every face. Four horizontal facings from the wall it hangs on (ladder rules inherited). Hardness not set (inherited). Creative tab: the decoration tab. Climbing: the ladder base.

### wood_rail (WoodRail, rail with no power)
Rail that does not power. Sprites "woodrail" (straight pieces) and "woodrail_turn" (curves, metadata 6 and up). Max speed 0.3 for carts. Breaks like a rail when the block under it or beside it is removed (rail support check, not a flat rule). Shapes: the rail-base layouts (straight and sloped and curves), metadata as the base. Drops the rail item. Hardness inherited.

## Redstone and traps

### landmine (BlockLandmine, registered "landmine", explosion is a separate class)
Container block with a tile entity (block_entities part). Not opaque, not normal cube, rendered by the landmine renderer. Light: when the camouflage slot holds a block item, the mine gives that block's light; else none. Scheduled tick delay 20 ticks. Explosions do not destroy blocks (the explosion check always refuses). Hardness and resistance not set here (inherit the container default).

Placement: a clicked face attaches it: bottom face, top face, north, south, east or west, each as metadata 0, 5, 4, 3, 2, 1. Bit 8 of the metadata is kept through placement and rotation; its meaning is set in the tile logic (not read here). A mine on the floor or ceiling (metadata 5-6 and 7-0) turns to face the placer in four steps by yaw. A mine with no solid support on the attached side pops off (the support check drops it as an item).

Shape by attachment (pixels, x1 y1 z1 x2 y2 z2): floor (DOWN) 1,0,1,15,1,15; ceiling (UP) 1,15,1,15,16,15; north 1,1,0,15,15,1; south 1,1,15,15,15,16; east 15,1,1,16,15,15; west 0,1,1,1,15,15. Any other value is a full cube (the default).

Trigger (the sensitivity by the tile's trigger type): type 0 "everything": any non-spectator entity in its sensing box; type 1 "mobs": any living entity; type 2 "players": any player; type 3 (and any other value): no entity sensing, redstone only. Redstone power (indirect) also fires it. The sensing box: floor 0.125 inset, y 0-4 px; ceiling y 12-16 px; any other attachment: the whole block. Firing: when the sensing state is on and the tile holds items, it explodes (the explosion class, not read: radius and damage open); a random tick, a neighbour change and an entity stepping on it all check it. The triggering entity is passed to the explosion; with none, a primed TNT entity without source is passed. A sound plays first (click, volume 0.3, pitch 0.6), once per tile.

Breaking: when the tile exists and (the explode-on-break flag is off or it holds no items), the drop is the mine item with damage equal to the trigger type, plus each stored stack dropped with a small upward toss. Break by a cause other than explosion (not the 193 cause) and not while exploding. With the explode-on-break flag on and items inside, breaking explodes it. The flag is false in this class (set elsewhere, not read).

Right-click: opens screen 10 (the landmine screen, class not read), always consumes the click.

Variants: the mine item's damage value is the trigger type, so variants are: 0 "Landmine (any entity)", 1 "Landmine (mobs)", 2 "Landmine (players)", 3 "Landmine (redstone only)". Creative: all four. Decision on naming: the port's own names, the trigger types as above.

Sides and faces: its sprite is the camouflage block's sprite (camouflage item in the tile's slot 3) on every side; with no camouflage, its own sprite (the registration of its own sprites is not read here; open). Drops: the mine item only (the block's own drop is none).

## Not in this part

- BlockFalling: base class of falling blocks (no instance here; falls, removes itself and re-places one block below when unsupported, with a fall-instant static flag). No block of its own in this part.
- LiquidMetalFinite and TConstructFluid instances, PaneBase subclasses and OreberryBush instances: made in the smeltery and world setup (grep found the TConstructFluid helper only). Named in open questions.
- Renderers and model classes (BlockRenderCastingChannel, BlockSkinRenderHelper, BlockCastPage): client drawing, read by name only.

### entities

# tconstruct: entities (projectiles, thrown weapons, landmine, primed explosives, fancy item, cart, crystal)

Source: TConstruct 1.7.10 build 991 (decompiled). Numbers read from the code. Slimes and the king are in mobs.md and are not repeated here.
Read in this pass: the projectile base and its arrow, javelin, shuriken, throwing knife, dagger and launched potion; the landmine's projectile behaviour and firework; the primed explosive; the fancy item; the pull cart; the crystal; the renderers' transforms. Not read: the bolt entity, the bow ammo base, the ammo and modifier hooks, the landmine's other item behaviours, the explosion class, the cart's rail and rider physics beyond the constants below, and the cart's item list. Those are open and listed at the end.

## Shared projectile base (all arrow-like entities)

- Launch: the shooter's eye position, aim from yaw and pitch, then the velocity is set from the weapon's speed and accuracy (spread). Projectiles start with no ground-tilt offset.
- Flight: each tick the projectile moves along its velocity and checks blocks and entities on the segment. Velocity is scaled by (1 - slowdown) each tick, then gravity is subtracted. Under water it takes a stronger slowdown and emits bubbles.
- Entity hit box for projectiles: entities are hit when the ray passes within 0.3 blocks of their box. The nearest hit wins.
- The shooter cannot be hit until the projectile has flown 5 ticks. Creative-mode players are never hit. A player is hit only when the shooter can attack that player (team rules).
- Damage source: the damage is indirect, credited to the shooter (or the projectile if there is none). Fiery enchantment and knockback apply.
- Pick-up: a projectile fired by a player or by a dispenser is survival-pick-up only (pick-up mode 1). The item given back is the projectile's own stack (the weapon's or ammo's stack with its tags), not a generic arrow. This follows from the base's item-for-pick-up hook returning the stored stack; the vanilla pick-up path itself was not read.
- Crit: a critical hit adds (random 0 to 0.25 + min(0.75, distance / 25)) x (damage / 2 + 2).

### Damage formula (weapon projectiles that hit a living entity)

Inputs: speed = magnitude of the velocity at impact; flight ticks = ticks in air; distance = speed x (flight ticks - 1) + the straight-line distance between the shooter and the target (the root of summed axis differences).

1. Base attack is stored once on the stack (the first hit): Attack minus the modifier bonus (the first Mod-attack value / 24 + 1, when present). Total attack = Attack.
2. Damage = speed x base attack + (total attack - base attack).
3. Arrows only: damage = max(0, damage - total attack / 2).
4. A player-shot projectile asks each active tool modifier for a base attack bonus; the largest is added to a base bonus, which is added to damage.
5. Damage x the ammo's damage modifier.
6. Minus the stonebound bonus of the ammo; plus the shooter's enchantment bonus against living targets.
7. Damage is at least 1.
8. Player-shot projectiles add the sum of each modifier's attack damage (integer, from the modifiers).
9. Crit adds the crit term above.

### Impact on an entity

- Damage is dealt by the projectile's deal-damage hook. If it returns false (no damage dealt) the projectile is removed when bounce-on-no-damage is off (shuriken); otherwise it bounces: velocity x -0.1.
- Living targets get knockback: horizontal velocity from the projectile, scaled by (knockback tag + enchantment) x 0.6, plus 0.1 upward. The shooter gets the enchantment on-hit effects. A player shooter who hits another player gets the game-state change that shows a hit confirmation.
- Enderman targets: the projectile reverses direction and is not destroyed, nothing else.
- Otherwise, the Reinforced tag decides survival: the projectile is destroyed when rand(1..10) > Reinforced; if it survives it reverses its horizontal velocity (clamped to +-0.1), gets 0.2 upward velocity, is moved to the target's upper middle and becomes defused (it no longer hits again).
- Sound on entity hit: none for the base; the arrow plays its bow-hit sound.

### Impact on a block

- The projectile stops and sticks at a depth of its stuck depth x 0.05 into the block (stuck depth is per type below). It becomes defused, plays a wood sound when the block is wood, otherwise a stone sound, plus the block's own step sound.
- The block's entity-collision reaction runs (for example, pressure-type or ignition blocks respond to it).
- Stuck projectiles are removed after 1200 ticks (60 seconds) if the block is still the same. If the block changes, the projectile falls: velocity is scaled by a random 0 to 0.2 on each axis and it returns to flight.

### Per type

| Type | Speed of the launch (player) | Gravity | Slowdown | Stuck depth | Pierce or bounce | On impact | Pick-up |
|---|---|---|---|---|---|---|---|
| Arrow (weaponry) | from the bow's windup | Mass / 36 from the tags (if tagged), else the base gravity | base | 0.25 | Piercing: the armour-piercing shift = (Mass - 0.7) x 1.0, clamped to 0 .. damage. That part of the damage bypasses armour and uses the piercing arrow source; the rest is normal damage | BreakChance: after a block hit, removed with a break sound if BreakChance > random. Otherwise it sticks | yes (pick-up mode 1) |
| Javelin | from the throw | 0.07 | base | 0.5 | Bounce as the base; removed when the Reinforced roll says so | sticks in blocks | yes |
| Shuriken | from the throw | age / 8 x 0.018 (rises as it flies) | 0.15 | 0.8 | bounce-on-no-damage off: removed when it does no damage | sticks | yes |
| Throwing knife | from the throw | base | base | 0.3 + random 0..1 | Bounce as the base | sticks | yes |
| Dagger (tool) | throw pitch is max(-90, pitch - 20); spawns 0.16 behind and 0.1 below the eye | 0.1 | 0.02 | base 0.5 | none (see below) | on entity hit it does not use the damage formula; it runs the held tool's left-click ability on the target | yes |
| Launched potion | speed 1.0, pitch offset -10 (throwable) | 0.05 | base | not stuck | removed on impact | splash: see below | none, removed |

Gravity, slowdown and the base stuck depth of 0.5 are the defaults of the base where the type does not set them; the base gravity constant itself was not read in this pass (open).

Launch speed and inaccuracy for the bolt, arrow and shuriken come from each weapon; the weapon files were not read here (open).

### Dispenser launch

- A dispenser launches a projectile item with speed 6.0 (the base default) and a ballistic offset (vertical). A stack that is an ammo item gives up one unit of ammo (the launched copy keeps one); other items give up one item.
- A dispenser with empty ammo does nothing and keeps the stack.
- Dispensed projectiles are pick-up mode 1 and carry the reference stack as their return item.

### Landmine projectile behaviour (by the item inside)

The landmine fires the item it holds when its trigger runs. Behaviour from the code:

- Arrow item: fires an arrow entity with speed 1.1 and inaccuracy 6.0, pick-up mode 1, from the landmine's facing (horizontal and vertical offset +0.1).
- Snowball item: fires a snowball entity with the same speed and inaccuracy.
- Ender pearl item: fires an ender pearl. When the trigger is a living entity, the pearl is owned by that entity and placed at the landmine's position; otherwise it is placed without an owner.
- Any other item: nothing is fired. Only these three are offensive; the behaviour reports itself as offensive for every item it is given (open: the other item rules are not read).

### Landmine firework

- Spawns riding a rider (the player or entity on the landmine). Size 0.25 x 0.25. Initial velocity is a tiny random drift (Gaussian x 0.001) with 0.05 upward.
- Lifetime: 10 x (1 + flight level from the fireworks tag) + random 0..5 + random 0..6 ticks.
- Each tick: horizontal velocity x 1.15, upward +0.04 per tick; the rider's facing follows its velocity, smoothed by 0.2.
- Plays the launch sound once. Sparks are client-side.
- At the end of its life: sends the firework-burst effect and deals 200 damage to the rider with the firework-explosion source, then is removed. The stack is kept in the entity's data for the burst colours and saved with the entity.

## Primed explosive (explosive primed block)

- Size 0.98 x 0.98. Spawned by a placed block or source; it has a fuse of 80 ticks (4 s) and a placer (the living entity that set it off, kept for credit).
- Spawn velocity: random horizontal drift up to 0.02 blocks per tick and 0.2 upward.
- Each tick: gravity 0.04 downward, drag 0.98 on each axis. On ground: horizontal drag x 0.7 and vertical velocity x -0.5 (a bounce).
- Smoke particles each tick while the fuse runs. At fuse 0 it is removed and (server only) explodes at its position with radius 5 via the mod's mining explosion.
- The explosion flags: no fire spreading, block breaking on, items drop (the flags are read; the exact meaning of the explosion class's flags was not checked; open).
- Saved: the fuse (one byte). Not pushed by players; no hit box for non-players.

## Fancy tool item (dropped tool, FancyEntityItem)

- An item entity: it is immune to fire and lava (the fire-immunity flag is set).
- Lifespan: 72000 ticks (60 minutes) when placed by the world or created empty. When created with a stack, the lifespan is the item's own entity lifespan (default 6000 ticks, 5 minutes, for items that do not override it). An empty stack uses 6000.
- Damage: takes no damage from anything except the out-of-world source. Explosions and fire do not hurt it.
- Thrown from a player: the pick-up delay is 20 ticks and it keeps the thrower's velocity.
- Despawns when the lifespan runs out (the standard item countdown); it does not burn.

## Pull cart (CartEntity, the tinker pull cart)

- Size 0.98 x 0.7. A cart with 36 cargo slots (chest-style inventory, stack limit 64) and a fuel counter. Can be ridden when it has no cargo; it can be opened when it has cargo.
- Right-click while sneaking: it toggles following the player. Right-click with a coal item in hand on a fuel-type cart: adds 3600 fuel per item (fuel is consumed by the cart's motor; the consumption rule was not read; open).
- Physics constants: max speed on rails 0.4, on ground 0.4, in air sideways 0.4, in air vertically unlimited (-1). Drag: 0.997 when ridden, 0.96 when empty, 0.95 in the air.
- Damage: each hit adds 10 x damage to a damage counter and rocks the cart. At damage above 40 the cart is removed, its rider is dismounted, and it drops as an item with its cargo. Creative-mode players set the counter to 100 (instant break).
- Saved: cargo, fuel and the damage counter.
- Rendering: the cart model is drawn from the cart's rolling angle and direction; the texture is the pull-cart texture.

## Crystal (crystal guardian: creeper-based)

- The crystal is a creeper subclass with no code of its own: it behaves as a creeper (explosion, fuse, targeting) with the mod's entity id 2 (registration is per the entity registration step). Decision: no overrides, the creeper's behaviour is the behaviour; no separate stats were read.

## Client-side drawing (one line each)

- Arrow renderer: the arrow model is turned by facing and pitch, then the arrow model is drawn with a 45-degree roll.
- Javelin renderer: turned by facing and pitch, lays flat, rolled by the javelin's roll counter (13 per tick).
- Projectile base renderer: draws the projectile's item (the return stack) as a tool item in the entity-item render, using the projectile's own texture when it has no item.
- Shuriken renderer: turned by facing and pitch, rolled by the spin counter (33 per tick).
- Dagger renderer: turned by facing and pitch, rolled by the dagger's roll counter (20 per tick).
- Cart renderer: draws the cart model with the rolling angle, direction and the cart's texture.
- Breaking effect: a particle used when a tool breaks; a textured flat quad with the break texture.

## Attributes (what the mod must do)

- Every projectile flies with the speed, gravity and slowdown above, damages with the formula above, pierces only the arrow (armour piercing shift) and bounces or is removed as set per type.
- Blocks stop projectiles and they stick for up to 60 seconds, then fall; arrows can break on block impact by BreakChance.
- The landmine fires its held arrow, snowball or ender pearl and does nothing with other items.
- Landmine firework lifts its rider for its lifetime and then deals 200 damage.
- Primed explosives fuse 80 ticks, bounce on the ground, and explode with radius 5.
- Fancy tool items never burn or take damage; they despawn at 60 minutes (placed) or the item's lifespan (stacked).
- Pull carts hold 36 items, take fuel from coal, break at damage above 40, and keep cargo when they are saved.

## Open questions (decided)

- The bolt (crossbow ammo) entity was not read. Decision: it is an arrow-like projectile with the arrow's rules and the crossbow's own speed; the numbers wait for a re-read of its entity and the crossbow's launch call.
- The base gravity and slowdown constants were not read. Decision: the vanilla arrow values (0.05 gravity, no slowdown) until the base is read.
- Dagger impact: the dagger does not remove itself on hit in the override. Decision: it keeps flying through entities and is removed when it sticks in a block or times out at 1200 ticks, the base rule.
- Explosion flags on primed explosives: meanings unverified. Decision: fire spreading off, blocks break, items drop.
- Cart fuel consumption rate: not read. Decision: 3600 fuel per coal, one fuel unit per tick while moving, to be checked when the cart's motor code is read.
- Landmine behaviours for other items: only the three above were read. Decision: all other items fire nothing (safe default that never loses items).

### items

# tconstruct: items (tool builder, tool parts, modifiers, armour, accessories, food, misc items)

Source: TConstruct 1.7.10 build 991 (1.8.8 line), decompiled to assets/decompiled/TConstruct-1.7.10-1.8.8.build991. Read in this pass: ToolCore (durability, dig speed, break, right-click, repair), ToolBuilder (buildTool, buildReinforced, buildShoddy), AbilityHelper (damageTool, breakTool), ArmorCore (protection, damage, default tag), TravelGear, TravelWings, HeartCanister, Pattern, ToolPart, MaterialItem, TitleIcon, PotionLauncher, Jerky, GoldenHead, StrangeFood, DiamondApple, modifiers ModDurability, ModRepair, ModToolRepair, ModAttack, ModBlaze, ModPiston, ModSmite, ModAntiSpider, ModRedstone, ModLapis, ModCreativeToolModifier, GloveSpeed (outline only). Only outlined, not read: ArmorBasic, TArmorBase, TravelBelt, TravelGlove, Knapsack, ArmorPattern, Glove, DiamondApple (read), ToolShard, ToolPartHidden, CreativeModifier, SpecialFood, OreBerries, FilledBucket, GearCast, GloveClimb, TravelModRepair, HamboneItemBlock, BarricadeItem, ItemBlockLandmine, MetadataItemBlock, ArmorMod, ArmorPart, AccessoryCore. Not in this part's list: the tool classes themselves (hammer, excavator, mattock, scythe, battle sign, frying pan, lumber axe felling, stonebound and jagged traits), AbilityHelper's harvest and hit bodies (onBlockChanged, onLeftClickEntity), the lang-file item ids. Those are open gaps listed at the end.

## Shared tool numbers (ToolCore, ToolBuilder)

### Tool build (ToolBuilder.buildTool)
- Materials: head is the base (durability, attack, mining speed, harvest level, reinforced and shoddy from the head material). Handle, accessory and extra parts add to it by their role for the tool (`durabilityType` 2 = a full part: adds durability and attack and counts as a head; 1 = a handle part: counts as a handle and adds its handleDurability as a modifier).
- Durability: `(int)(sum_durability / heads * (0.5 + heads * 0.5) * modifier * tool.getDurabilityModifier())`, where modifier = handle multipliers combined as `modifier * (0.5 + handles*0.5) / handles` when handles > 0, else 1.0. With one part (heads 1) the factor is 1.0.
- Attack: sum of attack of the full parts divided by heads, plus the tool's base damage vs entity; rounded up by 1 if the division leaves a remainder.
- Mining speed and harvest level: from the head material; a second speed/harvest pair is stored for a handle, accessory or extra full part (dual-harvest tools).
- Unbreaking (stored as "Unbreaking"): the highest `reinforced` value of the parts.
- Shoddy: the average of the parts' shoddy (2, 3 or 4 parts).
- Modifiers: the tool's starting modifier slots (`getModifierAmount`). Each applied modifier uses one slot; default item tag starts at 3.
- Name: the given name, else the head material's default name for the tool.
- Tool NBT starts at Damage 0, Broken false, RepairCount 0 (added by the repair path), ModDurability 0.
- A tool with no matching recipe, an unknown material or an extra part with no valid match builds nothing (returns no item).

### Durability and damage (ToolCore, AbilityHelper)
- Max durability of a tool is its TotalDurability tag; `getMaxDamage` is a constant 100 for the bar; `getDamage` returns the percent `Damage*100/TotalDurability`, at least 1 when any damage is taken.
- Damage: `damageTool` applies Unbreaking first: each point of damage is removed with a 1-in-10 chance per Unbreaking level (so Unbreaking L means each point is ignored with probability L/10). Creative players take no damage. Damage that stays at or below 0 clears Broken and resets Damage to 0.
- When Damage + dmg exceeds TotalDurability, the tool breaks: Broken = true, the break sound plays. It is never removed from the inventory.
- A broken tool digs at speed 0.1 instead of 1.0 (`getDigSpeed`); it still works, slowly, until repaired.
- Each breaking of a block (`func_150894_a`) first runs every active tool modifier's after-break hook, then the ability helper's block-change handler (the lumber felling, mattock and hammer area: not read here).
- Right-click on the tool itself (not on a block): if the next hotbar slot holds a splash potion the tool uses it (and sets the potion's use), or a shuriken it throws it. Otherwise it does nothing. Right-click on a block is the ability helper's (not read).

### Repair (ModRepair, ModToolRepair)
- Usable only when Damage > 0 and every input is a part of the tool's head type (pattern id check). The inputs add their material value (`PatternBuilder` value) and count as items used.
- Repair amount = `(int)((50 * items + BaseDurability * 0.4 * materialValue) * mods) * repairCount / repairCost`, where:
  - mods = 0.7 with 0 modifiers left, 0.8 with 1, 0.9 with 2, 1.0 with 3 or more (more modifiers, less loss);
  - repairCount = `max(0.5, (100 - RepairCount)/100)`: each repair adds the items used to RepairCount, so repairs lose effect until the floor of 50% at RepairCount 50 and up;
  - repairCost = the tool's getRepairCost (its durability modifier, 1.0 by default).
- Damage drops by that amount, not below 0. Broken clears on each repair.
- The repair item is the head's pattern part, so a tool cannot be repaired with another material's part.
- Travel gear repairs with a vanilla material item (TravelModRepair, outline only).

### Modifier formulas (read)
- Durability (ModDurability): bonus durability += durability; ModDurability += modifier; TotalDurability = `(int)((Base + Bonus) * (ModDurability + 1))`, minimum 1; the mining level is raised to the modifier's level when the config allows it; Modifiers slot decremented.
- Attack (ModAttack): counts matching items per use toward a threshold and a maximum (the stored keyPair). Each time the accumulated count crosses the threshold, Attack +1. The first use spends a modifier slot.
- Knockback (ModPiston): counter max 10; Knockback += 0.1 per increase point.
- Fiery (ModBlaze): max 25, the Fiery counter += increase (the on-hit effect is in a combat handler, not read).
- Smite (ModSmite): max 36, AntiSpider (ModAntiSpider): max 4; both keep counters (the effect is in combat handlers, not read).
- Redstone (ModRedstone): max 50; MiningSpeed (and the second, handle and extra speeds) += increase * boost, where boost = `8 + ((current - 1) / 50) * 2`, plus 2 for each extra full part.
- Lapis (ModLapis): counter max 450 (the luck tooltip); at 100 a level-1 Fortune (harvest tools) or Looting (weapons); at 300 level 2; at 450 level 3.
- Creative lock (ModCreativeToolModifier): a stack with a target lock applies only to a tool of that name; mismatches are refused.
- Glove speed (GloveSpeed): max 100 (outline only, not read in full). Glove climb (GloveClimb): a plain on/off modifier (outline only).

## Tool parts and materials

### Pattern (items: pattern)
- 26 pattern types (index 0-25): ingot, rod, pickaxe, shovel, axe, swordblade, largeguard, mediumguard, crossbar, binding, frypan, sign, knifeblade, chisel, largerod, toughbinding, largeplate, broadaxe, scythe, excavator, largeblade, hammerhead, fullguard, bowstring, fletching, arrowhead.
- Material cost per part (`patternCosts`): ingot 2, rod 1, pickaxe 2, shovel 2, axe 2, swordblade 2, largeguard 1, mediumguard 1, crossbar 1, binding 1, frypan 2, sign 2, knifeblade 1, chisel 1, largerod 6, toughbinding 6, largeplate 16, broadaxe 16, scythe 16, excavator 16, largeblade 16, hammerhead 16, fullguard 6, bowstring 6, fletching 2, arrowhead 2.
- Output (`getPatternOutput`): the part item of its type for the material set's id (the part registry).

### Tool part (items: tool_part, tool_part_hidden)
- Texture names by material index: 0 wood, 1 stone, 2 iron, 3 flint, 4 cactus, 5 bone, 6 obsidian, 7 netherrack, 8 slime, 9 paper, 10 cobalt, 11 ardite, 12 manyullyn, 13 copper, 14 bronze, 15 alumite, 16 steel, 17 blueslime, 18 pigiron, 31 thaumium (only with Thaumcraft). Indexes 19-30 are blank.
- Creative list: indexes 0-18 (and 31 with Thaumcraft).
- Name: a per-material override if one exists, else the material name in front of the part name.
- tool_part_hidden: same item, not listed in the creative tab.

### Material item (items: material)
- 45 named materials (Java list): paper stack, slime crystal, seared brick, cobalt ingot, ardite ingot, manyullyn ingot, mossball, lava crystal, necrotic bone, copper ingot, tin ingot, aluminum ingot, raw aluminum, bronze ingot, alubrass ingot, alumite ingot, steel ingot, blue slime crystal, obsidian ingot, iron nugget, copper nugget, tin nugget, aluminum nugget, essence crystal, alubrass nugget, silky cloth, silky jewel, obsidian nugget, cobalt nugget, ardite nugget, manyullyn nugget, bronze nugget, alumite nugget, steel nugget, pig iron ingot, pig iron nugget, glue ball, seared brick (a second entry with the same name), ardite dust, cobalt dust, aluminum dust, manyullyn dust, alubrass dust.
- Open: "SearedBrick" appears twice in the list (index 2 and 44). Decision: keep index 2 as the seared brick and index 44 as an unused slot kept for save compatibility; no second item is registered.
- Ids for these are snake_case of the names, provisional until the lang file is read.

### Tool shard (items: tool_shard)
- A dynamic part item (DynamicToolPart): listed in the creative tab. Behaviour beyond that not read.

### Creative modifier (items: creative_modifier)
- Item that sets a TargetLock on a tool (the lock is a name check, see the creative lock modifier). Creative tab entries and tooltip read; its recipe is not.

### Gear cast (items: gear_cast)
- A pattern item: cost per gear (`getPatternCost`) and output (`getPatternOutput`) through the pattern registry. Not read further.

### Title icon (items: title_icon)
- Two meta values: 0 places a blue slime (a spawn: the mob is summoned on the clicked face), 1 places the king blue slime boss (spawned with the boss method, a player-owned spawn). It draws five achievement icons (tinkerer, preparedFight, proTinkerer, enemySlayer, dualConvenience); those are achievement art, not items.
- Right-click on a block consumes one item unless creative.

### Potion launcher (items: potion_launcher)
- Right-click with a vanilla potion in the inventory and not loaded: one potion is taken (not in creative) and stored on the launcher (Loaded = true, the potion's NBT kept), with a clank sound.
- Use is a charge-up use (the use duration is the launcher's, not read); the use triggers the potion throw path only through the swing.
- Left-click swing while loaded: a thrown potion entity is spawned from the player's position with the stored potion, Loaded and the stored potion are cleared, a bow sound plays. The swing returns true (the attack does not hit).
- Without a potion in the inventory, right-click does nothing.

## Armour

### Armour core (ArmorCore, library base)
- Each armour piece stores: Damage, TotalDurability (= BaseDurability + bonus), BaseDefense, MaxDefense, DamageReduction (flat), Modifiers (3 by default), Broken, Built.
- Protection: `current = base + (max - base) * ratio`, ratio = `(Total - Damage) / Total`. The damage absorbed is current/100 of the hit (max 100 per the protection record). A Broken piece gives 0 protection. Sources the game flags as unblockable get no reduction.
- Damage taken by armour: Damage += the damage amount. If Damage + amount exceeds Total, the piece becomes Broken, Damage resets to 0 and the piece stays in the slot with 0 durability shown as broken. It never vanishes. Repairs (ArmorCore repair path via the repair material) restore it.
- Default item (`getDefaultItem`): Modifiers 3, base and max defence from the piece, TotalDurability = its base durability.

### Travel gear (items: travel_helmet, travel_chestplate, travel_leggings, travel_boots; ids provisional)
- Base defence: head 0, chest 4, legs 2, boots 2. Max defence: head 4, chest 10, legs 8, boots 6.
- Durability: 1035 for each piece.
- Chest in water: horizontal velocity and upward/downward velocity x1.2 each tick, clamped to 0.2 per axis (swimming boost).
- Wings (travel wings, the chest variant with feather fall): when Feather Fall > 0, fall distance is capped at 2.5 blocks; terminal fall speed is `-0.4 + feather*0.08`, never softer than -0.05 (no fall while flying); sneaking caps it at -0.8. Feather Fall is a modifier-set level stored on the piece.
- Repair material: a vanilla item (its id is not resolved in this pass).
- Tooltip and model: outline only.

### Travel belt and travel glove (accessories: travel_belt, travel_glove)
- Accessories (AccessoryCore), one slot each, worn on the accessory line. Textures: travel_2.png (belt) and travel_1.png (glove). Glove traits: none beyond the accessory trait. Glove climb and glove speed are modifiers (outline only).

### Armour basic, wood boots, armour pattern (items: armor_basic, t_armor_base, armor_pattern)
- armor_basic: plain armour set item from a material and texture name (not read further).
- t_armor_base: the wood boots (one icon name, wood_boots). Its model is a biped model chosen per slot. Not read further.
- armor_pattern: a pattern item for armour, 4 types: helmet, chestplate, leggings, boots.

### Glove (items: glove)
- Plain item with a texture; the function is the accessory/glove modifiers above (not read).

### Knapsack (items: knapsack)
- Accessory item (IAccessory): equips in an accessory slot; the tooltip is read; the inventory expansion it gives is not read.

### Heart canister (items: heart_canister)
- Three meta values: 1, 3, 5 are eaten (`use` with the food delay). Meta 2 is the heart canister that goes into the extended-armour slot 6 for a player: if slot 6 is empty one is placed (the item moves out of the hand), else a stack grows up to the item's max stack. Then the player's max health is recalculated.
- Health boost per canister: 2 health (`getHealthBoost` = count * 2).

## Food and consumables

### Jerky (items: jerky, 8 kinds: beef, chicken, pork, mutton, fish, monster, blueslime, blood)
- Hunger per kind: [8, 6, 8, 6, 5, 4, 6, 4]; saturation: [1.0, 0.8, 1.0, 0.8, 0.8, 0.4, 1.0, 0.4]. With the hunger overhaul option, hunger is 1 for every kind.
- Blood jerky (meta 7): gives one effect at level 2 for 3600 ticks added to any remaining duration (the potion id is not resolved here).

### Golden head (items: golden_head)
- meta 0: plain food (default food behaviour). meta above 0 (the golden head): one effect at level 4 for 600 ticks (amplifier 3), plus two effects of 6000 ticks at level 1 each (ids not resolved here).

### Strange food (items: strange_food, meta 1 is the special one)
- Meta 1: one effect at level 1 for 300 ticks (id not resolved here). Other meta are plain food.

### Diamond apple (items: diamond_apple)
- Eating applies four effects: a level-5 effect for 2400 ticks, and three level-1 effects of 1200 ticks each; durations extend the existing effect of the same type (the ids are not resolved here, the stacking is read).

### Special food (items: special_food)
- Base for a set of special foods with per-name hunger and saturation lists (the list names are not read in this pass).

### Ore berries (items: ore_berries, 6 kinds: iron, gold, copper, tin, aluminum, essence)
- Right-click consumes one and spawns an ore-related entity (the entity is not read). Tooltips read.

### Hambone (item block: hambone_item_block)
- Food item block: use duration 32 ticks, heal, saturation, wolf-favourite flag and optional potion effect come from its constructor (not read).

### Filled bucket (items: filled_bucket)
- A filled liquid bucket (vanilla bucket base): 2 list tables of material and texture names; right-click either places the liquid (tryPlaceContainedLiquid) or fills an empty bucket; the liquid list is not read in full.

## Item forms of blocks (item blocks)

- metadata_item_block: the item block that gives each metadata its own sub-block name (meta to block mapping, meta 0-n).
- item_block_landmine: landmine item block: tooltip for its tier and a placement that uses the landmine's own placement rule (placeBlockAt, not read).
- barricade_item: barricade item block, places the barricade block on a click face (not read in full).

## Hooks and gaps

- Item behaviour needs: the item use hook (right-click on air and on blocks), the swing hook (potion launcher), the tool break and damage hooks, the armour damage and protection hook, the food-finish hook (jerky, golden head, strange food, diamond apple), the item-entity-use hook for heart canisters.
- Gaps (not read in this pass, for the tool and tool-ability spec): the tool classes themselves (hammer, excavator, mattock, scythe, battle sign, frying pan, lumber axe felling) and their harvest bodies, AbilityHelper onBlockChanged and onLeftClickEntity, the stonebound and jagged traits, the ArmorMod and ArmorPart enum usage, the lang-file item ids (ids here are provisional).

### mobs

# tconstruct: mobs (blue slime, metal slime, king blue slime; crystal guardian)

Source: TConstruct 1.7.10 build 991 (decompiled). Numbers read from the code. Entity registration: the slime entities are registered in the entity-registration step (ids 12 and 14, tracking range 64, update rate 5, velocity updates on).

## Shared slime behaviour (base slime, all slimes)

- Size is 1 to 8 "units" (the size value; a unit doubles the slime's width: 0.6 blocks per unit).
- Spawn size at creation: size 2 (149 of 299 draws), size 4 (149 of 299), size 8 (1 of 299). Only splitting makes size 1.
- Max health: size 1 is 4; size 2 is 12; size 4 is 24; size 8 is 49 (formula i*i + 8, capped at 49).
- Contact damage: only at size 2 and up, damage equal to the size, when the player is within 0.6 x size blocks (squared check).
- Jumping: jump height 0.05 x size + 0.37 (plus the jump-boost potion bonus); a jump delay of 40 to 159 ticks, and 1/12 of that when a player is within 16 blocks. Aggro: chases the nearest player within 16 blocks and turns at random otherwise.
- Shrinking in bright light: a slime in high light (brightness above 0.9) loses 1 size with a 1 in 5 chance each tick. At size 0 it dies. Bosses do not shrink.
- Splitting on death: a slime of size 2 or more and below 8 that dies (health 0) spawns one child of half its size, offset from the death spot. Size 8 slimes do not split.
- Drops: the blue slime's food item (strange food) drops with a 1 in 2 chance, count rand(3) + rand(size) + rand(looting + 1); size 8 always drops, using the same count formula.
- Experience reward: the value is (size + 2) XOR size (the source's expression is `size + 2 ^ size`, which the code reads as that XOR; the port uses the XOR result as written).
- Jump sound: small sound below size 2, big sound at size 2 and up. Landing sound only at size 3 and up.
- Save data: stores size minus one, reads size plus one.
- Natural spawn (dark only): the spawn block's sky light must not exceed a random 0 to 31 draw, and its light level must be at most a random 0 to 7. The slime's full box must be free of blocks and of other entities.
- Spawn weight: the natural spawn weight is the config value "Blue Slime spawn chance" (default 1; 0 turns natural spawns off). Group size 4 to 20 in forest, plains, mountain, hills, swamp, jungle and wasteland biomes, monster category.
- Peaceful difficulty: the slime dies on load when it is not size 0 (the source removes size 1 and up in peaceful).

## Blue slime (registered name "EdibleSlime", id 12)

- Base slime, no overrides beyond the drop: strange food (TinkerWorld's food item).
- Particle: blue slime particles on landing.
- Spawns in the natural list above.

## Metal slime (MetalSlime, shares the blue slime's registration path, not registered in this pass)

Found in the code (class extends the blue slime) but not registered for spawning or as an entity in the registration step read here. Decision: include it as a class with its behaviour listed, do not register a spawn. Behaviour from the code:
- Max health: size 1 is 4; size 2 and up is min(size*size + 20, 100) (size 2 is 24, size 4 is 36, size 8 is 84).
- Attack strength: base slime plus 12 (the source's `attack` override adds 12).
- Jumps shorter: delay divided by 3 when a player is near (the base divides by 12), and horizontal jump speed scales with size.
- Does not split on death: on death it is removed outright.
- Damage filter: attackEntityFrom returns no damage for one combination of two source flags (read from the source's condition as "not projectile and flagged"), and takes the base damage otherwise. The exact flag meanings are not resolved in this pass (open question); the port keeps the same two-flag test.

## King blue slime (KingSlime, id 14)

- Boss: size 8 fixed on creation, 100 health, never despawns, excluded from the shrink rule, 500 experience.
- Dead: spawns 15 to 20 blue slimes of size 1 that fall from the boss's spot in random directions with a downward kick. Then it is removed.
- Drops on death: one tool (random tool from the tool registry) built with the head and handle from the tool's parts at metadata 17 (the king-slime material), with attack 5 + the tool's damage vs entity, durability 2500, mining speed 1400. Named "king slime" plus the tool name (localised: the tool's own king-slime name if it has one, else a generic king slime prefix).
- Extra drop: heart canister (metadata 1) with a 1 in 5 chance.
- Also drops the base slime's food items (size 8 always drops).

## Crystal guardian

The class exists with an empty body (a plain living entity with no behaviour, no stats, no model) and is not registered in the entity registration step. Decision: nothing to port; no spawn, no entity id. Recorded as "none" for this part. The crystal entity (a creeper-based entity, id 2) is in the entities part.

## Attributes (what the mod must do)

- Blue slime spawns in the listed biomes in the dark at the given weight, has size 2, 4 or 8 at creation, and splits on death below size 8.
- Blue slime drops strange food as above, and deals contact damage equal to its size at size 2 and up.
- Metal slime behaves as above when placed by a spawner or command; no natural spawn.
- King blue slime is a boss: 100 health, no despawn, 15 to 20 size-1 children on death, the king tool and heart canister drops.
- Peaceful difficulty removes slimes of size 1 and up.

## Open questions (decided)

- Metal slime's registration: not in the registration step. Decision: keep the class, no spawn, no entity id (it still has a contract, since the code exists).
- The king tool's material metadata (17) is taken from the code and assumed to be the king-slime material; the blocks/items parts own the material name.
- Experience formula is the source's expression read as XOR; the port keeps that result, which the test-smith contract checks against the XOR value.

### ore_gen

# tconstruct: ore generation (veins, gravel veins, oreberry bushes, slime islands, slime trees)

Source: TConstruct 1.7.10 build 991 (decompiled). Numbers read from the code and the default config values in the config class (`PHConstruct`). Config keys are listed so a config layer can expose them; the defaults are the playable values.

Registry names used by the world blocks (from the block registration): slag ore is registered as `SearedBrick` (metadata 0-5, ore types by meta), gravel ore as `GravelOre`, oreberry bushes as `ore.berries.one` and `ore.berries.two`, slime blocks as `slime.gel`, `slime.grass`, `slime.grass.tall`, `slime.leaves`, `slime.sapling`, the slime fluid as `liquid.slime`. Ids in the port: `ore_slag`, `ore_gravel`, `ore_berries_one`, `ore_berries_two`, `slime_gel`, `slime_grass`, `slime_grass_tall`, `slime_leaves`, `slime_sapling`, `slime_pool` (block ids belong to the blocks part; this part only places them).

Generation runs per chunk in three hooks: the overworld ore hook (underground veins, oreberry bushes, slime islands), the terrain populate hook (surface gravel veins), and the nether hook (cobalt and ardite). Overworld ore generation is skipped on flat world type unless the flat-ore config is set. Slime islands are skipped on flat worlds unless the flat-island config is set.

Vein mechanics: a vein is a sphere-ish blob (the standard minable vein) of `size` blocks grown along a random diagonal. It replaces only the host stone (underground) or the listed replace blocks (surface).

## Underground ore veins (overworld, replaces stone)

Each chunk runs `density + 1` attempts per ore (the loop is inclusive). Each attempt picks a random x and z in the chunk, and a random y in [min, max).

- Copper ore (slag meta 3): vein size 8, density 2 (3 attempts), y 20 to 59.
- Tin ore (slag meta 4): vein size 8, density 2 (3 attempts), y 0 to 39.
- Aluminum ore (slag meta 5): vein size 6, density 3 (4 attempts), y 0 to 63.
- Extreme hills biomes (both names): the underground pass runs twice per chunk.
- No iron or gold underground: iron and gold come from gravel and bushes only.

## Surface gravel veins (overworld, replaces the surface)

Per chunk, with chance 1 in `rarity` (a random draw equal to zero), one attempt at a random x and z. Y is found by scanning down from sea level + 64 (128) to sea level - 30 (34) for the first dirt or grass top with air above; if none is found the attempt is dropped. The vein size is randomized each time: size n gives `n*2/5 + rand(n*3/5)` blocks, so it runs about 40% to 100% of n.

- Iron gravel (gravel meta 0): n 12, rarity 1 in 400.
- Gold gravel (meta 1): n 20, rarity 1 in 900.
- Copper gravel (meta 2): n 12, rarity 1 in 100.
- Tin gravel (meta 3): n 12, rarity 1 in 100.
- Aluminum gravel (meta 4): n 12, rarity 1 in 50.
- Cobalt gravel (meta 5): n 30, rarity 1 in 2000.
- Replace list: stone, grass, dirt, water, sand, gravel and one more block (the last one is not identified in this pass; open question). Each gravel vein's replace list is the same default list.

## Nether ore veins (nether dimension, replaces netherrack)

- Cobalt ore (slag meta 1): vein size 3. Per chunk, `density` attempts at y 32 to 95, and `density` attempts at y 0 to 127. Density 8 by default (config key: nether ores density, or the separate cobalt and ardite densities).
- Ardite ore (slag meta 2): vein size 3, same attempt pattern, density 8 by default.

## Oreberry bushes (overworld, ground level, bushes sit in air above the host)

Each bush family gets one chance per chunk, then `density` attempts at a random x and z. Each attempt searches a y range for a free air block above a solid block; no free space means no bush.

Bush shape from one draw in [0, chance): value 11 gives a medium node (a 3x3x3 cluster, each cell 1 in 4, plus a small node at the centre), values 5 to 10 give a small node (the centre plus each of four neighbours at 1 in 2, and the block above at 1 in 2), values 0 to 4 give a tiny node (centre plus neighbours at 1 in 4). Medium nodes need chance 12 or more; the gold bush (chance 6) never makes one.

- Iron berries (berries one, meta 12): chance 1 in (rarity 5 + 1) per chunk. Density 1. Start y sea level - 32 (32), search up to sea level (64). Node chance value 12.
- Gold berries (berries one, meta 13): chance 1 in 9 per chunk. Density 1. Start y 16, search up to 32. Node chance value 6.
- Copper berries (berries one, meta 14): chance 1 in 4 per chunk. Density 2. Y 20 to 60. Node chance value 12.
- Tin berries (berries one, meta 15): chance 1 in 4 per chunk. Density 2. Y 0 to 40. Node chance value 12.
- Aluminum berries (berries two, meta 12): chance 1 in 3 per chunk. Density 2. Y 0 to 60. Node chance value 14.
- Silver berries (berries two, meta 13): chance 1 in 6 per chunk (essence bush rarity 6). Density 1 (silver bush density). Start y sea level - 16 (48), search up to 32. Node chance value 8.

## Slime islands (overworld, floating over the terrain)

Chance 1 in 1450 per chunk (config: slime island rarity), and only in dimensions not on the blacklist. One island generator is registered; it makes blue slime islands only.

Island footprint: an ellipse with x radius 20 to 32 and z radius 20 to 32 (both random). Centre height is 50 + the chunk's ground height + rand(50), so islands float 50 to 99 blocks above the ground line.

Layers, bottom up:
1. Body: 13 layers (y 0 to 12) of the crafted soil (`TinkerTools.craftedSoil`, metadata 5) inside the ellipse.
2. Underside: from 8 blocks below the body's base down, a stalactite trim: a block is removed where any of four under-neighbours is not soil, or with 3 in 100 chance (the random chance is 2, so a draw of 0 to 2 out of 100 keeps it).
3. Rim trim: 3 layers of the body's lower part, a block is removed where a below-neighbour is not soil.
4. Top: every soil block under air gets slime grass (`slime_grass`).

Then: the slime pool (below), 128 tall slime grass tufts on the top surface, and 3 slime trees at random points in the footprint, trunk base 3 blocks above the island's top layer.

Note on the body: the body's layer thickness is set by two constants (the top height 12 and a trim height of 3); together they make the 13-layer body above. The underside cut starts 8 below the trim line.

## Slime pool (inside each island)

Built at the centre of the footprint (x and z centre, y the island's top level minus 4 for the pool's base). It is a union of 4 to 7 random ellipsoids in a 16 by 8 by 16 volume. Blocks inside the volume below y 4 become slime fluid (the blue slime fluid); blocks above y 4 become air. The pool is rejected (no pool at all) if any blocks would fall in a solid volume at y 4 or above, or a non-solid, non-fluid block sits below y 4 at the rim.

Surface gel: on the fluid surface, the edge blocks become slime gel (blue, metadata 2) with 1 in 2 chance above y 4, always below y 4 for blocks with a solid base.

Shortcut in the source: the pool is always generated at the island centre; the rejection rule keeps islands with blocked centres from getting a pool. Kept as is.

## Slime trees (on islands and grown from saplings)

Trunk height: 5 to 8 (5 plus rand 0 to 3). Trunk blocks are slime gel (wood metadata 0 on islands; wood metadata 1 for trees grown from a sapling). The trunk replaces air, existing leaves and nothing else.

Canopy: 4 diamond layers (Manhattan radius 1 to 4 from the top), made of slime leaves (metadata 0), with the four cardinal tips at the third layer and a 4-block notch cut out at the trunk's sides at the top. Trees only grow where the soil under them is craft soil or slime grass with air above, and the column is clear of other blocks (checked from the trunk base up to the canopy).

Sapling growth uses the same tree with notify on (block update at flag 3) and a fixed height (5 plus rand 0 to 3, range 4). The island trees use notify off and search for ground downwards from their start point.

## Attributes (what the mod must do)

- Underground veins generate with the sizes, counts and heights above, once per chunk, in the overworld only.
- Gravel veins generate on the surface with the sizes and rarities above, and vanish when no dirt or grass top is found.
- Nether veins generate at the two height bands above in the nether only.
- Oreberry bushes generate on the ground with the node shapes above and never replace a solid block.
- Slime islands appear at 1 in 1450 chunks, blue only, with the body, underside, slime grass top and tufts above.
- Slime pools sit in the island centre and are skipped when the centre is blocked.
- Slime trees grow on islands (3 per island) and from saplings.

## Open questions (decided here)

- Replace list for gravel: the default list has one block whose identity is not resolved in this pass (listed as "one more block" above). Decision: treat it as stone when building the list; the test-smith contract confirms the name. Recorded in the ticket descriptions.
- Biome name check uses string equality in the source. Decision: match the two Extreme Hills biome names exactly as the source does.
- Slime sapling tree wood metadata 1 is a separate gel variant; the blocks part owns the variant's name. Decision: keep both metadata values; the blocks worker names them.
- Only the blue slime island is registered here; other slime colours are not generated by this part.

### other

# tconstruct: other (armour and accessories, guide book, achievements, drops, config)

Source: decompiled 1.7.10 build 991 (1.8.8 build). Read in this pass: the travel armour pieces and their defence numbers, the travel wings, travel vest (in water), travel belt and gloves slots, the heart canister, the extra inventory's slot layout, the armour events (drops, mining speed, jump, slime fall, perfect dodge), the achievement triggers and their list (partly), the beginner book grant, and the play-changing config flags with their defaults. Not read (open, see below): the goggles' reveal and zoom code, the knapsack's inventory class, the key bindings, the glove climb, the health-row renderer, the guide book's page list, the remaining achievements, jerky and the diamond apple, and the armour model and texture code. Nothing here is a guess; open items are marked.

## Armour and accessories

Owned as outline entries and tickets by the items pass (travel pieces, knapsack, heart canister, armour core, gloves). This section records the behaviour read here, for those tickets to check against; no ids or tickets are repeated in this part.

Armour pieces (worn in the four armour slots): travel goggles (head), travel vest (chest), travel wings (chest), travel boots (feet). Each has durability 1035 and breaks, it does not vanish, as the original's tools do. Base defence and maximum defence (the defence the modifiers can raise it to): goggles head 0 / 4; vest chest 4 / 10; wings chest 4 / 10; legs 2 / 8 (no legs piece read); boots feet 2 / 6. Toughness: not read.

- Travel goggles: head piece. Its reveal and zoom behaviour is open (not read).
- Travel vest: in water the player's horizontal, rising and sinking speed is multiplied by 1.2 each tick, capped at 0.2 per axis. Only in the chest slot.
- Travel wings: chest slot. With the Feather Fall modifier the fall speed is capped (terminal velocity -0.4 + 0.08 per level, at most -0.05, and at most -0.8 while sneaking) and the fall is cut to 2.5 blocks of fall distance. Flying players are not held. Jumping adds 0.2 to the jump height while the wings are in the chest slot.
- Travel boots: feet slot. With the Slimy Soles modifier, fall distance and fall damage are divided by (1 + level).
- Travel belt: accepted only in the belt accessory slot (slot 3) of the extra inventory.
- Travel gloves: accepted only in the glove accessory slot (slot 1) of the extra inventory. Mining Speed modifier value v: break speed becomes (original + v/250) x (1 + v/1000). Glove climb trait: open.
- Knapsack: opens its own inventory screen. Slot layout and rules: open.
- Heart canister, three kinds by its damage value:
  - Red (1): eaten over 32 ticks, heals (1 + 1) x 10 = 20 health when eaten. Dropped by hostile mobs killed by a player, one in 200, only while the mob loot rule is on.
  - Green (2): right-click puts one into the heart accessory slot (slot 6, up to the item's stack limit, not read) and recalculates health. Each canister adds 2 to the health boost. Unit of the boost in health points: open, the health code was not read.
  - Boss canister (3): eaten over 32 ticks, heals (3 + 1) x 10 = 40 health. Dropped once by each boss mob (the ender dragon drops five), unless the mob's name is on the heart drop blacklist (config).
  - Kind 5: eaten like kinds 1 and 3, heals (5 + 1) x 10 = 60 health. Where it comes from: not read (open).
- Extra inventory screen (the armour screen, reached from the inventory's tab): accessory slots 0 to 6 laid out in three columns on the left and right of the armour, slots 4 to 6 limited to 10 each (the heart slots), and four copies of the worn armour slots. The player's normal inventory sits below. The screen's tabs and key bindings: open (not read).
- Health bar: a second row of hearts shows the bonus health from canisters (renderer read by name only: open).
- Perfect dodge: a chest piece with the Perfect Dodge modifier of level L cancels a projectile hit with chance L out of 10.

## Guide book (Manual)

The manual is the mod's guide book. Given once to each new player on first login when the Spawn beginner book option is on (default on). Its pages are of several kinds: material pages, modifier pages, tool pages, and casting pages (the casting page text keys exist). Which pages a book contains, and the full list: open (not read). Explained content (confirmed from the page keys read): how to cast metal, the material list, modifiers, and tool builds. Long text is not copied here.

## Achievements

Achievements are on unless the Enable Achievements option is off (default on). Triggers read:
- Tinkerer: crafting any tool at a tool forge or station.
- Prepared Fight: crafting a weapon.
- Pro Tinkerer: a tool with an extra durability type (the forge's extra modifier) is crafted at the tool forge.
- Enemy Slayer: a player kills a mob holding a weapon.
- Frying pan kills: drops from a mob killed with a frying pan that are cookable food get the frying pan tag (no achievement).
- Beginner, Pattern, Smeltery Maker, Dual Convenience: listed, triggers not read (open).

Tree positions: Beginner at the root; Pattern and Smeltery Maker below it; Tinkerer below Pattern; Prepared Fight and Pro Tinkerer below Tinkerer. The remaining achievement triggers: open.

## Events and drops

- Armour events: mobs killed by a player may drop a red heart canister (see above). Boss mobs drop boss canisters.
- Mining speed from the gloves and the jump boost from the wings are applied on the server and the client.
- Slime fall: boots with Slimy Soles reduce fall distance and damage.
- Perfect dodge: see above.
- Joining the world, the server sends the player's armour state to the client.

## Config options that change play (defaults)

- Keep hunger on death: on. Keep levels on death: on.
- Spawn beginner book: on.
- Enable Achievements: on.
- Enable-TCon-Capes: on (cosmetic capes).
- Add Village Generation: on. Enable the Tinkers Villager to trade for oreberries: on.
- Always cast TConstruct ingots: on (casting an ingot or block always gives a TConstruct item).
- Blue Slime spawn chance: 1 (0 disables natural spawns).
- Heart drop blacklist: a list of mob names with no default read (open).
- Armour module, world, tool, smeltery, mechworks, prayer and cropify module switches: each a yes/no, defaults not read (open).

Other options (ore densities, rarities and heights, bush generation): see the worldgen parts; not in this part.

## Other items and blocks in the armour package

- Jerky (food) and the diamond apple: named; effects not read (open).
- Armour pattern and the wood armour set: named (another part owns the pattern and its recipes); wood armour pieces are plain armour.

## Open questions

1. Goggles reveal and zoom behaviour; the zoom key and the key bindings.
2. Knapsack inventory class: slots and rules.
3. Glove climb trait behaviour.
4. Heart row renderer and the health unit of the green canister's boost.
5. Full guide book page list.
6. Remaining achievement triggers.
7. Toughness of each armour piece.
8. Decision: canister boost is recorded as 2 per canister in the spec's units until the health code is read.

### other2

# tconstruct: other2 (tool actions, break and hit rules, modifier base, crafting library, rest of the library)

Source: TConstruct 1.7.10 build 991 (1.8.8 line), decompiled to assets/decompiled/TConstruct-1.7.10-1.8.8.build991. Part list: 97 files (tool classes, library tools and crafting, events, mechworks landmine). Read as code in this pass: the harvest base (break area, extra-block breaking, dig speed, stonebound term, right-click block placement), the lumber axe felling, the scythe area break, the frying pan, rapier and longsword actions, the attack-damage path, the modifier-apply path, the part lookup, the tool station lookup, the casting lookup and the detailing lookup. Outline only (behaviour from member lists, not read in full): every other file in the list. The items part already covers the shared durability, repair and modifier numbers; this part refers to it and does not repeat them. The tables of tools and modifiers are in the other3 part; the smeltery data is in other4.

Not in this part's list, so not read here: the battle sign, broadsword, hatchet, pickaxe and shovel tools; the excavator's repair cost value; the mattock's hoe and crafting-gate bodies; the cleaver's, dagger's and scythe's hit bodies; the material lists of each tool. These are open gaps at the end.

## Shared harvest rules

### Dig speed
- A broken tool digs at 0.1. A tool that cannot harvest the block (the block's harvest level is above the tool's) also digs at 0.1.
- Otherwise the speed is the sum of the mining speed of every full part (head plus each extra speed part), divided by 100 times the number of those parts, times the tool's own speed modifier (1.0 default), plus the stonebound term below.
- A block the tool is not effective on uses the normal dig speed of the game.

### Stonebound term (the only such term in the code)
- Value = 2 × the Shoddy value × ln(current damage / 72 + 1). 72 is the default; a tool class can change it (the base class keeps 72).
- It is added to dig speed (more speed as the tool wears, scaled by Shoddy). It is subtracted from the attack damage of a hit (see Attack). A negative Shoddy turns both effects around: the tool hits harder and digs slower as it wears.
- The energy-powered dig speed path adds the same term, then multiplies the result by 6; the energy use per block is that speed times 2.8.
- The word "jagged" does not occur in the decompiled code. Decision: jagged is an alias of the stonebound term with a negative Shoddy; no separate trait.

### Break area (AOE tools)
- A tool has a breaking radius and a breaking depth. The struck block is the centre; the flat face of the area is the plane of the side that was hit (a top or bottom hit makes the depth vertical; a side hit makes the depth horizontal, along the hit direction).
- Hammer and excavator: radius 1, depth 0, so a 3 by 3 flat square on the hit face. Base damage 2 for both.
- Lumber axe: radius 1, depth 1 in its base; its own felling rule overrides the area (see below).
- Each other block in the area is broken only if: the tool can harvest it, the struck block's hardness divided by the other block's is not above 10 (a far harder neighbour is left alone), and the break is not cancelled by an event or a modifier.
- Creative players break extra blocks without drops. In survival the block's drops and experience are given as normal.
- With no face hit by the ray, the tool breaks only the struck block.
- Durability: the struck block takes the after-break handler (durability per block, see the items part). The extra-block routine does not call that handler itself. Decision: extra blocks cost no durability; the tool loses durability only for the struck block. Check against the behaviour in the harness.

### Right-click on a harvest tool (block placement)
- If the next hotbar slot (slot 8 when the tool is in slot 0) holds a block item, the tool uses that block on the clicked face, as if the player had clicked with it. It is refused if the new block would be solid inside the player's box.
- The item in that slot is used once; its count drops by 1 unless creative (creative restores the count and damage). An empty slot is cleared.
- Dev-null item: the same route, with the slot temporarily selected.
- Otherwise a right-click on a tool does nothing here; the tool's own right-click (below) overrides.

### Attack (weapon base)
- Damage = the tool's Attack tag + the base damage of the tool; plus the early modifier damage; +3 << level if the attacker has strength; −2 << level if the attacker has weakness.
- Then minus the stonebound term; the result is at least 1.
- If the attacker is sprinting and the tool has a lunge multiplier above 1, damage is multiplied by that multiplier (longsword: 1.5).
- Then the later modifier damage is added (fiery, smite, anti-spider; numbers in the items part).
- The weapon damage modifier (cleaver 1.4, scythe 0.75, rapier 0.8) multiplies the part's attack before this path.
- Knockback is computed in its own path: the tool's knockback plus modifiers, and sprinting.

## Tool actions (read as code)

### Hammer (tool_hammer)
- Base damage 2. Breaks the 3 by 3 face (see Break area). Traits: harvest. Right-click: the shared block placement rule.

### Excavator (tool_excavator)
- Base damage 2, the same 3 by 3 break area as the hammer. Its repair cost and durability values are overridden (values not read). Right-click: shared rule.

### Lumber axe (tool_lumber_axe)
- Base damage 0. Felling applies when the struck block is wood (wood material or the wood check) and the player is not sneaking. Any other block takes the normal harvest.
- A tree is detected when the trunk of the same block goes up in a straight column (up to 49 blocks above the struck block) and the 3 by 3 by 3 cube at the top of the column holds more than 3 leaf blocks. A column of 50 or more is not felled.
- Felling flood-fills the same block type with the same type number (the meta value taken modulo 4) through the 3 by 3 layer above each felled block, and through the cube around the start point. A block counts as part of the tree when 9·dx² + dy² + 9·dz² is below 2500: about 16 blocks sideways and 50 up or down.
- Each felled block needs the tool's harvest level to be at least the block's level and its hardness not below 0. Before each block the active modifiers may cancel it (a cancelled block is searched but not broken).
- Each felled block: its drops and experience (not in creative), the after-break handler (durability per block), then it is removed. A long tree costs durability per block felled, so it can break the axe.
- Right-click: shared rule.

### Mattock (tool_mattock)
- Base damage 3. Dual harvest: a primary harvest type from its main material list and a secondary one from a second list; it digs with whichever suits the block.
- Right-click on a block: hoes the ground on the clicked face (the shared hoe action; body not read in full). A broken mattock does nothing on right-click.
- Build gate: when the server setting that denies mattock crafting is on, a mattock is built only from the allowed recipe. Decision: follow the setting; default allows crafting.

### Scythe (tool_scythe)
- Base damage 4, damage modifier 0.75, traits: weapon, melee, harvest.
- Breaks a 3 by 3 by 3 cube centred on the struck block, but only blocks whose material is in the scythe's list (plant-like and leaf-like materials; list not read in full). Other blocks are left alone.
- Each block: with the shears-style enchant (the "butter" modifier), shearable blocks give their sheared drops as item entities scattered around the block (pickup delay 10 ticks); other blocks drop as normal, with fortune applied to drops and experience.
- Creative: each block is removed silently.
- After a block with hardness above 0, the after-break handler runs (durability per block).
- Left-click on a mob: the weapon hit (body not read; the shared attack path applies).

### Frying pan (tool_frypan)
- Base damage 2; the damage numbers are the weapon defaults.
- Hit: knockback 1.7 and nausea (the confusion effect) for 100 ticks at level 1. Plays a hit sound on each entity it damages.
- Right-click: only when the player is sneaking, the clicked face is not the bottom face, and the face is solid. The cell in front of that face must be empty and the player must be allowed to place there. The pan is placed as its own block at that cell and the pan's stack count drops by 1 (one pan per placement). A placement plays the same hit sound.
- Otherwise the right-click does nothing. Its cooking and contents are in the pan's block (another part).

### Chisel (tool_chisel)
- Base damage 0. Not a weapon: a tool with the "utility" trait.
- Right-click does nothing (the use path returns false). Carving is done by the detailing table (see the crafting section), not by a right-click.
- It has a container item rule (leaves a container when used) and a use-duration rule; bodies not read.

### Rapier (tool_rapier)
- Base damage 2; damage modifier 0.8; durability modifier set (value not read); pierces armour.
- Right-click: when standing on the ground, the player hops up (0.32 upward) and is pushed forward by 0.5 along the look direction; no durability cost. In the air, nothing happens.
- Hit: the target's upward speed is multiplied by 0.8, and if its hurt timer is above 18 it is reduced by 5 (repeated hits land faster).

### Longsword (tool_longsword)
- Base damage 4. Lunge multiplier 1.5 on a sprinting hit (see Attack).
- Right-click: hold to charge. When the charge time exceeds 5 ticks: lift grows by 0.02 per tick + 0.2, capped at 0.56 per tick; the forward push grows by 0.05 per tick, capped at 0.925; the player is set sprinting. Release stops the lift and push.

### Cleaver (tool_cleaver)
- Base damage 5; damage modifier 1.4; durability and repair values overridden (not read). Accessory and extra durability types set (not read).
- Left-click on a mob and per-tick update: bodies not read; the shared attack path applies.

### Dagger (tool_dagger)
- Base damage 1; traits: weapon, melee, throwing. The throwing action is in another class (not read).

### Cutlass (tool_cutlass)
- Base damage 4. Only the accessory durability type is set here; every other value is the weapon default (not read in full).

### Battle sign, broadsword, hatchet, pickaxe, shovel
- Not in this part's list. Owned by the tools part (other3) and the blocks part. Open gaps.

## Modifier base rules

- A modifier applies only to a modifiable tool or item. A modifiable item exposes its base tag name, its modifier type and its traits.
- For an input tool and a set of modifier items, every registered modifier is tried in order: it must match the modifier items and be valid for the tool's type. Each applicable modifier posts a cancellable event; if not cancelled, its matching effect is added and it is applied to a copy of the tool.
- If after applying a modifier the tool's modifier count is below 0, the whole build is refused (no output). If no modifier applied, there is no output.
- The output is a copy; the input tool is not changed.
- Active tool modifiers have optional hooks: per tick, before a block break, after a block break, attack damage, late attack, knockback, critical hit and durability damage. A before-break hook returning true cancels that block's break (axe, scythe and area breaks all check it).
- A durability-damage hook that cancels stops the durability loss for that use.

## Crafting library (what each builder looks up)

### Part builder: material item to part
- A material item is looked up by its registered key (registered by item or block, with a value). The key gives a material set (shard, rod, material id).
- Given a material stack and a pattern stack: the pattern's part is matched within the set. The pattern's cost must be at most the material's value times the stack count; otherwise no part (cost table in the items part).
- A part-build event can allow or deny the result; an allowed event supplies its own stacks; a denied one returns nothing.
- Two-pattern builds (a second pattern) use the same path.

### Tool station: tool build
- The recipe map is keyed by the head, handle, accessory and extra items (accessory and extra may be empty). No recipe for the set: no tool.
- The build is the tool build of the items part, named by the given name or the head material's default name.
- Tool modifiers come from the registered tool-modifier list. A build event is posted before the build and a craft event and crafted event around the craft.
- Reinforced and shoddy: the parts' values combined (items part).

### Casting: liquid to cast
- A casting recipe is matched by the metal fluid and the cast item. A consume-cast flag decides whether the cast is used up. The lookup returns the output, the fluid amount, the cool-down delay and the render properties.
- Recipes are added with an optional render property set and an optional delay, or as a custom recipe.
- The casting table and casting basin (blocks part) call this lookup. Cast events are in the smeltery part (other4).

### Detailing: carving
- A detailing entry: an input block and its meta, an output block and its meta, and the tool it needs (a chisel). The lookup is by block and input meta.
- The chisel's right-click does not use it; carving happens in the block-use path of the blocks part (not read here).

### Other crafting classes (outline only)
- Stencil builder: blank stencils and numbered stencils by id, used by the stencil table.
- Shapeless tool recipe: a shapeless recipe whose output is a tool.
- Tool recipe data (head, handle, accessory, extra) used by the station lookup.
- Alloy, drying rack and smeltery recipe lists: other4.

## Other library files (one line each, outline only unless noted)

- Accessory interfaces: can equip, wearable texture, health boost.
- Armour mod filter, armour part set, and a dispenser that copies armour.
- Fluid render properties and fluid kind data.
- Client registrations: not read.
- Multiblock component interface, component base, multi-fluid tank and tank layer scan: blocks part owns the rules.
- Recipe registries for alloy, drying rack and smeltery: other4.
- Build, craft, cast and part-build events (cancellable): see the sections above.
- Creative tab and the central registry of materials, modifiers and active modifiers.
- Shared actions and tool bases: read above.
- Ranged materials (arrow, bow, bowstring, fletching, fletchling leaf, arrow shaft): accuracy, draw speed, mass per material.
- Custom material, dual-material part, dynamic part, tool material, part and pattern interfaces: the tool material holds the stonebound value, harvest level and durability.
- Named harvest levels; texture path helper.
- Ranged ammo and windup interfaces (minimum accuracy, ammo count, windup time).
- Mechworks landmine: its behaviour variants (block throw, default, dummy, explosive, fire charge, firework, potion, prevent explode, shears, spawn egg), the special-stack handlers (rocket fire charge), the helper, the landmine stack, the explode and special-stack logic, and the two proxies. Outline only: each behaviour is an effect chosen by the stack in the landmine; the numbers are not read.
- Tool items in this list: chisel, cleaver, cutlass, dagger, frypan, hammer, excavator, lumber axe, mattock, rapier, scythe, longsword: read above. Shortbow: outline only (bows part).

## Open gaps (decisions taken)

- Battle sign, broadsword, hatchet, pickaxe, shovel: not in this list; the tools part reads them.
- Excavator, cleaver and rapier durability values and repair costs: not read. Decision: the items-part default (1.0) until the tools part confirms.
- Mattock crafting gate body: not read. Decision: follow the server setting; default allows crafting.
- Extra-block durability: decision above (no durability for extra blocks).
- Jagged: no such term in the code; decision above (alias of stonebound with negative Shoddy).
- Scythe, cleaver and dagger hit bodies: not read; the shared attack path applies.
- Tool material lists: not read in full.

### other3

# tconstruct, part other3: tools, modifiers, armour modifiers, mechworks, plugins, rest

Version: 1.8.8 build 991 (Minecraft 1.7.10), pack agrarian. Behaviour is written from the registration calls and the modifier rules read in this pass. Numbers marked "not read" were not inspected in this pass and must be read in the ticket that owns them. Item formulas (durability, speed, attack from materials) are in the item part, not repeated here.

## 1. Tools

Parts are always in this order: head, handle (rod), accessory, extra. Base damage is the attack value the tool starts with before material and modifiers. Durability and speed come from the materials of the parts (item part, general formulas). Harvest level is the lowest material harvest level of the parts.

| Tool | Parts (order) | Base damage | Good for | Special action / station |
|---|---|---|---|---|
| Pickaxe | pickaxe head, rod, binding | 1 | pickaxe blocks | none; tool station |
| Shovel | shovel head, rod | 2 | shovel blocks | none; tool station |
| Hatchet | hatchet head, rod | 3 | wood, leaves | none; tool station |
| Mattock | hatchet head, rod, shovel head | 3 | axe and shovel blocks | none; tool station |
| Broadsword | sword blade, rod, wide guard | 4 | weapon | none; tool station |
| Longsword | sword blade, rod, hand guard | 4 | weapon | charge attack: holding it charges up, speed scales to 0.925 at the cap |
| Rapier | sword blade, rod, crossbar | 2 | weapon | none; tool station |
| Dagger | knife blade, rod, crossbar | 1 | weapon | none; tool station |
| Cutlass | sword blade, rod, full guard | 4 | weapon | none; tool station |
| Frypan | frying pan head, rod | 2 | weapon, tool | cooks food in hand; station: frypan cooking (feature frypan) |
| Battlesign | sign head, rod | 1 | weapon | placed as a block on use; station: battlesign feature |
| Chisel | chisel head, rod | 0 | detailing stone and speed blocks | chisels blocks; mining speed attribute |
| Scythe | scythe blade, tough rod, tough binding, tough rod | 4 | crops, leaves | area harvest |
| Lumber axe | broad axe head, tough rod, large plate, tough binding | 0 (area 1, 1) | trees | area harvest of wood |
| Cleaver | large blade, tough rod, large plate, tough rod | 5 | weapon | none; station |
| Excavator | excavator head, tough rod, large plate, tough binding | 2 (area 1, 0) | shovel blocks | area dig, breaks speed modifier |
| Hammer | hammer head, tough rod, large plate, large plate | 2 (area 1, 0) | stone, ore | area dig, breaks speed modifier |
| Battleaxe | broad axe head, tough rod, broad axe head, tough binding | 4 (area 1, 1) | weapon, trees | off-hand attack event; charge attack |
| Shortbow | bow limb, bowstring, arrow fletching parts | 0 | ranged | draw time; flight speed from draw; arrow damage from attack |
| Longbow | bow limbs and bowstring (as the bow parts list) | not read | ranged | draw as the shortbow |
| Crossbow | crossbow limb, crossbody, bowstring | not read | ranged | load and fire |
| Arrow (ammo) | arrowhead, arrow shaft, fletching | 3 | ranged ammo | ammo attack = attack value times damage modifier |
| Javelin, shuriken, throwing knife | their part pieces | not read | thrown | thrown projectile |
| Potion launcher | none fixed | not read | thrown potions | launches potions |
| Bolt, glass arrows | bolt pieces | not read | ammo | ammo |

Speed multipliers and durability multipliers per tool are not read in this pass; the ticket for tools reads the tool base class's per-kind multipliers.

Tool station and tool forge: both build tools from parts and set the tool's modifier slots. The station is wood-built; the forge is a second, higher-tier block (feature tool_forge). Recipes that name the parts are in the tools subsystem.

## 2. Tool modifiers

Slots: each tool has a count of modifier slots (the "modifiers" count of the tool). A modifier uses its slot cost unless it is free. "Free" modifiers come from extra-slot items and do not use the cost. The per-level limit is the number of times the modifier may stack on one tool. Effect values are the modifier's internal id; not a game value.

| Modifier (in-game name) | Items and count | Per level | Limit | Effect (formula) | Tools allowed | Conflicts | Slots |
|---|---|---|---|---|---|---|---|
| Diamond | diamond x1 | +500 durability | 1 | durability +500, mining level 3 | any tool | none | 1 |
| Emerald | emerald x1 | +0 durability, +50% durability modifier | 1 | durability multiplier +0.5, mining level 2 | any tool | none | 1 |
| Redstone | redstone dust x1, redstone block x9 | per item | per not read | speed and durability increase per item (value 1 for dust, 9 for block) | tools with a "mining speed" | none | 1 |
| Lapis | lapis x1, lapis block x9 | per item | per not read | value 1 for lapis, 9 for block | tools with a "mining speed" | none | 1 |
| Quartz attack | quartz x1, quartz block x1 (meta) | per item | per not read | attack +1 per item, +4 per block | weapons and harvest tools | none | 1 |
| Moss | moss material x1 | +3 per item | per not read | mining speed/attack +3 per item | any | none | 1 |
| Blaze | blaze powder x1 | +1 per item | 25 | fiery: sets the target on fire and adds fire damage | weapons | none | 1 |
| Lava (auto-smelt) | lava crystal x1 | boolean | 1 | drops of mined blocks are smelted | harvest tools | Butter touch | 1 |
| Necrotic | necrotic bone x1 | +1 per item | per not read | adds wither effect on hit | weapons | none | 1 |
| Flux | battery (energy container) | uses 1 slot | 1 | the tool stores energy from a battery input, with energy charge, max, extract and receive rates kept on the tool; it can charge from a battery in the input | any | none | 1 |
| Butter touch | silky jewel x1 | boolean | 1 | silk touch level on the tool | harvest tools | Lava | 1 |
| Piston | piston x1 | +1 per item | 1 | knockback on hit | weapons | none | 1 |
| Beheading | two items (listed in the registration) | +1 | 1 | drops the mob's head on kill | weapons | none | 1 |
| Smite | holy soil x1 | +1 | 1 | extra damage to undead | weapons | none | 1 |
| Anti-spider | spider eye x1 | +1 per item, max 4 | 4 | extra damage to spiders, stops spider poison | weapons | none | 1 |
| Reinforced | obsidian plate x1 | +1 | 1 | adds one durability level to the tool's durability | any | none | 1 |
| Tier 1 free | diamond x1, gold block x1 | free | 1 | one free modifier slot | any | none | 0 |
| Tier 1.5 free | item (registration) | free | 1 | one free modifier slot | any | none | 0 |
| Tier 2 free | one item (registration) | free | 1 | one free modifier slot | any | none | 0 |
| Creative lock | creative modifier item | free | 1 | makes the tool unlimited (creative use) | any | none | 0 |
| Tool repair | repair material item | repairs | per use | repairs damage by a share of the material value, consuming items | any | none | 0 |

"Per not read" means the exact limit is not read; the ticket for that modifier reads it. Only the item lists, the durability and mining-level numbers of Diamond and Emerald, the increase values of the registration calls, Blaze's limit of 25, Anti-spider's limit of 4 and the Quartz values 1 and 4 were read as code. Every other effect text in the table is by the modifier's name and tooltip key, not read from its body; each ticket must read the body before it is built.

Rules that bind all tool modifiers (from the shared apply path): a modifier can only be added when the tool has a free slot (or it is free). The tool's damage is kept; adding a modifier never repairs or damages it. Modifiers stack in the order added.

## 3. Armour modifiers

| Modifier | Items | Slots (armour parts) | Effect |
|---|---|---|---|
| Feather fall | feather block items (registration) | boots | negates fall damage |
| Water-walking | water-tier items x2 | boots | walks on water |
| Lead boots | lead block x1 | boots | adds lead boot speed/fall behaviour (see lead boots ticket) |
| Slimy soles | slime pads x2 | boots | boosts jump, increase 1 per item |
| Glove speed | redstone dust x1, redstone block x9 | gloves | mining speed and attack speed up to 100 |
| Glove quartz attack | quartz x1, quartz block x1 | gloves | attack +50 cap, accessory slot |
| Double jump (travel) | registration | boots | extra jump in air, shown as double-jump |
| Thaumic vision | thaumometer x1 | helmet | sees thaumic data, needs the thaumometer in the recipe |
| Active tinker armour | active armour base | any armour | per-tick active effect |

Armour modifier slots: each armour part has its own count; a modifier used on a part uses that part's slots. Lead boots and water-walking are the only ones tied to a specific material item of the water/lead sort.

## 4. Mechworks

- Landmine: four ingredient variants (wood planks, stone, a third and a fourth material item). Built from a redstone dust, a pattern blank and a plank/stone pair. Behaviour: it is a placed block that checks for an entity standing on or near it (its sensitive area), then explodes with a chance to fire a firework entity and a primed explosive entity (the slime explosive). It breaks only when its attachment is removed; the check runs on neighbour updates and a random tick. Explosion strength and radius: not read in this pass.
- Drawbridge and igniter: not in this part's files; no class was found in the mechworks package in the outline. The mechworks package holds the landmine, the wagon and pullcart models (no entity behaviour read for those), and a firework entity. Treated as not present in this version; recorded as open.
- Wagon and pullcart: models only in this part; their behaviour is not read.

## 5. Plugins of other mods (names only, not ported)

Forge Multipart, Gears, IC2, AE2, BuildCraft, Mystcraft, RF Tools, MFR (drinkables, grindable horse, harvestable ore berry), NEI overlays (alloying, casting basin, casting table, drying rack, melting, tool materials), Tinkers' Thermal Foundation (TE4), Thaumcraft, UBC, Waila data providers (basin, casting channel, seared tank, smeltery, table). Not ported per the settled decision.

## 6. The rest, a line each

- Smeltery blocks: blood, glass, connected glass, connected glass meta, stained glass, glass pane (plain, connected, stained), glue block, metal ore, pig-iron molten block, seared block and slab, smeltery block, speed block and slab. Shapes, faces and GUI are in the block part.
- Smeltery item blocks: casting channel, glass, glass pane, lava tank, metal, seared slab, seared table, smeltery, speed block and slab, stained glass clear and clear pane.
- Metal pattern item: smeltery cast pattern (item part).
- Smeltery logic: casting basin, casting block, casting table, lava tank, smeltery drain (controller and tanks in the block entities part).
- Smeltery GUI and container: the smeltery screen (the screens part).
- Glue: liquid glue and glue block (fluid part).
- Tool station and tool forge item blocks and logic (tables in the items and block-entity parts).
- Weaponry registration: attack modifier variants for weapons (the modifier table above).

## Open questions

- Per-modifier level limits and exact effect numbers: not read; to read in the tickets.
- Drawbridge and igniter: not found; treated as absent.
- Longbow, crossbow, javelin, shuriken, throwing knife, potion launcher, bolt: base damage and speed not read.

### other4

# tconstruct: other4 (smeltery data, casting, crafting, tool station and forge logic, cooking, containers)

Source: the 1.7.10 build 1.8.8 build 991 registrations and logic, read as decompiled code in this pass. Amounts are millibuckets (mB), the unit of the mod's own liquid constants: ingot 144, ore 288, block 1296, nugget 16, stone 18, chunk 72. Numbers below are the values written in the registrations, not config-tuned values, unless marked.

## Smeltery heat and melting

- Fuel: lava held in a lava tank that touches the smeltery. Fuel is registered as lava with a value of 1300 and a heat of 80. Whether 1300 is burn units or millibuckets, and whether 80 is the heat, is decided by the fuel registry in the library, which this part does not read. Decision: lava is the only fuel for the smeltery; the lava tank drains as the smeltery heats.
- Heat loop: while fuel burns, each slot that holds a meltable item gains heat each tick at (internal temperature / 100), capped at ten times the internal temperature and at the item's melting point. The internal temperature is 20 when the structure is invalid, else the stored value.
- Melting point: each item's liquify temperature is multiplied by 10 when read. Items whose liquify temperature is at or below 20 never enter the heat loop (they stay at the start value and do not melt). Several registrations below use 0 or negative temperatures; under the heat loop as read they do not melt. Decision: keep the registered numbers as written and record the gap as an open question (see below); do not silently change them.
- Melt result: when an item reaches its melting point it is turned into its registered fluid and added to the molten pool if the pool has room; the slot is cleared and the pool is re-mixed (alloys below). A full pool keeps the item in its slot.
- Pool capacity: 1440 mB per smeltery block layer (seven layers maximum).
- Alloy mixing (applied when a melt is added): bronze = 16 x the bronze alloy setting from copper 48 + tin 16; alubrass = 16 x setting from aluminum 48 + copper 16; alumite = 16 x setting from aluminum 80 + iron 32 + obsidian 32; manyullyn = 16 x setting from cobalt 16 + ardite 16; pig iron = 144 x setting from iron 144 + emerald 640 + blood 80; obsidian = lava 1000 + water 1000 gives obsidian 288.
- The alloy setting values are config keys in the mod's config and are not read in this part; the default is recorded as the setting value on the item.

## Melting registrations (items and blocks, temperature, amount)

- Blood: raw meat block melts to blood at temperature 200 for 5 mB; the strange food item (meta 1) melts to blood at 80 for 160 mB (only when the meat block exists).
- Stone: pattern cast of stone (meta 1, cost-based amount), shards: stone 4 mB, iron 72, obsidian 72, cobalt 72, ardite 72, manyullyn 72, copper 72, bronze 72, alumite 72, steel 72 (all at temperature 0 for the shard meta).
- Blank patterns: alubrass at -50 for 144 (meta 1), gold at -50 for 288 (meta 2).
- Glue: glue block melts to glue fluid at 250 for 1296. Glue material item melts to glue 144 at 0.
- Ender pearl: ender at 250 for 4 pearls' worth. Ender metal block: ender 1000 at 50 (block melting into ender).
- Water: one water-type item melts into water at temperature 0 for 125 mB. Iron items and blocks (about 35 registrations) melt into iron at temperatures 0 to 200 for 54 to 4464 mB; gold items (about 10) into gold at 0 to 600 for 128 to 10368 mB. The per-item amounts are in the registrations and are the reference, not repeated here.
- Stone and glass: cobblestone 800 to 18 stone; stone bricks 800 to 18 stone; glass 625 to glass 1000; glass pane 350 to glass 250; stained glass (16 metas) 500 to glass 1000 and 350 to glass 250; end stone 800 to ender 5760.
- Obsidian: obsidian block 800 for 288 obsidian; the obsidian item 800; multi brick (metas 0, 4, 5) melt to iron, gold or obsidian at 600, 400, 800.
- Gravel ore: 600 to iron 288 (meta 0) and 400 to gold 288 (meta 1). Three ice-type blocks melt into water at temperature 75 for 1000, 500 and 250 mB.
- Crafted soil melts to stone 36 at 600.

## Casting: table

- Table casts (cast item, poured fluid, result, time): blank alubrass pattern from alubrass 144 at 80; blank gold pattern from gold 288 at 80; gem cast from alubrass 144 or gold 288 with an emerald result at 80; stone shard from stone 36 at 80 (the stone pattern as cast); emerald from emerald 640 casts into the gem cast at 80; glue from glue 144 at 50; blood from blood 160 at 50; glass pane from glass 250 at 80.
- Buckets: each molten fluid pours 1000 mB into its bucket (cast uses the empty bucket; the bucket is used up) at 10 time units. Water and lava buckets the same way. The thermal-foundation bucket is used for ender when that mod is present.
- Pattern casts: for every pattern output with a cast, alubrass 144 and gold 288 poured give the pattern item at 50 (the pattern is kept, not used up). For each of the ten liquid metals listed (iron, copper, cobalt, ardite, manyullyn, bronze, alumite, obsidian, steel, pig iron), the metal cast item is poured with fluid amount = (pattern cost x 144 / 2) at 50, and the pattern is kept. Melt-back of those items is registered at temperature 0 with the same amount.
- Ender: ender 250 cast into the ender cast (meta 10) and the gem cast (meta 26) at 50.
- Ingot shape cast: alubrass 144 or gold 288 into the ingot cast with four shapes (stick, pick-like base item, stone shard, metal rod) at 50; the ingot cast is kept.
- Full guard cast: alubrass 144 or gold 288 into the full guard cast at 50 for the full guard item.
- Gold: gold 128 casts a gold nugget-style item and gold 1152 casts a gold ingot-type item and a gold head (when the head exists) at 50; all used up (not kept) with the item's own cast (the second item in each pair is the cast, kept).
- When the first-building option is on: copper 144, tin 144, aluminum 144, cobalt 144, ardite 144, manyullyn 144, bronze 144, alubrass 144, alumite 144, steel 144 pour into the ingot cast at 50 (ingot cast kept).

## Casting: basin

- Basin recipes (result, fluid, extra item, time 100; the extra item is consumed when given):
  - iron block from iron 1296; gold block from gold 1296;
  - with the first-building option: copper, tin, aluminum, cobalt, ardite, bronze, alubrass, manyullyn, alumite, steel blocks from 1296 of each;
  - obsidian block from obsidian 288; clear glass from glass 1000; stone 144 (stone-type result); stone slab from stone 72 with cobblestone; emerald block from emerald 5760; speed block (meta 0) from tin 16 with a stone-brick item.
  - With the end-stone option: end stone from ender 50 with obsidian, and from ender 250 with sandstone.
  - Ender block from ender 1000; glue block from glue 1296.

## Crafting table recipes (smeltery and glass)

- Stained glass: 8 blocks from clear glass in a ring with one dye (16 colours); 1 block shapeless from a dye and clear glass; the same for the stained glass pane; the un-dyed glass block and pane recipes in the list.
- Glass pane: 16 panes from 9 clear glass.
- Seared bricks (material meta 2 and the nether variant meta 37) build the smeltery (three shapes: full, tower, small), the lava tank (three shapes with glass), the seared block (three shapes), and the casting channel (4 per craft).
- Speed slabs: 6 per craft from 3 of each speed block meta 0 to 6.
- Seared slabs: 6 per craft from 3 of each smeltery and seared block variant (smeltery meta 2, 4, 5, 6, 8, 9, 10, 11).
- Other: 3 glass-like item from 3 clear glass in a shape; ore block from glass blocks and quartz and wood slabs; a glass-block-with-obsidian-and-glowstone-style recipe for the crafting slab item (as listed).

## Ore dictionary melting (every metal fluid type except water, stone, emerald, ender, glass, slime and obsidian; obsidian has its own table)

- nugget: melts at -100 for 16; casts in the table: pattern cast (meta 27) with alubrass 144 or gold 288 (kept); the nugget cast from 16 mB at 40 (used up).
- ingot: melts at -50 for 144; table casts as above.
- dust: -75 for 144 (obsidian: 36).
- crystalline: -50 for 144.
- ore: 0 for 288 (ingot-per-ore setting, default 2 ingots per ore; the mod's setting is read at run time).
- nether ore: 75 for twice that; dense ore: 75 for three times; poor ore: 75 for 16 x the ore setting.
- block: melts at 100 for 1296 (obsidian block: 288); the block casts into the basin at 1296 (time 100).
- Tool-part fluid types register a pattern material for ingot (value 2) and block (value 18).
- Compressed cobblestone (1x to 4x): stone 18 x 9^n at 0. Compressed sand 1x and 2x: glass 9000 and 81000 at 175.

## Tool station: build and rename

- Output slot 0 receives the built tool when the tool slot (slot 1) holds a tool part set. Slots 2 and 3 are the extra inputs; slot 1 is the tool base.
- If slot 1 already holds a modifiable tool: with no modifiers the copy passes through; with inputs, the modifiers apply and the result replaces the output.
- The output is cleared when a built tool would duplicate the existing built marker.
- Name: a non-empty name is applied as a rename (only if the tool allows it).
- The forge variant has three modifier inputs (slots 2 to 4) and the same rules; the tool station has two (slots 2 and 3).

## Part builder (part crafter)

- Two pattern inputs (slots 0 and 1) and two material inputs (slots 2 and 3). Output slots 4 and 5 (top part) and 6 and 7 (bottom part); the top output uses the first pattern and material slots, the bottom the second.
- A part is built only when its output slots are empty; the part's material cost is the pattern's cost divided by the material's value, rounded up, and is consumed from the material slot when the part is taken.
- A top part is built from pattern 0 and material 2 when the top slots are empty; the bottom from pattern 1 and material 3.
- The flags record when a part has been crafted and not yet taken: a crafted top keeps its slots until both top outputs are empty.
- Decision: keep the cost rule as written (ceiling of cost / value), so a part never costs zero material when the pattern has a cost.

## Frypan and furnace cooking

- Frypan: cooks up to 8 items (slots 2 to 9) into the registered result; results stack into the output slots where they fit, else fill an empty slot; each craft takes one input item. Fuel burns while the frypan is active.
- Furnace: smelts the input (slot 0) into slot 2 using the furnace registry; takes one input per smelt; the result stacks up to the result's max stack size and the slot's limit. Fuel in slot 1; slot 2 is output only; slot 0 and slot 1 accept fuel and input from the sides as the furnace's side rules say.

## Containers (screen slots, from the screen code)

- Tool station: tool slot at (225, 38) (only tool items); input slots at (167, 29), (149, 38), (167, 47); player inventory 3x9 at x 118 + 18k, y 84 + 18i, hotbar at y 142.
- Tool forge: tool slot at (225, 38); inputs at (167, 29), (169, 29), (167, 47), (149, 47); player inventory at x 118 + 18k; hotbar at y 142.
- Crafting station: crafting grid 3x3 at offset + 18k, 17 + 18i; result at (94 + offset, 35); player inventory at offset x 84 + 18k as per the container; chest slots at x 8 + 18k, y 19 + 18i (chest rows).
- Furnace: input (56, 17), fuel (56, 53), output (116, 35); player inventory at x 8 + 18k, y 84 + 18i; hotbar at y 142.
- Frypan: fuel-ish slot 1 at (26, 45); slot 2 to 9 cooking grid at (70 + 18x, 27 + 18y); player inventory at x 8 + 18k, y 84 + 18i.
- Part crafter: pattern slots 0 and 1 at (40, 27), (40, 45); material slots 2 and 3 at (58, 27), (58, 45); output slots 4 to 7 at (102, 27), (120, 27), (102, 45), (120, 45); player inventory at x 8 + 18k, y 84 + 18i.
- Part crafter with chest: pattern slots (156, 27), (156, 45); material slots (174, 27), (174, 45); outputs (218, 27), (236, 27), (218, 45), (236, 45); chest of patterns 6 by 8 at x 8 + 18r, y 30 + 18c; player inventory at x 124 + 18k, y 84 + 18i.
- Pattern shaper: input at (48, 35), output at (106, 35) (take only); player inventory at x 8 + 18k, y 84 + 18i.
- Pattern chest: 10 by 4 (up to 40) pattern slots at x 8 + 18r, y 18 + 18c; player inventory at x 17 + 18k, y 86 + 18i.
- The screens' pixel positions are as the containers set them; the GUI drawings are the block entity worker's concern.

## Other

- Battlesign text, the crafting slab, furnace slab and equip block logic were not read in this pass: they are left to the block and block entity parts.

## Open questions

- Melting temperature at or below 20: the heat loop skips such items. Decision: keep the registration values, do not change them; the smelting ticket must confirm in play that registered zero-temperature items melt, and if not, raise the registered temperature to 21 and record it here.
- The alloy setting values and the ore-per-ingot setting are config keys: defaults recorded as read; the config worker owns the keys.
- The fuel value (1300) and heat value (80) meaning: decided as burn-units and heat, to be checked against the fuel registry.
- Pattern cost and material value come from the pattern builder in the library (not in this part). Part-builder cost rule uses that value as read here.
- The tool and part item classes and block classes in this range are other parts' work; this part only names what the stations and recipes consume.

### other5

# tconstruct, part other5 (partial: weaponry read; the rest listed as not read)

Source: TConstruct 1.7.10 build 991 (decompiled tree, one version only). Read this pass: the weapon, ammo, projectile base, bow base, throwing weapon, bolt entity, ammo-slot overlay, crosshair type and the crosshair overlay outline. Not read in this pass: see the last section.

## Weaponry: how a ranged weapon works

Every ranged weapon is a tool whose stats come from its parts (`DrawSpeed` for draw time, `FlightSpeed` for launch speed, `TotalDurability`, `Unbreaking`, `Throwing` for a thrown weapon's windup).

- **Draw.** Holding right-click winds the weapon up. Windup progress is held time divided by the weapon's draw time, capped at 1.0. A weapon with no draw time (windup 0) cannot be drawn and is not used.
- **Minimum draw.** Releasing before the weapon's minimum windup does nothing: no shot, no ammo spent, no durability lost. Minimum is 0.5 for the bows and 0.6 for the throwing knife. The javelin's and shuriken's minimum is not read in this pass.
- **Accuracy.** A spread value runs from the weapon's minimum accuracy (at zero draw) to its maximum accuracy (at full draw): accuracy = min - (min - max) x progress. Lower is tighter.
- **Speed.** Launch speed = the part's flight speed x progress for the bows. Throwing weapons use a fixed speed (javelin 2.0, throwing knife 2.2, shuriken 1.9).
- **Durability.** Each shot costs 1 durability with chance 1 - Unbreaking/10 (so Unbreaking 10 never costs). A weapon at 0 durability breaks and can be repaired; it never vanishes.
- **Zoom.** The view zooms while drawn (short bow 1.2, long bow 1.7, javelin 1.5).

### Shortbow
- Draw time from the limbs; minimum draw 0.5; accuracy fixed at 1.0 (no change while drawn); zoom 1.2.
- Fires arrows or bolts (Tinker ammo or vanilla arrows) from the inventory.
- Full draw adds a critical flag on the arrow.

### Longbow
- Same ammo and draw rules as the shortbow. Accuracy starts at 7.5 at zero draw and tightens to 3.33 at full draw. Zoom 1.7.

### Crossbow
- Uses the bow base with the crossbow body and limb parts (their draw time and speed come from the parts). Its Java-side behaviour (bolt ammo, reload, zoom) is in the Crossbow section of the item contract, not read in this pass.

### Ammunition (arrows, bolts, glass arrows)
- Ammo count is stored on the ammo stack. Its cap = ceil(total durability x ammo modifier), at least 1. Default ammo modifier 1.0 for arrows and bolts; javelin 0.2.
- Adding ammo fills the stack up to the cap; the overflow is handed back (refill by the pick-up path).
- Each shot takes 1 from the stack's count. The stack stays in the inventory at 0; it is not deleted by a shot (vanilla arrows are removed from the slot instead).
- Search order for a bow: Tinker ammo in the hotbar, then vanilla arrows in the hotbar, then Tinker ammo in the rest of the inventory, then vanilla arrows in the rest. A bow with the Infinity enchantment (or in creative) fires without ammo, and with no ammo found it does not draw.
- Bolts are Tinker ammo for the crossbow, stick like arrows, hit with 1.5x armour penetration and play the bow hit sound. Hitbox 0.3 blocks.
- Glass arrows are arrow ammo with a glass head (same rules).

### Ammo overlay (screen)
- While a ranged weapon is in the main hand and ammo for it is in the hotbar, the hotbar slot holding the first matching ammo gets a translucent highlight box (16x16, drawn behind the slot). Nothing is drawn with no ammo or the ammo outside the hotbar.

### Crosshair
- Each ranged weapon picks one of four crosshair styles: square, tip, weird, spike. The overlay draws the style's pieces around the centre, spread by the current accuracy, so the player sees the spread shrink as the draw grows. Textures are the Tinker crosshair sheets (Crosshair, Crosshair2, Crosshair3, Crosshair4).

### Javelin
- Throwing weapon, windup 17 ticks, minimum accuracy 2.5, maximum 0.5, speed 2.0, ammo modifier 0.2. Its windup progress follows a two-part curve over a fifth of the windup time (exact curve in the javelin's feature attributes). Left-clicking an entity with it hits it in melee.

### Throwing knife
- Windup 15 ticks, minimum windup progress 0.6, accuracy 10.0 at zero windup to 1.0 at full, speed 2.2. Uses the shared throwing windup.

### Shuriken
- Windup is instant (progress 1.0); accuracy 0 (perfect); speed 1.9; damage modifier 1.2; has extra durability parts (handle, accessory, extra) so it can wear on three parts.

### Thrown projectiles (entities)
- Arrow (vanilla-style arrow with Tinker stats), bolt (see above), javelin, shuriken and throwing knife each have an entity with its own renderer. Javelin and shuriken renderers are the shared projectile renderer.

## Not read in this pass (open, own pass needed)

- The crafting station, pattern chest and stencil table (they are not in this part's file list; the map lists them with the blocks pass).
- Tool look (how a tool's layers and colours compose): FancyItemRender, FrypanRender, TableRender, the tool proxies and TinkerTools are in this part's list but were not read.
- World items, slime and soil items, drops, plants (world item and block classes in this list, and the world, network, util and config classes): not read.
- Weapon item renderers (bow, crossbow, javelin, knife) and the recipe for the alternate bolt.

Decisions made here: an empty ammo stack stays in its slot at count 0 (as the original does); the overlay highlight covers hotbar slots only (as the original does).

### other6

# tconstruct, part other6 (recipe tables, partial)

Source: TConstruct 1.7.10 build 991 (decompiled tree, one version only). Read this pass: the drying rack registration, the smeltery melting, alloy and casting registrations, the smeltery and tool crafting grids, the part builder and chisel registrations, the material table, the modifier registrations and the alloy config defaults. The world-class list (ore berries, strange food, world renderers, spawn egg, mining explosion) is not read in this pass and is listed at the end.

Values are game-behaviour facts. Ids are snake_case. Unconfirmed vanilla items and blocks are written as `vanilla <role> (srg field_xxx, name not confirmed)`.

## 1. Drying rack (7 entries, all 6000 ticks)

| input | time (ticks) | result |
|---|---|---|
| vanilla raw beef (srg field_151082_bd) | 6000 | jerky meta 0 |
| vanilla raw chicken (srg field_151076_bf) | 6000 | jerky meta 1 |
| vanilla raw meat, meta 2 (srg field_151147_al, name not confirmed) | 6000 | jerky meta 2 |
| vanilla raw fish (srg field_151115_aP) | 6000 | jerky meta 4 |
| vanilla rotten flesh (srg field_151078_bh) | 6000 | jerky meta 5 |
| strange_food meta 0 | 6000 | jerky meta 6 |
| strange_food meta 1 | 6000 | jerky meta 7 |

Jerky is the drying rack's output item, metas 0-7 used by these entries.

## 2. Smeltery melting (entry counts in brackets)

Temperature is the melting point in degrees as the smeltery reads it. Entries given as `base + N` use the fluid's base temperature, which is not found (FluidType not read).

### Explicit items
| item | fluid | mB | temperature |
|---|---|---|---|
| vanilla rotten flesh (field_151078_bh, block form of meat) | blood | 5 | 200 |
| strange_food meta 1 | blood | 160 | 80 |
| tool shard meta 1 (stone) | stone | 4 | base stone + 0 |
| tool shard meta 2 (iron) | iron | 72 | base iron + 0 |
| tool shard meta 6 (obsidian) | obsidian | 72 | base obsidian + 0 |
| tool shard meta 10 (cobalt) | cobalt | 72 | base cobalt + 0 |
| tool shard meta 11 (ardite) | ardite | 72 | base ardite + 0 |
| tool shard meta 12 (manyullyn) | manyullyn | 72 | base manyullyn + 0 |
| tool shard meta 13 (copper) | copper | 72 | base copper + 0 |
| tool shard meta 14 (bronze) | bronze | 72 | base bronze + 0 |
| tool shard meta 15 (alumite) | alumite | 72 | base alumite + 0 |
| tool shard meta 16 (steel) | steel | 72 | base steel + 0 |
| blank pattern meta 1 (x4) | aluminum brass | 144 | -50 |
| blank pattern meta 2 (x4) | gold | 288 | -50 |
| materials meta 36 (glue) | glue | 144 | 0 |
| vanilla ender pearl (field_151079_bi, x4) | ender | 250 | 0 |
| metal block meta 10 (ender metal) | molten ender | 1000 | 50 |
| vanilla water item (field_151126_ay, meta 0) | water | 125 | 0 |
| vanilla iron item (field_151033_d) | iron | 144 | 0 |
| vanilla iron item (field_151111_aL) | iron | 576 | 0 |
| vanilla iron item (field_151133_ar, bucket) | iron | 432 | 0 |
| vanilla iron item (field_151143_au) | iron | 720 | 0 |
| vanilla iron item (field_151108_aI) | iron | 720 | 0 |
| vanilla iron item (field_151109_aJ) | iron | 720 | 0 |
| vanilla iron item (field_151140_bW) | iron | 1440 | 50 |
| vanilla iron item (field_151139_aw) | iron | 864 | 0 |
| vanilla iron item (field_151066_bu) | iron | 1008 | 0 |
| vanilla iron item (field_151097_aZ) | iron | 288 | 0 |
| vanilla emerald (field_151166_bC) | emerald | 640 | -50 |
| materials meta 38 (ardite ingot) | ardite | 144 | 0 |
| materials meta 39 (cobalt ingot) | cobalt | 144 | 0 |
| materials meta 40 (aluminum ingot) | aluminum | 144 | 0 |
| materials meta 41 (manyullyn ingot) | manyullyn | 144 | 0 |
| materials meta 42 (aluminum brass ingot) | aluminum brass | 144 | 0 |
| vanilla iron item (field_151019_K) | iron | 288 | 0 |
| vanilla iron item (field_151040_l) | iron | 288 | 0 |
| vanilla iron item (field_151037_a) | iron | 144 | 0 |
| vanilla iron item (field_151035_b) | iron | 432 | 0 |
| vanilla iron item (field_151036_c) | iron | 432 | 0 |
| vanilla gold item (field_151013_M) | gold | 288 | 0 |
| vanilla gold item (field_151010_B) | gold | 288 | 0 |
| vanilla gold item (field_151011_C) | gold | 144 | 0 |
| vanilla gold item (field_151005_D) | gold | 432 | 0 |
| vanilla gold item (field_151006_E) | gold | 432 | 0 |
| vanilla gold item (field_151153_ao, meta 0) | gold | 1152 | 250 |
| vanilla gold item (field_151153_ao, meta 1) | gold | 10368 | 600 |
| vanilla gold item (field_151060_bw) | gold | 128 | -20 |
| vanilla gold item (field_151150_bK) | gold | 128 | -20 |

Iron and gold items on the explicit list above are the ones the code registers with a fluid type; those tagged `iron`/`gold` take the fluid's base temperature plus the listed offset where the code uses the fluid type form, otherwise the fixed value shown.

### Blocks (explicit)
| block | fluid | mB | temperature |
|---|---|---|---|
| vanilla iron ore (field_150366_p, name inferred) | iron | 288 | 600 |
| vanilla gold ore (field_150352_o, name inferred) | gold | 288 | 400 |
| gravel ore meta 0 | iron | 288 | 600 |
| gravel ore meta 1 | gold | 288 | 400 |
| vanilla iron block (field_150339_S, name inferred) | iron | 1296 | 600 |
| vanilla gold block (field_150340_R, name inferred) | gold | 1296 | 400 |
| vanilla obsidian (field_150343_Z) | obsidian | 288 | 800 |
| vanilla ice (field_150432_aD) | water | 1000 | 75 |
| vanilla packed ice (field_150433_aE) | water | 500 | 75 |
| vanilla snow block (field_150431_aC) | water | 250 | 75 |
| vanilla glass (field_150354_m) | glass | 1000 | 625 |
| vanilla glass (field_150359_w, pane-type block) | glass | 1000 | 625 |
| vanilla glass pane (field_150410_aZ) | glass | 250 | 625 |
| vanilla cobblestone (field_150348_b) | stone | 18 | 800 |
| vanilla cobblestone variant (field_150347_e, compressed cobblestone) | stone | 18 | 800 |
| vanilla emerald block (field_150475_bE) | emerald | 5760 | 800 |
| vanilla emerald-like block (field_150412_bA) | emerald | 1280 | 800 |
| glue block | glue | 1296 | 250 |
| craft soil meta 1 (sand) | stone | 36 | 600 |
| clear glass | glass | 1000 | 500 |
| glass pane | glass | 250 | 350 |
| multi brick meta 4 (iron brick) | iron | 144 | 600 |
| multi brick fancy meta 4 | iron | 144 | 600 |
| multi brick meta 5 (gold brick) | gold | 144 | 400 |
| multi brick fancy meta 5 | gold | 144 | 400 |
| multi brick meta 0 (obsidian brick) | obsidian | 288 | 800 |
| multi brick fancy meta 0 | obsidian | 288 | 800 |
| vanilla ore block (field_150411_aY) | iron | 54 | 0 |
| vanilla block (field_150443_bT) | iron | 288 | 0 |
| vanilla block (field_150445_bS, x4) | gold | 288 | 0 |
| vanilla block (field_150448_aq) | iron | 54 | 0 |
| vanilla block (field_150318_D) | gold | 144 | 0 |
| vanilla block (field_150319_E) | iron | 144 | 0 |
| vanilla block (field_150408_cc) | iron | 144 | 0 |
| vanilla block (field_150381_bn) | obsidian | 576 | 0 |
| vanilla dispenser-type block meta 0-2 (field_150467_bQ) | iron | 4464 | 200 |
| vanilla block (field_150438_bZ) | iron | 720 | 0 |

### Stained glass and glass panes (loops)
- stained clear glass, metas 0-15 (16 entries): gives molten glass 1000 mB at 500 degrees.
- stained clear glass pane, metas 0-15 (16 entries): molten glass 250 mB at 350 degrees.

### Pattern and block items (loops)
- patterns whose cost is set: each pattern output meta 1 melts to stone with temperature `base stone + 8 * pattern cost / 2`, not found: base stone temperature.

Counts are approximate for this pass: the explicit melting list above plus 32 loop expansions (stained glass 16 + 16 panes). The pattern-cost melt to stone is a loop over the pattern outputs and is not expanded.

## 3. Casting table and casting basin

The cooling time is in ticks. `kept` means the cast is reusable; `used` means the cast is spent. `not found` means the overload default was not read.

### Table casting (fixed entries)
| output | fluid | mB | cast | cast kept or used | cooling |
|---|---|---|---|---|---|
| blank pattern meta 1 | aluminum brass | 144 | none | not found | 80 |
| blank pattern meta 2 | gold | 288 | none | not found | 80 |
| emerald (gem cast 26) | aluminum brass | 144 | emerald | kept (gem cast) | 80 |
| emerald (gem cast 26) | gold | 288 | emerald | kept (gem cast) | 80 |
| materials meta 2 (seared brick) | stone | 36 | ingot cast 0 | kept | 80 |
| emerald | molten emerald | 640 | gem cast 26 | kept | 80 |
| materials meta 36 (glue) | glue | 144 | none | not found | 50 |
| strange_food meta 1 | blood | 160 | none | not found | 50 |
| glass pane | molten glass | 250 | none | not found | 80 |
| ender pearl | molten ender | 250 | metal pattern 10 | kept | 50 |
| ender pearl | molten ender | 250 | metal pattern 26 | kept | 50 |

### Table casting: buckets
- one bucket per fluid type (metas 0-25 of the fluid list) from molten fluid 1000 mB, with the bucket as cast, cast used, cooling 10. The ender fluid uses a thermal-foundation bucket (meta 2) when that mod is loaded.
- water bucket: water 1000 mB, bucket cast used, cooling 10.
- lava bucket: lava 1000 mB, bucket cast used, cooling 10.

### Table casting: part casts (metal pattern meta 1 to outputs)
- for each part output meta: the cast is metal pattern meta (index + 1); aluminum brass 144 mB and gold 288 mB fill it, cast kept, cooling 50. Output is the part with meta 32767.
- for each of 10 metal liquids: the metal part output with per-metal damage value gets `pattern cost * 144 / 2` mB of that fluid, cast kept (cast is input cast), cooling 50. The melting entry gets the same amount at temperature 0.
- full guard (metal pattern 22): aluminum brass 144 and gold 288 fill it; output is the full-guard part (meta 32767); cast kept (false), cooling 50.

### Table casting: ingot and nugget casts
- ingot cast (metal pattern 0): aluminum brass 144 or gold 288 onto each ingot shape (4 shapes: 2 items vanilla, seared brick meta 2, materials meta 37): cast kept, cooling 50.
- ingot output from the ingot cast: each ore-dictionary ingot takes ingot cast + aluminum brass 144 / gold 288 (kept, cooling 50), and molten fluid 144 mB back into the ingot with the cast used, cooling 80.
- nugget cast (metal pattern 27): each nugget ore entry takes aluminum brass 144 / gold 288 (kept, cooling 50), and molten fluid 16 mB back into the nugget with the cast used, cooling 40. Oreberry items are excluded.
- gold nugget (field_151150_bK) from gold 128 mB with a vanilla nugget cast: used, cooling 50. Gold ingot (field_151060_bw) gets the same with gold 128 mB onto cast field_151127_ba, used, cooling 50. Gold block (field_151153_ao) gets gold 1152 mB onto vanilla cast field_151034_e, used, cooling 50. Gold head (if loaded) gets gold 1152 mB, used, cooling 50.
- tool materials meta 9-16 are cast from molten fluids 144 mB each with the ingot cast, kept (false), cooling 50, only when the tcon-first config is on: copper (9), tin (10), aluminum (11), cobalt (3), ardite (4), manyullyn (5), bronze (13), aluminum brass (14), alumite (15), steel (16).

### Casting basin (fixed entries, all cooling 100, cast used)
| output | fluid | mB | cast |
|---|---|---|---|
| vanilla iron block (field_150339_S) | iron | 1296 | none |
| vanilla gold block (field_150340_R) | gold | 1296 | none |
| metal block meta 3 (copper) | copper | 1296 | none |
| metal block meta 5 (tin) | tin | 1296 | none |
| metal block meta 6 (aluminum) | aluminum | 1296 | none |
| metal block meta 0 (cobalt) | cobalt | 1296 | none |
| metal block meta 1 (ardite) | ardite | 1296 | none |
| metal block meta 4 (bronze) | bronze | 1296 | none |
| metal block meta 7 (aluminum brass) | aluminum brass | 1296 | none |
| metal block meta 2 (manyullyn) | manyullyn | 1296 | none |
| metal block meta 8 (alumite) | alumite | 1296 | none |
| metal block meta 9 (steel) | steel | 1296 | none |
| vanilla obsidian (field_150343_Z) | obsidian | 288 | none |
| clear glass meta 0 | molten glass | 1000 | none |
| smeltery meta 4 | stone | 144 | none |
| smeltery meta 5 | stone | 72 | vanilla cobblestone (field_150347_e) |
| vanilla emerald block (field_150475_bE) | emerald | 5760 | none |
| speed block meta 0 | tin | 16 | vanilla sand-type block (field_150351_n) |
| vanilla end stone (field_150377_bs) | ender | 50 | obsidian (craft endstone on) |
| vanilla end stone (field_150377_bs) | ender | 250 | vanilla stone (field_150322_A) (craft endstone on) |
| metal block meta 10 (ender) | molten ender | 1000 | none |
| glue block | glue | 1296 | none |

The metal block list in the basin is conditional on the tcon-first config; the iron and gold block entries are not.

### Casting table and basin counts
- table fixed entries: 11; bucket entries: 26 fluids + water + lava (28 lines); part casts: 2 pattern families (2 + 10 metal liquids per part) plus full guard; ingot/nugget casts: 4 ingot shapes plus ore-dictionary expansion.
- basin fixed entries: 21 (12 metals, 9 others including conditional end stone).

## 4. Alloys

The config value multiplies the output amount. Defaults are from the smeltery output config.

| output | output mB | inputs (mB) | config value and default |
|---|---|---|---|
| bronze | 16 x bronze ingot return (default 4) = 64 | copper 48, tin 16 | bronze ingot return = 4 |
| aluminum brass | 16 x aluminum-brass ingot return (default 4) = 64 | aluminum 48, copper 16 | aluminum-brass ingot return = 4 |
| alumite | 16 x alumite ingot return (default 3) = 48 | aluminum 80, iron 32, molten obsidian 32 | alumite ingot return = 3 |
| manyullyn | 16 x manyullyn ingot return (default 1) = 16 | cobalt 16, ardite 16 | manyullyn ingot return = 1 |
| pig iron | 144 x pig-iron ingot return (default 1) = 144 | iron 144, molten emerald 640, blood 80 | pig-iron ingot return = 1 |
| obsidian | 288 (fixed) | lava 1000, water 1000 | none |

Each alloy mixes its inputs in a fixed ratio; the output amount is the ratio's total scaled by the config.

## 5. Crafting grids of the mod's own blocks and items

Grids are written as rows, `.` for empty. `#` is the item listed for that letter. Items in the grids that are other mods' or vanilla names are described by role, not by name.

| item | grid | ingredients |
|---|---|---|
| tool forge (meta 0-13, one per metal block) | `bbb / msm / m m` | b = smeltery meta 2 (seared block of the smeltery), s = tool station wood meta 0, m = the matching metal block |
| crafting slab meta 5 (tool forge slab) | `bbb / msm / m m` | b = smeltery meta 2, s = crafting slab wood meta 1, m = the matching metal block |
| tool station wood (meta 0) | `p / w` | p = blank pattern, w = crafting station wood or crafting slab wood or any wood crafting table (ore-dictionary) |
| tool station wood (meta 2, 3, 4) | `p / w` | p = blank pattern, w = vanilla log meta 1, 2, 3 |
| tool station wood (meta 5) | `p / w` | p = blank pattern, w = chest wood (ore-dictionary) |
| tool station wood (meta 1) | `p / w` | p = blank pattern, w = log wood (ore-dictionary) |
| tool station wood (meta 10-13) | `p / w` | p = blank pattern, w = vanilla planks meta 0-3 (meta 10 also accepts any plank wood) |
| furnace slab meta 0 | `### / # # / ###` | # = vanilla stone slab meta 3 |
| blank pattern (x4) | `ps / sp` | p = plank wood (ore-dictionary), s = stick wood (ore-dictionary) |
| manual book | `wp` | w = blank pattern, p = vanilla book |
| manual book shapeless variants | (shapeless) | manual book with the paper or feather (per pair) |
| seared smeltery meta 0 | `bbb / b b / bbb` | b = seared brick (materials meta 2) |
| seared smeltery meta 1 | `b b / b b / b b` | b = seared brick |
| seared smeltery meta 2 | `bb / bb` | b = seared brick |
| lava tank meta 0 | ring of 8 around a centre (patSurround) | ring = seared brick (#), centre = blockGlass (m, ore-dictionary) |
| lava tank meta 1 | `bgb / ggg / bgb` | b = seared brick, g = blockGlass |
| lava tank meta 2 | `bgb / bgb / bgb` | b = seared brick, g = blockGlass |
| seared block meta 0 | `bbb / b b / b b` | b = seared brick |
| seared block meta 1 | `b b /  b  ` | b = seared brick |
| seared block meta 2 | `b b / b b / bbb` | b = seared brick |
| casting channel (x4) | `b b / bbb` | b = seared brick (materials meta 2) |
| nether smeltery meta 0, 1, 2 | same shapes as seared smeltery | b = nether brick variant (materials meta 37) |
| nether lava tank meta 0-2 | same shapes as lava tank | b = nether brick variant (materials meta 37), g = blockGlass |
| nether seared block meta 0-2 | same shapes as seared block | b = nether brick variant (materials meta 37) |
| speed slab (x6, per speed block meta 0-6) | `bbb` | b = the speed block of that meta |
| seared slab (x6, metas 0-7) | `bbb` | b = seared smeltery meta 2, 4, 5, 6, 8, 9, 10, 11 (one per slab) |
| stained clear glass (x8 per colour, 16 colours) | `ddd / d# d / ddd` style: patSurround with dye as m, clear glass as # | m = dye (ore-dictionary per colour), # = clear glass |
| stained clear glass (shapeless, x1 per colour) | (shapeless) | dye + clear glass, or dye + stained glass meta 32767 |
| stained clear glass pane (x8 per colour) | patSurround with dye as m, glass pane as # | m = dye, # = glass pane |
| stained clear glass pane (shapeless, x1 per colour) | (shapeless) | dye + glass pane, or dye + stained pane meta 32767 |
| glass pane (x16) | `GGG / GGG` | G = clear glass |
| block (srg field_150461_bJ, name not confirmed) | `GGG / GSG / OOO` | G = clear glass, S = vanilla item field_151156_bN (not confirmed), O = obsidian block |
| glass-ring block (quartz-style) | `GGG / QQQ / WWW` | G = ore-dictionary blockGlass, Q = gemQuartz, W = slabWood |
| blank pattern (vanilla items part) | shapeless 6 | paper x3, vanilla item field_151007_F, blank pattern x2 (makes the paper item in shapeless form) |
| paper (materials meta 0) | `pp / pp` | p = vanilla paper item |
| materials meta 6 (mossy stone) | 3x3 full | stone mossy (ore-dictionary) |
| materials meta 7 (vanilla reagent) | `xcx / cbc / xcx` | b = vanilla item field_151129_at, c and x = field_151059_bz and field_151072_bj (both orders) |
| crafted soil meta 0 | shapeless | vanilla item field_151123_aH x4, clear glass, vanilla dirt-type block (field_150346_d) |
| crafted soil meta 2 | shapeless | strange_food x4, clear glass, dirt-type block |
| crafted soil meta 1 (x2) | shapeless | vanilla item field_151119_aD, clear glass, sand-type block (field_150351_n) |
| crafted soil meta 1 (x8) | shapeless | block field_150435_aG meta 32767 plus 4 clear glass and 4 sand-type |
| crafted soil meta 6 (x2) | shapeless | vanilla item field_151075_bm, vanilla block field_150425_aM, sand-type block |
| crafted soil meta 3 | shapeless | dirt-type block, rotten flesh, vanilla item field_151100_aR meta 15 |
| materials meta 25 (gold ring) | `patSurround` ring | m = materials meta 24, # = vanilla item field_151007_F; alt with gold nugget ore-dictionary |
| materials meta 26 (gem cast) | `" c " / "cec" / " c "` | c = materials meta 25, e = gemEmerald |
| crafting station wood (meta 0) | `b` | b = crafter wood or crafting table wood (ore-dictionary) |
| crafting slab wood (x6) | `bbb` | b = crafter wood or crafting table wood |
| crafting slab wood (meta 0) | `b` | b = crafting station wood meta 0 |
| crafting slab wood (meta 1-5) | `b` | b = tool station wood meta 0, 1, 2, 5, 10, 11, 12, 13, forge meta 32767 (per slab meta) |
| materials meta 41 (manyullyn dust) | shapeless | dust ardite, dust cobalt |
| materials meta 42 (aluminum brass dust) | shapeless x4 | dust aluminium x3, dust copper |

Gaps in this table: the stencil table, the pattern chest, the grout, the drying rack (its own grid), the landmine, the travel gear, the strange food and the armour grids beyond the wood and heart canisters. The wood armour grid (helmet, chest, legs, boots) and the heart canister grid were read at `TinkerArmor#craftingTableRecipes` but not transcribed here.

## 6. Tool classes

### Tool materials (19 metas 0-18)
Columns: id, name, harvest level, durability, mining speed, attack, handle modifier, reinforced, stonebound.

| id | name | harvest level | durability | mining speed | attack | handle | reinforced | stonebound |
|---|---|---|---|---|---|---|---|---|
| 0 | wood | 1 | 97 | 350 | 0 | 1.0 | 0 | 0.0 |
| 1 | stone | 1 | 131 | 400 | 1 | 0.5 | 0 | 1.0 |
| 2 | iron | 2 | 250 | 600 | 2 | 1.3 | 1 | 0.0 |
| 3 | flint | 1 | 171 | 525 | 2 | 0.7 | 0 | 0.0 |
| 4 | cactus | 1 | 150 | 500 | 2 | 1.0 | 0 | -1.0 |
| 5 | bone | 1 | 200 | 400 | 1 | 1.0 | 0 | 0.0 |
| 6 | obsidian | 3 | 89 | 700 | 2 | 0.8 | 3 | 0.0 |
| 7 | netherrack | 2 | 131 | 400 | 1 | 1.2 | 0 | 1.0 |
| 8 | slime | 0 | 500 | 150 | 0 | 1.5 | 0 | 0.0 |
| 9 | paper | 0 | 30 | 200 | 0 | 0.3 | 0 | 0.0 |
| 10 | cobalt | 4 | 800 | 1400 | 3 | 1.75 | 2 | 0.0 |
| 11 | ardite | 4 | 500 | 800 | 3 | 2.0 | 0 | 2.0 |
| 12 | manyullyn | 5 | 1200 | 900 | 4 | 2.5 | 0 | 0.0 |
| 13 | copper | 1 | 180 | 500 | 2 | 1.15 | 0 | 0.0 |
| 14 | bronze | 2 | 550 | 800 | 2 | 1.3 | 1 | 0.0 |
| 15 | alumite | 4 | 700 | 800 | 3 | 1.3 | 2 | 0.0 |
| 16 | steel | 4 | 750 | 1000 | 4 | 1.3 | 2 | 0.0 |
| 17 | blue slime | 0 | 1200 | 150 | 0 | 2.0 | 0 | 0.0 |
| 18 | pig iron | 3 | 250 | 600 | 2 | 1.3 | 1 | 0.0 |

Durability here is the material's base durability; the tool's total is built from head and handle parts (`ToolBuilder`, `buildTool`, not read). Speed multipliers per tool class, the longsword charge, which blocks each harvest tool affects and the area rules: not found (the tool core classes under `tconstruct/library/tools` were not read; an outline grep returned only renderer classes).

### Tool recipes (head, handle, accessory, extra; tool station assembly)
| tool | head | handle | accessory | extra |
|---|---|---|---|---|
| pickaxe | pickaxe head | tool rod | binding | |
| broadsword | sword blade | tool rod | wide guard | |
| hatchet | hatchet head | tool rod | | |
| shovel | shovel head | tool rod | | |
| longsword | sword blade | tool rod | hand guard | |
| rapier | sword blade | tool rod | crossbar | |
| frypan | frypan head | tool rod | | |
| battlesign | sign head | tool rod | | |
| mattock | hatchet head | tool rod | shovel head | |
| dagger | knife blade | tool rod | crossbar | |
| cutlass | sword blade | tool rod | full guard | |
| chisel | chisel head | tool rod | | |
| scythe | scythe blade | tough rod | tough binding | tough rod |
| lumberaxe | broad axe head | tough rod | large plate | tough binding |
| cleaver | large sword blade | tough rod | large plate | tough rod |
| excavator | excavator head | tough rod | large plate | tough binding |
| hammer | hammer head | tough rod | large plate | large plate |
| battleaxe | broad axe head | tough rod | broad axe head | tough binding |

### Tool modifiers (registered in the tool builder)
- repair (any tool), diamond (durability +500, tier 3 ... see code, amounts not transcribed), emerald (durability 0.5 multiplier, tier 2), redstone (tier 2, item and block), moss (4, tier 3), blaze powder (7), lava (auto-smelt, tier 6), necrotic (8, tier 1), tier-1/1.5/2 free slots from diamond, gold block, gold/diamond-type items, creative modifier, silk jewel (butter-touch, 12), piston (3), beheading (13), smite (14), anti-spider (15), reinforced from large obsidian plate (16, 1 level), and the omni active tool mod.

Remaining in this part: ToolCore speed multipliers, harvest sets and area rules, the longsword charge, and the full modifier amounts.

## Not read in this pass

- The world item and world model classes (ore berries, strange food, barricade, crystal, oreberry, punji, landmine, slime channel, slime pad, slime and slime model), the spawn-egg dispenser behaviour, the world and world-event classes and the mining explosion. Each needs its own pass; the spawn egg and the mining explosion are hazards and need a line in the Hazards section.
- The stencil table, pattern chest, grout, drying rack grid, landmine, travel gear and strange food grids.
- FluidType base temperatures (needed for the `base + N` melting entries).
- Overload defaults of the 4-argument casting recipe (whether the cast is kept or used).

## Second pass: resolved values

### Fluid base temperatures and the `base + N` rule
Source: TinkerSmeltery (FluidType.registerFluidType calls). Smeltery.addMelting(type, input, N, mB) sets the melting temperature to `base + N`. The code computes a clamp (if the sum is 20 or less, use base) into a local variable, but the value passed on is always `base + N`, so the clamp has no effect. Final temperature = base + N, always.

| fluid | base (degrees) | source |
|---|---|---|
| water | 20 | TinkerSmeltery (packed ice block) |
| iron | 600 | TinkerSmeltery |
| gold | 400 | TinkerSmeltery |
| tin | 400 | TinkerSmeltery |
| copper | 550 | TinkerSmeltery |
| aluminum (and natural aluminum) | 350 | TinkerSmeltery |
| cobalt | 650 | TinkerSmeltery |
| ardite | 650 | TinkerSmeltery |
| aluminum brass | 350 | TinkerSmeltery |
| alumite | 800 | TinkerSmeltery |
| manyullyn | 750 | TinkerSmeltery |
| bronze | 500 | TinkerSmeltery |
| steel | 700 | TinkerSmeltery |
| obsidian | 750 | TinkerSmeltery |
| ender | 500 | TinkerSmeltery |
| glass | 625 | TinkerSmeltery |
| stone | 800 | TinkerSmeltery |
| emerald | 575 | TinkerSmeltery |
| pig iron | 610 | TinkerSmeltery |
| glue | 125 | TinkerSmeltery |
| slime | 250 | TinkerWorld |
| nickel, lead, silver, platinum, invar, electrum | 400 | TinkerThermalFoundation (only when that mod is loaded) |
| lumium | 370 | TinkerThermalFoundation (conditional) |
| signalum | 450 | TinkerThermalFoundation (conditional) |
| mithril | 800 | TinkerThermalFoundation (conditional) |
| enderium | 1000 | TinkerThermalFoundation (conditional) |

Resolved `base + N` entries (from section 2, with the offsets as written there):
- tool shards: stone 800, iron 600, obsidian 750, cobalt 650, ardite 650, manyullyn 750, copper 550, bronze 500, alumite 800, steel 700 (each `+ 0`).
- blank patterns: aluminum brass 350 + (-50) = 300 for meta 1; gold 400 + (-50) = 350 for meta 2.
- ender metal block (meta 10): ender 500 + 50 = 550 (molten ender 1000 mB).
- vanilla iron item at 1440 mB: iron 600 + 50 = 650.
- vanilla emerald item: emerald 575 + (-50) = 525.
- vanilla gold item meta 0 (1152 mB) at 250 and meta 1 (10368 mB) at 600: fixed values, not base-relative (kept as written in section 2).
- smeltery/water and glass entries with fixed temperatures above: fixed.
Entries whose temperature in section 2 is already a plain number are fixed, not base-relative.

### Casting default (kept or used)
LiquidCasting.addCastingRecipe: the overloads without a `consume` argument pass consume = false. So the 4-argument form (output, metal, cast, delay) and the 3-argument form (output, metal, delay) keep the cast (cast reused). Only the explicit 5-argument form with `consume = true` uses the cast up. The bucket and the gold nugget/ingot casts in section 3 were written as `used` from the explicit form, so they stay as written there. Entries in section 3 marked `not found` for kept/used are kept (cast not used up) by this default, except the 3-argument no-cast entries, which have no cast to consume.

### Casting table and basin: cooling unit
All cooling values are in ticks. Delay values in section 3 are the `delay` argument as written.

### Alloy config
Output = config value x base ratio, as section 4 states. Defaults: bronze 4, aluminum brass 4, alumite 3, manyullyn 1, pig iron 1 (config defaults only; the obsidian alloy is fixed at 288).

### Tool mining speed (HarvestTool, AbilityHelper)
- Speed for a block the tool is effective on: trueSpeed = (sum of MiningSpeed of the parts present) / (heads x 100) x breakSpeedModifier, plus the stonebound bonus. heads = number of parts counted (head always; +1 for each of the second head, handle and extra part present).
- Broken tool: speed 0.1. Tool harvest level below the block's required level: speed 0.1. Not effective: the vanilla speed.
- Harvest level for a tool: the material's harvest level (table in section 6); broken tool gives level 0.
- breakSpeedModifier (base value 1.0): Excavator 0.4, Lumber axe 0.4, Hammer 0.4; all other tools 1.0 (the base class default). Pickaxe, shovel, hatchet, mattock, scythe, battleaxe, rapier, dagger and the others: 1.0.
- Durability: the Hammer uses 4 parts (getPartAmount 4) with durability type 2 for the accessory and extra parts. Other tools' durability multipliers: not found (ToolCore durability code not read).

### Harvest tool classes (per tool: harvest type, base damage, area, speed modifier, effective materials)
Base damage is the constructor int. Area is breakRadius x breakDepth from AOEHarvestTool (ctor args: base damage, radius, depth).

| tool | class base | harvest type | base damage | area (radius, depth) | breakSpeedModifier | effective materials |
|---|---|---|---|---|---|---|
| pickaxe | HarvestTool | pickaxe | 1 | none | 1.0 | 7 materials (below) |
| shovel | HarvestTool | shovel | 2 | none | 1.0 | 6 materials (below) |
| hatchet | HarvestTool | axe | 3 | none | 1.0 | 6 materials (below) |
| hammer | AOEHarvestTool | pickaxe | 2 | 1, 0 | 0.4 | 6 materials (below) |
| excavator | AOEHarvestTool | shovel | 2 | 1, 0 | 0.4 | 6 materials (same as shovel) |
| lumber axe | AOEHarvestTool | axe | 0 | 1, 1 | 0.4 | 5 materials (below) |
| battleaxe | AOEHarvestTool | axe | 4 | 1, 1 | 1.0 | 5 materials (below) |
| mattock | DualHarvestTool | axe (primary), shovel (secondary) | 3 | none | 1.0 | axe: 5 materials; shovel: 3 materials |
| scythe | Weapon | none (weapon) | 4 | none | not found | 6 materials (below) |

Area rule (AOEHarvestTool.onBlockStartBreak): when the struck block is effective for the tool and the tool is not broken, a box is broken around it. The box is radius wide and radius tall, and depth deep, oriented by the face that was hit: hit on the top or bottom face gives depth on Y and radius on Z; hit on the north or south face gives depth on Z; hit on the east or west face gives depth on X. The ray length to find the face is 4.5 blocks. Extra blocks are broken only when the tool is effective on them; the struck block is broken last. Material per face is per block, not per tool, and no extra damage is added in that loop.

Effective material sets (srg field ids; names not confirmed unless marked):
- pickaxe: field_151576_e, field_151573_f, field_151588_w, field_151592_s, field_76233_E, field_151574_g, field_151594_q.
- shovel and excavator: field_151577_b, field_151578_c, field_151595_p, field_151597_y, field_151596_z, field_151571_B.
- hatchet: field_151575_d, field_151584_j, field_151582_l, field_151594_q, field_151570_A, field_151572_C.
- hammer: pickaxe set without field_151594_q (6 materials: field_151576_e, field_151573_f, field_151588_w, field_151592_s, field_76233_E, field_151574_g).
- lumber axe and battleaxe: field_151575_d, field_151582_l, field_151594_q, field_151570_A, field_151572_C (battleaxe adds nothing else).
- mattock axe: field_151575_d, field_151570_A, field_151585_k, field_151582_l, field_151572_C; mattock shovel: field_151577_b, field_151578_c, field_151571_B.
- scythe: field_151569_G, field_151570_A, field_151585_k, field_151584_j, field_151582_l, field_151572_C.

Material name inference (inferred, from the 1.7.10 material set and the tools' use): field_151576_e rock, field_151573_f iron, field_151574_g anvil, field_151592_s glass, field_151575_d wood, field_151577_b grass, field_151578_c ground, field_151595_p sand, field_151596_z snow, field_151597_y packed ice, field_151570_A cactus, field_151571_B clay, field_151584_j leaves, field_151585_k plants, field_151582_l vine, field_151569_G web, field_151594_q circuits (inferred). The rest (field_151588_w, field_76233_E, field_151572_C) are not confirmed.

### Longsword charge
Longsword extends Weapon with base damage 4, charge use action (bow-style). chargeAttack() = 1.5. While charging, the use time is counted as the max use duration minus the remaining count (`time`). Movement only while time > 5 (ticks):
- vertical: a jump boost of 0.2, and on the ground ... plus vy += min(0.56, 0.02 x time + 0.2).
- horizontal speed = min(0.925, 0.05 x time), along the player's facing, with the sprint flag set.
The max use duration (`func_77626_a`) is not read here: not found (ToolCore or Weapon base class).

### Tool modifiers (registered with ModifyBuilder; values are levels per item, the `values` array)
ItemModTypeFilter(effect, name, items, values): each item in the list adds that many levels per item (per the `values` array). Tool-stat effects are `effect` ids as written.

| modifier | effect id | items (per item levels) | max | notes |
|---|---|---|---|---|
| lapis (Luck) | 10 | lapis item meta 4 (1), lapis block (9) | 450 | |
| quartz (Sharpness, ModAttack) | 11 | quartz item (1), quartz block meta 32767 (4) | 72 (threshold 24) | |
| redstone | 2 | redstone dust (1), redstone block (9) | not found | |
| diamond (durability) | 0 | diamond (durability +500, tier 3) | not found | ModDurability, multiplier 0.0 |
| emerald (durability) | 1 | emerald (durability multiplier 0.5, tier 2) | not found | ModDurability, add 0 |
| moss | 4 | mossy stone material meta 6 (level 3) | 3 | ModInteger |
| blaze powder | 7 | blaze powder (1) | not found | |
| lava (auto-smelt) | 6 | materials meta 7 (tier 6) | not found | ModAutoSmelt |
| necrotic | 8 | materials meta 8 (level 1) | 1 | ModInteger |
| piston | 3 | piston block (1) | not found | |
| smite | 14 | holy soil (1) | not found | |
| anti-spider | 15 | spider eye (1) | not found | |
| butter-touch | 12 | silky jewel (12) | not found | ModButtertouch |
| tier-1 free slot | (extra) | diamond, gold block | | ModExtraModifier "Tier1Free" |
| tier-1.5 free slot | (extra) | sponge block, golden apple meta 1 | | "Tier1.5Free" |
| tier-2 free slot | (extra) | field_151156_bN item | | "Tier2Free" |
| repair | - | any tool | | ModToolRepair |
| creative | - | creative modifier item | | ModCreativeToolModifier |

"items (per item levels)" means the values array: for example redstone dust gives 1 level and a redstone block gives 9. "not found" in the max column means the max was not read from the modifier class.

### Crafting grids (second pass)
| item | grid | ingredients |
|---|---|---|
| drying rack (meta 0) | `bbb` (one row) | b = slabWood (ore-dictionary) |
| wood helmet | `www / w w` | w = logWood (ore-dictionary) |
| wood chestplate | `w w / www / www` | w = logWood |
| wood leggings | `www / w w / w w` | w = logWood |
| wood boots | `w w / w w` | w = logWood |
| heart canister (meta 0, from aluminum) | `## / ##` | # = ingotAluminum (or ingotAluminium) |
| heart canister (meta 0, from tin) | ` # / #B# / ` ` # ` | # = ingotTin, B = vanilla item field_151103_aS (name not confirmed) |
| diamond apple | ` d / d#d / ` ` d ` | d = gemDiamond, # = vanilla apple (field_151034_e, inferred) |
| heart canister meta 2 | shapeless | diamond apple, materials meta 8 (slime), canister meta 0, canister meta 1 |
| heart canister meta 1 | shapeless | canister meta 3 |
| heart canister meta 4 | shapeless | canister meta 2, canister meta 3, golden apple meta 1 (field_151153_ao, meta 1) |
| knapsack | `###` / `rmr` / `###` | # = vanilla item field_151116_aA (leather), r = tough rod meta 2, m = ingotGold (or aluminum brass materials meta 14) |
| travel goggles | `# #` / `q#q` / `g g` | # = leather, q = blockGlass, g = ingotGold |
| travel wings | `g g` / `i#i` / `i i` | g = ingotGold, # = ender pearl (field_151079_bi), i = ingotBronze |
| travel vest | `#w#` / `#i#` / `#w#` | # = leather, i = ingotAluminum, w = wool meta 32767 (vanilla block field_150325_L) |
| travel boots | `#s#` / `#i#` / `#s#` | # = leather, s = string (field_151007_F), i = ingotAluminum |
| travel gloves | `  #` / `###` / ` ##` | # = leather (shaped) |
| travel belt | `###` / `ici` / `###` | # = leather, c = chestWood, i = ingotAluminum |
| travel gear grid tail | see TinkerArmor#craftingTableRecipes | (rest of list after line 200 not read) |
| tool forge (meta 0-13) | `bbb / msm / m m` | b = seared smeltery meta 2, s = tool station wood meta 0, m = metal block of that meta |
| tool station wood (meta 0, four variants) | `p / w` | p = blank pattern, w = crafterWood, craftingTableWood, crafting station wood, or crafting slab wood meta 0 |
| tool station wood (meta 5) | `p / w` | w = chestWood |
| tool station wood (meta 1) | `p / w` | w = logWood |
| tool station wood (meta 10) | `p / w` | w = plankWood or planks meta 0 |
| world: metal blocks (meta 0-9) | `###/###/###` | # = matching metal ingot material (meta 3,5,6,4,7,0,1,2,8,9 mapped in order) |
| world: 16 stained glass colours (x8) | patSurround | m = dye (dyeBlack ... dyeWhite, 16 colours), # = vanilla glass (field_150325_L, meta 32767) |
| world: stone torch (x4) | `p / w` | p = vanilla item field_151044_h meta 32767, w = rodStone |
| world: stone ladder (x3) | `w w / www / w w` | w = rodStone |
| world: wooden rail (x4) | `b b / bxb / b b` | b = plankWood, x = stickWood |
| world: tool rod (x4, stone) | `c / c` | c = cobblestone (vanilla block field_150348_b) |
| world: tool rod (x2, cobblestone variant) | `c / c` | c = field_150347_e |

Not found: stencil table (ToolProxyCommon stencilTableID = 3; recipe not in TinkerTools#craftingTableRecipes lines 844-1041), pattern chest (PatternChestLogic is on CraftingSlab; its recipe not read), grout (CraftedSoil meta 1 and 7 are named Grout; recipe not read), landmine (blocks/traps/Landmine and mechworks BlockLandmine; recipe not read), strange food (no grid read; strange food meta 0 and 1 are dried and melted only). 

### Not found (second pass)
- Stencil table, pattern chest, grout, landmine, strange food grids: not found in TinkerTools#craftingTableRecipes (844-1041), TinkerWorld#craftingTableRecipes (289-375), TinkerArmor#craftingTableRecipes (139-200). Not read: the rest of TinkerWorld and TinkerTools after line 1041.
- Vanilla item and block names for field_ ids: no SRG mapping file under assets/ (searched assets depth 3 for srg, tsrg, mcp and mappings files; only mod folders). All field_ ids stay unnamed except those marked inferred.
- Tool durability multipliers per class, the max use duration for the longsword, Scythe's mining speed modifier: not found (ToolCore and Weapon base classes not read).
- Modifier max values for redstone, diamond, emerald, blaze, lava, piston, smite, anti-spider, butter-touch: not found in this pass (the modifier classes under tconstruct/modifiers/tools were not read).

## Third pass (targeted)

### Grids not found in the craftingTableRecipes methods (name search, all classes)
- stencil_table: not found: 'stencilTable' is only a boolean field of CraftingStationLogic; no recipe registration in TinkerTools, TinkerTools#addRecipesForToolBuilder or TinkerMechworks.
- pattern_chest: not found: PatternChestLogic is referenced by CraftingStationLogic only; no registration or recipe found.
- part_builder: not found as a block recipe; partBuilderID = 1 is a GUI id (ToolProxyCommon). Tool station wood meta 0 (TinkerTools#addRecipesForToolBuilder, lines 881-891) is the crafting-station-derived tool station; treat the part builder as unconfirmed.
- tool_station_wood meta 5 (TinkerTools#addRecipesForToolBuilder, line 902): blank pattern + 'w' = chest wood (ore tag chestWood), 1 pattern in the 'p' slot over 'w' stack vertically ("p" / "w").
- tool_station_wood meta 1 (line 905): blank pattern over logWood ore tag.
- tool_station_wood meta 10, 11, 12 (lines 908-914): blank pattern over vanilla log blocks meta 0, 1, 2 (srg field_150344_f).
- tool_station_wood meta 2, 3, 4 (lines 893-899): blank pattern over vanilla wood meta 1, 2, 3 (srg field_150364_r).
- craftingStationWood meta 0 (TinkerTools lines 988-989): one wood ('b') plus ore tag crafterWood, or craftingTableWood; shaped, 1 wood in the centre column. Slab: craftingSlabWood meta 0 (line 992) from one station; 6 from three wood ('bbb') (lines 990-991).
- grout: craftedSoil meta 1 (TinkerTools line 960), shapeless: clay ball (srg field_151119_aD) + sand (srg field_150354_m) + gravel (srg field_150351_n) -> 2 grout. Second grout route: craftedSoil meta 6 (line 975): srg field_151075_bm + srg field_150425_aM + gravel -> 2.
- craftedSoil meta 0 (line 950): 4 bone meal (srg field_151123_aH) + sand + dirt (srg field_150346_d) -> 1 slime sand. craftedSoil meta 2 (lines 954-959): 4 strange food + sand + dirt -> 1. craftedSoil meta 3 (line 976): dirt + rotten flesh (srg field_151078_bh) + bone meal (dye meta 15, srg field_151100_aR) -> 1.
- craftedSoil meta 4 (holy soil, TinkerTools line 717) and the smelting melt of craftedSoil into molten stone 36 mB (TinkerSmeltery line 892, 600 ticks) are in the melting section.
- strange_food: meta 0 and meta 1 are drying-rack inputs (see section 1). Meta 1 table casting: blood 160 mB, cast time 50 (TinkerSmeltery line 666, table casting, consumed null). Meta 1 melting: blood 160 mB at 80 (TinkerSmeltery line 795). Meta 2 is the output of the Blue Slime drop (BlueSlime entity returns strangeFood; ability spawn in TActiveOmniMod lines 189-191): not a grid.
- landmine (TinkerMechworks#init lines 43-72), shaped, 'mcm' / 'rpr' over blank pattern meta 1 (c), redstone dust (r), piston (p, vanilla field_150456_au): meta 0 plank wood (ore plankWood); meta 1 stone (vanilla field_150348_b); meta 2 obsidian (vanilla field_150343_Z); meta 3 srg field_151107_aW (name not confirmed). Landmine meta 0-3 each output 1.
- faucet: seared block meta 1 (TinkerSmeltery line 567): 'b b' / ' b ' of seared brick (TinkerTools.materials meta 37). Confirmed by the manual icon registration (SmelteryProxyClient line 73 maps "faucet" to seared block meta 1).
- seared brick: TinkerTools.materials meta 37 (TinkerSmeltery line 570). Seared block meta 0 (furnace-like, 3x3 with hole, line 566), meta 2 (line 568), smeltery nether variants (lines 571-579), casting channel 4 (line 569 and 580, 'b b' / 'bbb').
- casting table and basin: not found as seared-brick grids; they are fluid casting entries (section 3 in this file).

### Travel gear grids
- not found: the TinkerArmor#registerModifiers range (lines 212-250) holds modifier registrations, not grids; the travel gear grid list after the previous pass's stop line was not located by name search ('TravelMod', 'travel' in TinkerArmor).

### Modifier limits, effects and registration (tconstruct/modifiers/tools; registered in TinkerTools#addRecipesForToolBuilder area lines 683-722)
| modifier | class (base) | registration | max per stack (matching items) | effect |
|---|---|---|---|---|
| redstone | ModRedstone (ItemModTypeFilter) | effect 2, items redstone dust (1) and block (9), line 692 | 50 | +haste; mining speed += amount * boost, boost = 8 + ((current-1)/50)*2 (+2 per handle, accessory or extra durability type 2); valid for tools with traits harvest or utility, not windup |
| blaze | ModBlaze (ItemModTypeFilter) | effect 7, blaze powder (1), line 697 | 25 | fiery counter += amount; valid for traits melee or ammo |
| piston | ModPiston (ItemModTypeFilter) | effect 3, piston item (1), line 713 | 10 | knockback += 0.1 per amount; valid for traits weapon or ammo |
| smite | ModSmite (ItemModTypeFilter) | effect 14, holy soil (1), line 718 | 36 | tag 'Smite'; valid for all tools (no type filter) |
| anti_spider (bane of arthropods) | ModAntiSpider (ItemModTypeFilter) | effect 15, spider eye (1), line 720 | 4 | tag 'ModAntiSpider'; no type filter |
| butter_touch (silk touch) | ModButtertouch (ModBoolean) | effect 12, silky jewel (1), line 711 | single use (boolean) | adds enchantment silk touch level 1; -3 attack (floor 0); -300 mining speed (floor 0) on MiningSpeed and MiningSpeed2; blocked when Lava or Lapis already present; valid for traits weapon or harvest |
| lava (auto smelt) | ModAutoSmelt (ModBoolean) | effect 6, materials meta 7, line 699 | boolean | auto-smelt; tag 'Lava' |
| diamond | ModDurability | effect 0, diamond (1), line 683 | (not read) | bonus durability +500; mod durability 0.0 |
| emerald | ModDurability | effect 1, emerald item (vanilla field_151166_bC), line 687 | (not read) | bonus durability 0; mod durability +0.5; level 2 |
| necrotic | ModInteger | effect 8, materials meta 8, line 702 | (ModInteger max not read) | level 1 |
| reinforced | ModReinforced (ModInteger) | effect 16, obsidian plate, line 722, increase 1 | (ModInteger max not read) | adds to Unbreaking tag |
| repair | ModRepair (ItemModifier), no-arg ctor | not located in the registration range | n/a | repair cost per tool; repair count reduces the increase to a floor of 50% (repairCount < 0.5 -> 0.5) |
| moss | ModInteger | effect 4, materials meta 6, line 694, level 3 | (not read) | level 3 |
| windup (weaponry) | ModWindup | TinkerWeaponry line 122, effect 2, redstone items, values 1 and 9 | (not read) | valid for weapon-type tools |
| fluxed | ModFlux | TinkerTools line 492 | n/a | not read |
| lapis | ModLapis | TinkerTools line 496, effect 10, lapis item and block, values 1 and 9 | (not read) | counts as Lapis (blocks silk touch) |

Notes on the rules:
- Redstone, blaze, piston, smite, anti-spider share the same stacking rule: when no entry exists, the first modifier slot is used; a new level block opens when keyPair[0] is a multiple of max, then keyPair[1] += max and modifiers counter -1; a full entry (current == max) is accepted only with a free modifier slot.
- The reinforced, moss and necrotic maxima are the ModInteger default (not read).

### Tool classes: durability, attack and mining speed
| class | getDurabilityModifier | getDamageModifier | breakSpeedModifier | other |
|---|---|---|---|---|
| ToolCore (base, ToolCore#getDurabilityModifier line 514, #getDamageModifier line 522) | 1.0 | 1.0 | n/a | n/a |
| HarvestTool (HarvestTool#breakSpeedModifier line 69) | n/a | n/a | 1.0 (base) | n/a |
| Scythe (Scythe lines 89-91, 119-121, 94-96, 109-111) | 3.0 | 0.75 | not found in Scythe (Scythe extends Weapon, not HarvestTool) | repair cost 4.0; durabilityTypeAccessory 1; durabilityTypeExtra 1 (Scythe lines 114-116) |
| Excavator (Excavator#breakSpeedModifier) | not read | not read | 0.4 | - |
| Hammer (Hammer#breakSpeedModifier) | not read | not read | 0.4 | - |
| LumberAxe (LumberAxe#breakSpeedModifier) | not read | not read | 0.4 | - |
| Longsword (Longsword#chargeAttack line 37) | not read | not read | n/a | charge attack 1.5 |
- Longsword use action: EnumAction.bow (Longsword#func_77661_b, lines 23-25). Longsword max use duration: not found: Longsword, Weapon and ToolCore do not override func_77626_a; it is inherited from vanilla Item (value not read in this tree).
- Weapon (library/tools/Weapon.java): getDurabilityModifier and getDamageModifier not overridden in Weapon (not found by name in library/tools).

### Sponge (tier-1.5 free slot)
- Removed the guess. The 'Tier1.5Free' extra modifier (TinkerTools line 706) takes a block srg field_150484_ah (name not confirmed; not sponge: 'sponge' occurs nowhere in the tree) and enchanted golden apple (srg field_151153_ao, meta 1). Not found: any sponge reference.

### structure_gen

# tconstruct: structure generation (village smeltery, village tool house, the tinker villager)

Source: TConstruct 1.7.10 build 991 (decompiled). Block-by-block layouts are read from the village piece code, coordinates are relative to the piece's bounding box (x, y up, z). Where a block's name is not resolved in this pass it is marked "(name to confirm)": the test-smith contract resolves it against the registry, the port must not guess.

Registration: villages get the tinker villager (profession id 78943), its trade handler, the tool house piece and the smeltery piece. Both pieces are registered only when the village option is on (config key: add to villages). The smeltery piece is registered only when the Tinkers' Smeltery pulse is loaded; in this single-mod port that pulse is always on, so the smeltery piece is always registered. Decision: register it (cleanest default, no config branch).

## Village smeltery (piece, 9 x 3 x 7)

Placement: village creation weight 9, at most 1 per village. It is set down at ground level: the piece sinks until its floor sits on the average ground height of the footprint (2 blocks of headroom above it). If the footprint is not clear of other pieces or its ground is unsafe, the piece is dropped.

Layout (x 0-8, y 0-2 inside the box, z 0-6):
- Floor: a plain floor block (name to confirm) covers the 7 x 7 footprint at x 1-7, z 0-6, at y 0. Two 1-wide floor strips run along x 0 and x 8 (z 1-5). Under the floor, the ground fill runs down to the foundation line.
- Air: the whole 9 x 3 x 7 box is cleared to air first.
- Smeltery body: a 5 x 3 x 5 block of the smeltery controller block (the Tinkers' smeltery, metadata 2), x 2-6, y 0-2, z 1-5. Inside it a 3 x 2 x 3 cavity of air at x 3-5, y 1-2, z 2-4 is carved out, so the bottom row (y 0) is solid and the walls are 1 block thick.
- Seared bricks (the seared-stone block, the smeltery's base brick) at the four corners of the 3 x 3 interior ring, all at y 1: meta 0 at (1,1,2) and (7,1,2); meta 2 at (1,1,4) and (7,1,4).
- Walls and roof: the outer ring at x 0 and x 8 and z 0 and z 8 is cleared, then the perimeter gets the ground fill and the air above is cleared for y 1 to 5 (the walls are open air above the body). No chest, no villager inside the smeltery.
- Result: a small walled smelter block with a visible 3 x 3 cavity and its seared corners, open on the sides.

Loot: none.

## Village tool house (piece, 7 x 6 x 7)

Placement: village creation weight 30, cap per village is the village's size index plus rand(0-3) (the source's third weight argument). Set down at ground level, headroom 4 blocks.

Layout (x 0-6, y 0-5, z 0-6):
- Foundation: cobblestone (vanilla block) fills the full 7 x 7 at y 0, and the ground fill runs below it.
- Upper floor: a wood-plank floor (planks, metadata 0) at y 0 in the inner 5 x 5 (x 1-5, z 1-5). A 3 x 3 wool block (wool, colour not set in the source; default white) sits at x 2-4, z 2-4 on y 0.
- Corner pillars: logs (wood logs, metadata 0) at the four corners, x 0 and x 6 and z 0 and z 6, from y 1 to y 4.
- Walls: the outer ring at x 0, x 6, z 0, z 6, y 1 to 4, is planks at y 1, 3 and logs at the corners and along y 4, with planks between. Windows (pane blocks, name to confirm) sit at y 2 on each wall, one or two per face.
- Roof: a 7 x 7 layer at y 5 of a roof block (name to confirm) over the whole footprint, plank infill at y 4 on the inside ring.
- Interior air: x 1-5, y 1-5, z 1-5 is cleared to air, except the furnishings below.
- Door: a wooden door (name to confirm) placed at (3, 1, 0), the south wall.
- Stairs or ladder column: a four-block column at (3, 1-4, 5), the ladder block (name to confirm), metadata 3 (facing into the room).
- Workstations (all at y 1, floor level):
  - Tool station (wood tool station, metadata 0) at (1,1,1).
  - Pattern chest (tool station, metadata 5, a chest of wood patterns) at (1,1,2), loot: the house pattern table below.
  - Tool station, metadata 1, at (1,1,3).
  - Crafting station (wood crafting station, metadata 5) at (1,1,4), loot: the house chest table below.
  - Tool station, metadata 10, at (1,1,5).
  - Chest (vanilla chest, facing 3) at (4,1,5), loot: the house chest table below.
  - A workstation-type block (name to confirm, metadata 3) at (5,1,5).
- Clearing: the box above the footprint is cleared to air up to y 9, and the ground fill under the foundation is cobblestone down to the ground line.

Villager: a single tinker villager (profession 78943) spawns at (3,1,3) (the middle of the room), with the trade table below.

Loot tables (the two house tables, defined at mod load):
- House chest table: 3 to 27 picks per chest. Entries: one heart canister (armour item, metadata 1), weight 1, 1 to 1 count; and 12 tool-part types (pickaxe head, shovel head, hatchet head, binding, sword blade, wide guard, hand guard, crossbar, knife blade, frypan head, sign head, chisel head) each in 12 material metadata values (0, 1, 2, 3, 4, 5, 6, 8, 9, 13, 14, 17), each weight 15, 1 to 1 count. Total 144 part entries plus the canister.
- House pattern table: 5 to 30 picks per pattern chest. Entries: wood patterns (metadata 1 to 13, weight 20, count 1 to 3 each) and wood pattern metadata 22 (weight 40, count 1 to 3).

## Tinker villager (profession id 78943)

Registered as a villager profession only when the village option is on. Trades are added only when the trading option is on (decision: both on by default).

On each new villager of this profession, 5 trades are added:
- Four trades, for result metadata 8, 9, 10, 11 of the oreberry item: each takes a random ingredient count in [7, 17] from the ingredient list and an optional second ingredient (only if the first is under 13); the result count is round((total - 5) / 4), at least 1.
- A fifth trade, with the same kind of input, for the second oreberry item (metadata 8).

Ingredient list (one random entry per trade, count capped by the entry's stack size): 64 of the workstation-type block (name to confirm, ladder-like), 64 of a 3-stack block (name to confirm), 64 each of the four barricade blocks (birch, jungle, oak, spruce), 64 of the punji block, 3 each of the wood tool station (metadata 0, 1, 5, 10), 64 each of the landmine (metadata 0 to 3).

Open question (decided): trade result metadata 8-11 is the oreberry item's metadata, not the bush block's metadata (12-15) used in the world generation part. Decision: keep the item metadata as given; the blocks part maps item to block.

## Attributes (what the mod must do)

- The smeltery piece appears at weight 9, one per village, sits on ground, and shows the 5 x 3 x 5 smeltery body with its 3 x 2 x 3 cavity and four seared corners. It has no chest.
- The tool house appears at weight 30 with the cap above, sits on ground, and shows the 7 x 6 x 7 box with the layout above: six workstations at floor level, one door, two chests at (1,1,2) and (1,1,4) and (4,1,5), and one villager at (3,1,3).
- Each house chest rolls 3 to 27 picks from the house chest table, and each pattern chest rolls 5 to 30 picks from the pattern table.
- The tinker villager sells the five berry trades above once per villager, and the ingredient list is the list above.
- Villages with both options off add nothing of this part.

## Open questions

- Several vanilla block names are not resolved in this pass (floor, roof, window pane, door, ladder, workstation-type block, the 3-stack ingredient, the punji block, the barricade names). Decision: the test-smith contract confirms each name against the registry; the blocks part owns the block.
- The wool colour for the tool house centre is not set in the source (default white). Decision: white.
<!-- parts:end -->

## Left out

- `tool_glass_arrows`: not made. Proof: TinkerWeaponry registers it only in registerLegendaries (lines 263-265); no addRecipe or drop names it, and its only other reference is the creative listing. Its contract moved to target/fleet/scratch/.
- `blood_block`, `blood_channel`: not made. Proof: both belong to the Blood Magic integration (the Blood fluid and a casting channel that carries only it); Blood Magic is another mod, not in this port. Blood Magic is not made in Rekkit; no contract file exists for either.

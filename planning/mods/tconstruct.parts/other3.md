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

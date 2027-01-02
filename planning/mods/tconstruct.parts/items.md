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

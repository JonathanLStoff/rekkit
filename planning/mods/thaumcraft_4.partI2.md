# Thaumcraft 4.2.3.5 (1.7.10) outline, part I2: item stats, armour sets, hover, runic shielding, enchantments, food

Scope: what partI1 left open. ItemArmor constructor args are (material, renderIndex, armorType); armorType 0 helmet, 1 chest, 2 legs, 3 boots. Durability is setMaxDamage (0 = not damageable). Stack size default is 1 for armour and tools, 64 for plain items, otherwise setMaxStackSize.

## 1. Item stats table

| Item (ConfigItems field) | Class | Stack | Durability | Rarity | Enchantability | Notes |
|---|---|---|---|---|---|---|
| Traveller boots (itemBootsTraveller) | ItemBootsTraveller | 1 | 350 | rare | 25 (armorMatSpecial) | ctor (special, 4, 3) |
| Hover harness (itemHoverHarness) | ItemHoverHarness | 1 | 400 | epic | 25 (armorMatSpecial) | ctor (special, 1, 1) chest |
| Goggles (itemGoggles) | ItemGoggles | 1 | 350 | rare | 25 (armorMatSpecial) | ctor (special, 4, 0) helmet |
| Thaumium helm/chest/legs/boots | ItemThaumiumArmor | 1 | from material (base 25) | per class | 25 (armorMatThaumium) | ctor (thaumium, 2, 0..3) |
| Fortress helm/chest/legs | ItemFortressArmor | 1 | from material (base 40) | rare | 25 (armorMatThaumiumFortress) | ctor (fortress, 4, 0..2) |
| Void helm/chest/legs/boots | ItemVoidArmor | 1 | from material (base 10) | uncommon | 10 (armorMatVoid) | ctor (void, 2, 0..3) |
| Void robe helm/chest/legs | ItemVoidRobeArmor | 1 | from material (base 10) | epic | 10 (armorMatVoid) | ctor (void, 4, 0..2) |
| Robe chest/legs/boots | ItemRobeArmor | 1 | from material | uncommon | 25 (armorMatSpecial) | ctor (special, 1, 1), (special, 2, 2), (special, 1, 3) |
| Cultist robe helm/chest/legs | ItemCultistRobeArmor | 1 | from material | per class | per material | not read in ConfigItems |
| Cultist boots | ItemCultistBoots | 1 | from material | uncommon | per material | repair with iron ingot |
| Hover girdle (itemGirdleHover) | ItemGirdleHover | 1 | 0 (canRepair false) | rare | n/a | belt bauble, enchant glint |
| Vis amulet (itemAmuletVis) | ItemAmuletVis | 1 | 0 (canRepair false) | uncommon (meta 0), rare (meta 1) | n/a | amulet bauble, enchant glint |
| Baubles blanks (itemBaubleBlanks) | ItemBaubleBlanks | 1 | 0 (canRepair false) | per meta | n/a | meta 0 amulet, 1 ring, 2 belt, 3-8 primal ring/amulet blanks |
| Loot bag (ItemLootBag) | ItemLootBag | 16 | 0 | common (meta 0), uncommon (1), rare (2) | n/a | enchant glint |
| Resonator (itemResonator) | ItemResonator | 1 | 0 | uncommon | n/a | no enchant glint |
| Sanity checker (itemSanityChecker) | ItemSanityChecker | 1 | 0 | uncommon | n/a | no enchant glint |
| Triple meat treat (itemTripleMeatTreat) | ItemTripleMeatTreat | food default 64 | n/a | default | n/a | always-edible food, see section 6 |
| Zombie brain (itemZombieBrain) | ItemZombieBrain | food default 64 | n/a | default | n/a | see section 6 |
| Edible nuggets (chicken, beef, pork, fish) | ItemNuggetEdible | food default 64 | n/a | default | n/a | see section 6 |

Enchantability for armour is the material's fifth value from partI1 section 2. Items with no getRarity override are common.

Unverified: exact durability of cultist armour and thaumium armour (from material base, not on the class); cultist robe enchantability (ConfigItems line not read); whether rarity overrides exist on items not read.

## 2. Armour sets

Armour points come from armour material points (partI1 section 2): specials 1,3,2,1; thaumium 2,6,5,2; fortress 3,7,6,3; void 3,7,6,3; void fortress 4,8,7,4. Fortress and void robe use the specific ISpecialArmor formula below.

Traveller boots (ItemBootsTraveller, durability 350, rare, runic charge 0). On the ground with walk input it moves at 0.055 per tick (divided by 4 in water) and sets the step height to 1.0 on the client; the old step height is stored per player and restored later. In air it limits air speed to 0.03 while hovering, 0.05 otherwise. Each tick it reduces fall distance by 0.25.

Void armour (ItemVoidArmor, uncommon, runic charge 0, warp 1 per piece). Repair item: raw void resource (itemResource meta 16). Every 20 ticks while worn and damaged, the piece repairs itself by 1 point (damage -1). It is the only self-repairing piece in this part. Texture: void_1 for helm, chest and boots, void_2 for legs.

Void robe (ItemVoidRobeArmor, epic, runic charge 0): vis discount 5 percent for every aspect. Warp 2 per piece. Shows nodes and ingame popups only on the helmet (slot 0). Same 20-tick self-repair as void armour. Repair with raw void. Absorb (ISpecialArmor): priority 0, ratio armour points divided by 25; priority 1 with ratio points divided by 35 for one damage class; ratio 0 for the one class that bypasses it. Armour display equals the material points. Damage applied to the piece on hit except for the one excluded source.

Fortress armour (ItemFortressArmor, rare, runic charge 0, ISpecialArmor): absorb ratio is armour points divided by 25 (normal), 35 (one class), 20 (fire or thorns class), with priority 1 for the special classes and ratio 0 for the bypass class. Set multiplier starts at 0.875 and adds 0.125 for each other fortress piece in slots 1 to 3, plus 0.05 if that piece has the mask flag. Result: ratio times the set multiplier. Damage applied to the piece on hit except for the one excluded source. Tooltip shows the goggles flag and the mask name (key item.HelmetFortress.mask.N). Repair with thaumium ingot (itemResource meta 2).

Goggles (ItemGoggles, rare, durability 350, runic charge 0): vis discount 5 percent for all aspects. Shows nodes and ingame popups always. Repair with leather. Texture goggles.png.

Hover harness (ItemHoverHarness, epic, durability 400, runic charge 0): vis discount 5 percent for Aer, 2 percent for other aspects. Repair with leather. Opens harness GUI id 17 on right click. Tooltip shows jar contents and both discount lines. Flight details in section 3.

Robe armour (ItemRobeArmor, uncommon, runic charge 0): vis discount 1 percent on boots, 2 percent on chest and legs. Repair with cloth (itemResource meta 7). Colour dyeable through NBT display color (default 6961280, a dark purple-grey). Right click on an empty cauldron-style block (meta above zero) empties the colour.

Cultist boots (uncommon, runic charge 0): vis discount 1 percent for every aspect, warp 1, repair with iron ingot.

Cultist robe, cultist plate and cultist leader armour: repair with iron ingot, runic charge 0, cultist robe adds vis discount and warp 1 (details of its numbers not read).

Set bonus and masks: the fortress mask and goggles flags listed above are the only set-bonus data read here. Unverified: any other set bonus in EventHandlerEntity.

## 3. Hover harness, girdle and vis amulet

Hover flight (class Hover, EFFICIENCY 360):
- Toggle needs fuel. Fuel is the Energy amount of the jar in the harness NBT "jar" (an ItemJarFilled holding Aspect.ENERGY). With no fuel and not hovering nothing happens. Toggle flips the per-player hover flag, plays thaumcraft:hhon (on) or thaumcraft:hhoff (off) at volume 0.33 pitch 1.0, and sends a fly packet to the server.
- Per tick: while hovering, the player's flying flag is set and the hover state is saved in the harness NBT "hover". Fall distance is reset to 0 each tick on the server; off hover fall distance is multiplied by 0.75 each tick.
- Fuel burn (expendCharge): the NBT "charge" short counts up by 1 per tick while hovering. Multiplier 1.0, or 0.8 with the hover girdle in belt slot 3 (25 percent longer per unit of energy). When the counter reaches 360 times the multiplier it resets, takes one energy from the jar, and writes the jar back. At 0 energy hover stops.
- Speed on the client: horizontal motion is multiplied by mod = 0.7 + 0.075 times the harness haste level, plus 0.21 with the hover girdle, capped at 1.0. Ambient sound thaumcraft:jacobs every 1200 ms at volume 0.05.
- Harness GUI: id 17, ContainerHoverHarness with a one-slot InventoryHoverHarness that accepts only ItemJarFilled. Slot x/y and GUI size not read yet.

Hover girdle (ItemGirdleHover, belt bauble, stack 1, not damageable, rare, runic charge 0): reduces fall distance by 0.33 per tick while worn. Its hover effects are listed above.

Vis amulet (ItemAmuletVis, amulet bauble, stack 1, not damageable): meta 0 lesser (uncommon), meta 1 full (rare). Every 5 ticks while worn:
- Holding a casting wand: moves up to 5 vis per aspect from the amulet into the wand, limited by the wand's room and the amulet's stored amount.
- Within squared distance 26 (about 5.1 blocks) of a registered vis relay for that player: draws up to 5 vis per aspect from the relay per 5 ticks and triggers the relay's consume effect.
Capacity (getMaxVis) and recharge numbers per tier not read yet. Unverified.

## 4. Runic shielding

Config values (class Config, category Runic_Shielding): shieldRecharge 2000 ticks, shieldWait 80 ticks, shieldCost 50 vis. These are the only numbers read so far.
Runic charge is the sum of getRunicCharge from worn IRunicArmor pieces. Every runic item returns 0 except ItemRunic (base charge set by its constructor argument; ItemRunic has a charge field) and the runic bauble family (ItemAmuletRunic, ItemRingRunic, ItemGirdleRunic, which extend ItemRunic). Armour points per item and per augment, vis per point, the hit-absorption code, emergency pieces, and sounds are not read yet (they live in EventHandlerEntity and the runic matrix/shield renderers). Unverified.

## 5. Enchantments haste and repair

- Haste (EnchantmentHaste, class enchHaste): armour type enchantment (EnumEnchantmentType.armor). Max level 3. Applies to boots (armour slot 3), any hover harness, and books. Enchant cost at level n: min 15 + (n-1)*9, max min+50. Haste level feeds the hover speed multiplier: 0.7 + 0.075 * level (section 3).
- Repair (EnchantmentRepair, class enchRepair): applies to any item that is damageable and implements IRepairable, plus books. Max level 2. Enchant cost at level n: min 20 + (n-1)*10, max min+50. It is incompatible with Mending (vanilla repair enchantment).
Effect per level for repair (the self-repair amount per tick) is not read yet. Unverified.

## 6. Food and relics

- Triple meat treat (ItemTripleMeatTreat): food with 6 hunger and 0.8 saturation, always edible; gives Regeneration (potion id regeneration) for 5 seconds at level 0 with 0.66 chance.
- Zombie brain (ItemZombieBrain): food with 4 hunger and 0.2 saturation, always edible; gives Hunger (potion id hunger) for 30 seconds at level 0 with 0.8 chance. On eat (server side, player only): 10 percent chance to add 1 sticky warp, otherwise add 1 to 3 warp (uniform random).
- Edible nuggets (ItemNuggetEdible, chicken, beef, pork, fish): food with 1 hunger and 0.3 saturation, eat time 10 ticks, not wolf food.
- Resonator (ItemResonator): right click on an essentia tile (IEssentiaTransport) reports its stored amount and type on the face hit, and its suction amount and type (or "none" text key tc.resonator3). Sound thaumcraft:alembicknock volume 0.5 pitch 1.9 to 2.0. Not damageable, stack 1, uncommon. Does nothing on non-essentia blocks.
- Sanity checker (ItemSanityChecker): no right-click or tick behaviour in its class (only the icon and rarity). Its effect is in the client HUD code (renderSanityHud) not read yet.
- Loot bag (ItemLootBag): right click on use consumes one bag and drops 8 to 12 random loot items (q = 8 + random 0..4) generated for the bag's meta tier, plus coins sound thaumcraft:coins at volume 0.75. Stack 16.
- Thaumometer (ItemThaumometer): not read in this part (renderer and scan code). Unverified.

## Oddities and bugs

- Void armour and void robe self-repair (damage -1 per 20 ticks) while worn, so a damaged piece never breaks; the port should keep it.
- Hover states and charge timers are static maps keyed by player id and are never cleared on logout; a stale hover flag can persist until the next toggle.
- Traveller boots store the old step height on the entity event handler keyed by player id; a dead player entry can leak.
- Vis amulet relay range uses squared distance 26 (about 5.1 blocks); keep the squared check.
- Hover harness tooltip prints the vis discount twice; the second line is labelled with the Aer text.
- Robe dye reset on a block with meta above zero uses the bed-like cauldron meta; the port should use the same meta check on its own cauldron-equivalent block.

# Blood Magic 1.3.3-17 (1.7.10): crafting recipes, smelting, fuel, loot, bindings, compression

Source: `WayofTime.alchemicalWizardry.AlchemicalWizardry` `preInit` (529-598), `load` (601-2354, read in full), `postInit` (2357-2457), `initBindingRecipes` (3031-3039), `initCompressionHandlers` (3177-3183); `DemonVillageLootRegistry#init`; `AlchemicalWizardryFuelHandler#getBurnTime`; `ShapedBloodOrbRecipe`, `ShapelessBloodOrbRecipe`; `BaseCompressionHandler`, `AdvancedCompressionHandler`. Machine-readable copy: `recipes.json` (same folder).

Not in this slice (other agents): altar recipes (`AltarRecipeRegistry` in `initAltarRecipes`), alchemy chemistry (`AlchemyRecipeRegistry` in `load` lines 1201-1433, 1965-1970, 2241-2347 and `initAlchemyPotionRecipes`), summoning (`SummoningRegistry`), rituals (`initRituals`), reagents.

## Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks)
69 entries in `recipes.json` with type `shaped`. Ingredients are exact (`ItemStack`), with the meta given (`:32767` = any meta). Notable: the transcendent orb in the stability glyph and the two enchantment glyphs is a plain ItemStack, so only meta 0 of the transcendent orb matches. Lava sigil (`lava_crystal` exact), the three routing focus outputs, the spell cables and cores, the teleposer, arcane pedestal and plinth, the incense crucible, alchemic calcinator, crystal belljar, alchemy relay, ritual dismantler, and the attuned router/segmenter/cleanser are plain.

## Crafting table: orb-aware shaped (ShapedBloodOrbRecipe)
48 entries, type `orb_shaped`. Cells marked `orb>=N` take any blood orb whose level is at least N.

Match (`ShapedBloodOrbRecipe#func_77569_a`, `checkMatch`):
- The 3x3 grid is tried at each offset (x, y in 0..3-size), and also mirrored (left-right) unless `setMirrored(false)`; the recipe is found anywhere in the grid.
- Orb cell (`target` is an Integer N): the grid cell must hold an `IBloodOrb` with `getOrbLevel() >= N`. A higher-tier orb works. An orb cell does not care about the orb's NBT or charge.
- Item cell (ItemStack): `OreDictionary.itemMatches(target, slot, false)`.
- Empty cell: the grid cell must be empty.
- The orb's level: weak 1, apprentice 2, magician 3, master 4, archmage 5, transcendent 6 (set in each class's constructor; `EnergyBattery` sets 1, the subclasses override).

Orb recipes by required level: level 1 (weak): lava crystal, water sigil, blood rune 0, divination sigil, imperfect ritual stone; level 2 (apprentice): void sigil, air sigil, mining sigil, rune of sacrifice, rune of self-sacrifice, seer sigil, ritual stone (x4), growth sigil, spell table; level 3 (magician): blood rune 1 and 2, master ritual stone, elemental affinity sigil, holding sigil, armour forge, phantom bridge, magnetism sigil, blood lamp sigil, all magician cores; level 4 (master): blood rune 3 (cell `orb>=1` also), blood rune 4, haste, whirlwind, suppression, ender severance, compression sigil, power/cost/potency cores; level 5 (archmage): acceleration rune, energy bazooka, harvest sigil.

Orb consumption: the recipe classes do not override the remaining-items step, and the port's grid returns the orb through Forge's container-item path only if the orb class supplies one. `EnergyBattery` has `getContainerItem` (line 158) and `hasContainerItem` (162), bodies not read. So whether the orb stays in the grid is not confirmed from these classes; it is marked not read.

## Crafting table: shapeless
- Plain shapeless (10): ender shard (weak blood shard + ender pearl -> 8 ender shard), large bloodstone brick (weak blood shard + stone -> 32), alchemy flask (flask + glass bottle + redstone + glowstone dust), reinforced and demonic teleposition focus, dye bone meal (fractured bone -> 5 dye:15), three skull variants (vanilla skull ids not resolved), and the mail order catalogue (CONDITIONAL on guideapi).
- Orb shapeless (1): `ShapelessBloodOrbRecipe`: master blood orb (level 4) + weak blood shard + imbued slate -> 5 weak blood shard. Matching: each `Integer` requirement must match a distinct grid stack with orb level >= N; every other grid stack must match a requirement; no extra items.

## Smelting
None. `GameRegistry.addSmelting` does not occur in `preInit`, `load` or `postInit`.

## Fuel (AlchemicalWizardryFuelHandler#getBurnTime)
- Lava crystal (`lava_crystal`) burns 200 ticks when `LavaCrystal#hasEnoughEssence(fuel)` is true (class not read).
- Otherwise it burns 0 and, if the stack has an `ownerName` NBT and the owner is online, the owner gets a potion effect (`Potion.field_76431_k`, 80 ticks; the potion is not named here).
- Every other item burns 0.

## Dungeon loot
ChestGenHooks (added in `load` 1602-1615, for `dungeonChest`): weights are config values not read (`<name>DungeonChance / 5`).
- standard binding agent, min 1 max 3.
- mundane and average and greater power catalyst; mundane, average and greater lengthening catalyst: min 1 max 1 each.
`DemonVillageLootRegistry#init` (called in `postInit`): tier 1 list gets the vanilla `dungeonChest` and `pyramidDesertyChest` items, plus life shard (baseItems 28) and soul shard (baseItems 29), each min 1 max 2 weight 5. `populateChest(tier)` is not read.

## Binding (BindingRegistry, `initBindingRecipes`)
- Always: diamond pickaxe -> bound pickaxe, diamond axe -> bound axe, diamond shovel -> bound shovel, diamond sword -> bound blade (energySword), apprentice blood orb -> energy blaster.
- One entry, names unresolved: `field_151174_bG` -> `field_151168_bH`.
- `UnbindingRegistry.addAllUnbindingRecipesFromBinding()` derives the reverse list (not read).
- CONDITIONAL on Thaumcraft (postInit): goggles (ItemApi `itemGoggles`) -> sanguine helmet; Thaumcraft thaumium chestplate, leggings, boots -> sanguine robe, pants, boots (only if the input is non-null).

## Block compression (CompressionRegistry, initCompressionHandlers)
- BaseCompressionHandler: 4 glowstone dust -> 1 glowstone block, leftover 64.
- BaseCompressionHandler: 4 `minecraft:snowball` -> 1 `minecraft:snow_block`, leftover 8.
- AdvancedCompressionHandler: for any stack with a 2x2 (4 items) or 3x3 (9 items) storage-block recipe from `StorageBlockCraftingManager#addStorageBlockRecipes` (not read), compress if the inventory holds needed + threshold leftover; the item threshold for cobblestone is 64 (`registerItemThreshold`). Default thresholds for other items are not read.
- The sigil of compression (`SigilPackRat`, `itemCompressionSigil`) is the consumer that calls `CompressionRegistry#compressInventory`; its class is not read.

## Vanilla names
See `vanilla_names` in `recipes.json`. Resolved (sure): diamond, obsidian, glass, iron ingot, gold ingot, stone, lava bucket, water bucket, bucket, glowstone, glowstone dust, redstone, iron block, magma cream, string, furnace, sugar, feather, ghast tear, iron pickaxe, iron axe, iron shovel, sapling, sugar cane, gold nugget, gunpowder, cobblestone, wool, log, bone, diamond block, ender pearl, ender eye, book, paper, blaze powder, blaze rod, emerald, stick, quartz, sand, dirt, coal block, glass bottle, potion, coal, packed ice, ice, TNT, skull.
Also resolved for the altar table (`altar.md`): `field_151045_i` diamond, `field_151166_bC` emerald, `field_150340_R` gold block, `field_150402_ci` coal block, `field_151079_bi` ender pearl, `field_150343_Z` obsidian, `field_151133_ar` bucket, `field_150426_aN` glowstone, `field_151064_bs` magma cream, `field_151073_bk` ghast tear, `field_151069_bo` glass bottle, `field_151068_bn` potion, `field_150348_b` stone, `field_151008_G` feather, `field_151044_h` coal.
Left as field names (not sure): `field_151145_ak`, `field_151027_R`, `field_151032_g`, `field_151031_f`, `field_151075_bm`, `field_151116_aA`, `field_151078_bh`, `field_151106_aX`, `field_151013_M`, `field_150322_A`, `field_150376_bx`, `field_150429_aA`, `field_150478_aa`, `field_150331_J`, `field_150462_ai`, `field_150333_U`, `field_150425_aM`, `field_151126_ay`, `field_151174_bG`, `field_151168_bH`, `field_151144_bL` (beyond the skull meta), `field_150335_W`.

## Not read
- Bodies of `LavaCrystal#hasEnoughEssence`, `EnergyBattery#getContainerItem/hasContainerItem`, `StorageBlockCraftingManager`, `ArmourForge.initializeRecipes`, `ItemIncense.registerIncenseRecipes`, `TEPlinth.initialize`, `DemonVillageLootRegistry#populateChest`, the config chance fields, and the event hook that would return an orb.

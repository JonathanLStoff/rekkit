### Tools, bows, rods, shears, armour: behaviour and recipe shapes

Source: `assets/decompiled/CoFHCore-[1.7.10]3.1.4-329` (`cofh/core/item/tool/*`, `cofh/core/item/ItemArmorAdv`, `cofh/core/item/ItemBucket`, `cofh/lib/util/helpers/ItemHelper`), `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118` (`Equipment`, `TFProps`). Vanilla base-class values not in either decompile are marked NOT READ.

Note: Thermal Foundation 1.2.6 registers no hammer. `ItemHammerAdv` exists only in CoFHCore and is not used by any TF item.

#### Sickle (`ItemSickleAdv`, per metal and per vanilla set)

- Constructor: tool class `sickle`; four effective materials and two effective blocks (vanilla fields `field_150321_G`, `field_150395_bd`; names NOT READ). Radius 3 (default; `Equipment.createTools` never calls `setRadius`).
- Trigger: `onBlockStartBreak`, the start of a break on any block.
- Target not harvestable (`canHarvestBlock`: speed above 1 only if the block's material or block is in the effective sets): no break, 1 durability lost (not in creative), break cancelled.
- Harvestable: break-effect event at the block, then every block in a 7x7 square at the same Y (x and z within ±3, the centre included). Each one goes through `ItemToolAdv#harvestBlock`.
- `harvestBlock` skips air. It needs the block's harvest tool in the tool's classes or `canHarvestBlock`, then `ForgeHooks.canHarvestBlock` (harvest level, NOT READ in detail). Players fire a break event; a cancelled event skips that block. Creative removes without drops; survival drops as `removedByPlayer(harvest=true)` and drops the block's XP.
- Durability: 1 per click if any block broke (not per block); creative exempt.
- No hardness ratio on the sickle.

#### Hammer (`ItemHammerAdv`, CoFHCore only, unused by TF)

- Constructor: tool classes `pickaxe` and `hammer`; effective blocks = vanilla pickaxe set; seven effective materials (names NOT READ).
- Trigger: `onBlockStartBreak`. Target not harvestable: 1 durability lost, no break. Otherwise centre strength via `ForgeHooks.blockStrength`; a zero strength does nothing and returns true with no durability.
- Area: the 3x3 square in the plane perpendicular to the clicked face, centred on the block. Up/down faces: x and z ±1 at the block's Y. North/south: x and y ±1 at the block's Z. East/west: y and z ±1 at the block's X.
- Each neighbour breaks only if its strength is above 0 and `centre / neighbour <= 10` (neighbour at least a tenth of the centre's hardness). Each goes through `harvestBlock`.
- Durability: 1 per click if any block broke (survival).

#### Bow (`ItemBowAdv`, per metal and vanilla set)

- Draw time: vanilla `ItemBow` max use duration, NOT READ (not overridden in CoFHCore).
- Power: `t` = ticks drawn; `p = t / 20`; `v = (p^2 + 2p) / 3`, capped at 1. Below 0.1: no arrow fired.
- Arrow speed: `v * arrowSpeedMultiplier`. Equipment sets 2.0 for every metal.
- Arrow damage: vanilla arrow base damage (NOT READ) times `arrowDamageMultiplier`, which Equipment sets to `1 + D / 8` (D = attack damage). Full draw (`v == 1`) sets the critical flag.
- Per-metal arrow damage: Copper 1.09375; Tin 1.125; Silver 1.1875; Lead 1.125; Nickel 1.3125; Electrum 1.0625; Invar 1.375; Bronze 1.25; Platinum 1.5.
- Enchants: Power adds `0.5 * level + 0.5`; Punch sets knockback; Flame sets fire for 100 ticks; Multishot (CoFH enchant) fires extra arrows at speed `1.5 * v * speed` with inaccuracy 3.0.
- No arrow in inventory and no Infinity and not creative: nothing happens. Otherwise one arrow is consumed (none with Infinity or creative).
- Durability: 1 per shot (not creative).
- Vanilla set arrow damage: the items.md figures (stone 1.0, iron 2.0, diamond 3.0, gold 0.0 as attack damage) are unverified; `VanillaEquipment` values NOT READ in this pass.

#### Fishing rod (`ItemFishingRodAdv`)

- Right-click with a hook out: retract. Durability cost = the hook's return value (NOT READ, `EntityCoFHFishHook`).
- Right-click with no hook: cast a hook with the rod's luck and speed modifiers, sound `random.bow` at pitch `0.4 / (rand * 0.4 + 0.8)`, volume 0.5.
- Luck = `harvest / 2` (integer). Speed = `(int)(attack speed / 5)`. Set in `Equipment` lines 124-125 and 208 (`setLuckModifier`, `setSpeedModifier`).

| Metal | Harvest | Luck | Speed value | Speed |
|---|---|---|---|---|
| Copper | 1 | 0 | 4.0 | 0 |
| Tin | 1 | 0 | 4.5 | 0 |
| Silver | 2 | 1 | 6.0 | 1 |
| Lead | 1 | 0 | 5.0 | 1 |
| Nickel | 2 | 1 | 6.5 | 1 |
| Electrum | 0 | 0 | 14.0 | 2 |
| Invar | 2 | 1 | 7.0 | 1 |
| Bronze | 2 | 1 | 6.0 | 1 |
| Platinum | 4 | 2 | 9.0 | 1 |

Vanilla-set rods (stone, diamond, gold, wood): values NOT READ.

#### Shears (`ItemShearsAdv`)

- Adds repair, creative visibility and the repair check only. Breaking and shearing are vanilla `ItemShears` (NOT READ). Durability: vanilla (NOT READ).
- Iron shears: TF registers none; uses vanilla `Items.shears`.

#### Repair

- Every TF tool and armour piece uses `setRepairIngot("ingot<Metal>")` (ore-dict name). The repair check is `func_82789_a` on the item classes, body NOT READ.

#### Armour (`ItemArmorAdv`)

- Two texture layers (`<Metal>_1.png`, `_2.png`), a repair ingot, and an attribute multimap (`putAttribute`).
- Lead: `generic.knockbackResistance` +0.25 (add) and `generic.movementSpeed` -0.15 (multiply total) on each piece.
- Platinum: as items.md (knockback +0.2 helmet, +0.25 chest, +0.25 legs, +0.2 boots; movement -0.08); not re-checked in this pass.
- Armour durability and defence: vanilla formulas from the material (NOT READ in this decompile; items.md factors stand).

#### Disabled equipment

- `enableTools[i] = config(Equipment.<Metal>.Tools.<name>, default true) & !TFProps.disableAllTools`; armour likewise with `disableAllArmor`.
- Items are always registered. The recipe is added only when enabled (`postInitv`, lines 261+).
- Creative visibility: `enabled | showDisabledEquipment`.
- Behaviour of a disabled item found in the world: NOT READ.

#### TFProps defaults (read)

- `disableAllTools` false; `disableAllArmor` false; `showDisabledEquipment` **true** (items.md said false: corrected); `dustPyrotheumFuel` 24000; `dropSulfurFireImmune` true; `iconBlazePowder` true; `renderStarfieldCage` false.

#### Recipe shapes (CoFHCore `ItemHelper`)

- Gear, 2-argument form `addGearRecipe(out, ingotOre)`: `" X "`, `"XIX"`, `" X "`; X = `ingot<Metal>` ore name, I = `ingotIron` ore name. The overload each TF gear uses: NOT READ (items.md assumes 2-argument).
- Two-way storage, `addTwoWayStorageRecipe(outBlock, ingotOre, outIngot, nuggetOre)` (shapeless):
  - 9 ingots to 1 block; 1 block to 9 ingots.
  - 9 nuggets to 1 ingot; 1 ingot to 9 nuggets.
  - Which overload TF calls for nuggets: NOT READ.
- Ore-dict variants (`String` argument) accept any ore-dict entry: `addStorageRecipe(out, String)`, `addReverseStorageRecipe(out, String)`, `addTwoWayStorageRecipe(out, String, out2, String)`, `addGearRecipe(out, String, *)`. `ItemStack`-only variants accept exact items only.
- Tool shapes: as items.md (sword, shovel, pickaxe, axe, hoe, shears, fishing rod, sickle, bow, helmet, chest, legs, boots). Ore-dict used for `I`, `S` as `stickWood`, `#` string.

#### Unnamed recipe fields

- Lexicon book: `Items` field `field_151122_aG` (SRG). Its MCP name NOT READ.
- Petrotheum dust (output 2): the four inputs are one vanilla item `field_151119_aD` (name NOT READ), obsidian dust, redstone, and basalz dust. The petrotheum dust is the output, not an input.

#### Rustpansion parity (thermal_rustpansion/hooks/src)

- Metal bow arrow damage `1 + D/8`: `glue/bows.rs:METALS` (table), `glue/bows.rs:joined` (applies base damage). Share as: CoFH bow damage multiplier.
- Vanilla arrow base (2.0 as const): `glue/bows.rs:ARROW_DAMAGE`. Shareable with the bow.
- Metal shears loot (vanilla loot from metal shears): `glue/bows.rs:sheared`. Vanilla shears id: `glue/bows.rs:VANILLA_SHEARS`.
- Shears ability gate: `glue/bows.rs:Acts::can_perform_action`.
- Sickle 7x7 harvest, hammer 3x3 harvest, fishing rod luck and speed, bow draw, multishot, Power/Punch/Flame: NOT PRESENT in `thermal_rustpansion/hooks/src` (its bows.rs header says metal shears and rods do vanilla's). Builder must implement in `crates/rekkit_hooks` or the mod.
- Armour knockback and movement weight (lead, platinum): NOT PRESENT (no match in grep).

#### Settled from source (tf-gaps-105)

- Vanilla-set tools use the vanilla tool materials (vanilla values, not in the decompile): Wood durability 59, harvest 0, efficiency 2.0, damage 0, enchantability 15; Stone 131, 1, 4.0, 1, 5; Iron 250, 2, 6.0, 2, 14; Diamond 1561, 3, 8.0, 3, 10; Gold 32, 0, 12.0, 0, 22 (vanilla).
- Vanilla-set bow arrow damage multiplier `1 + damage/8`: Wood 1.0, Stone 1.125, Iron 1.25, Diamond 1.375, Gold 1.0. Arrow speed stays at the enum default 1.0 for vanilla sets (not 2.0 as metals).
- Vanilla-set rods: Wood uses the vanilla rod (no TF rod). Stone, Iron, Diamond, Gold get a TF rod: Stone luck 0 speed 0; Iron luck 1 speed 1; Diamond luck 1 speed 1; Gold luck 0 speed 2 (luck = harvest/2, speed = efficiency/5).
- Vanilla-set shears: Wood, Stone, Diamond, Gold get the TF shears; Iron uses the vanilla shears. Bows: Wood uses the vanilla bow; the others get the TF bow. Sickle: all five get the TF sickle with the vanilla tool material.
- Vanilla-set ore names: Wood `plankWood`, Stone `cobblestone`, Iron `ingotIron`, Diamond `gemDiamond`, Gold `ingotGold` (repair ingot).
- Armour durability: not in the decompile, vanilla formulas (unchanged).
- Sickle attack damage and durability per material: sickle uses the material durability (vanilla); its attack damage base class is not read.

#### Open questions (defaults chosen)

- Equipment.postInitv calls for gear overloads and vanilla-set numbers: NOT READ; default: items.md figures.
- The Lexicon book and petrotheum vanilla item names: NOT READ; identify with the mapping before coding.
- Hammer is not an item in TF 1.2.6: default: do not port it as an item; keep the class-level rule for reference only.

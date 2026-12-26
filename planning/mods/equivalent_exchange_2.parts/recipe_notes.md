# Equivalent Rust 2 (1.2.5): recipe helpers, klein merge, repair, bag names, yr.ba

Sources: ee/EEMaps.java (helpers 136-153, 973-1028, 1313-1385), ee/EEMergeLib.java, ee/EEBase.java (setupCraftHook 927-948), ee/ItemKleinStar.java, ee/ItemEECharged.java, ee/ItemAlchemyBag.java, ee/EEItem.java. Names from letters.json; `Class#method` and line ranges after each group.

## EEMaps helpers
- `coval(i,j)` = `new aan(EEItem.covalenceDust, i, j)` (EEMaps#coval 1349-1351). Meta 0 = low, 1 = medium, 2 = high.
- `lcov()` = coval(1,0); `mcov()` = coval(1,1); `hcov()` = coval(1,2) (EEMaps#lcov/mcov/hcov 1353-1363). Each is 1 dust.
- `pstone()` = `new aan(EEItem.philStone, 1, -1)`: 1 philosopher's stone with damage -1 (EEMaps#pstone 1365-1367). -1 is the value the code uses for "any damage" in these recipes (the ModLoader match rule is not in the decompile).
- `addKleinForMerge(yr item)` -> `EEMergeLib.addMergeOnCraft(item)` -> `mergeOnCraft.add(item.bQ)` (EEMaps#addKleinForMerge 1369-1371; EEMergeLib#addMergeOnCraft 9-11). Called for kleinStar1..6 at EEMaps 1296-1306 (names Klein Star Ein, Zwei, Drei, Vier, Sphere, Omega: EEItem 211-216).
- `addRingDestroy(yr item)` -> `EEMergeLib.addDestroyOnCraft(item)` -> `destroyOnCraft.add(item.bQ)` (EEMaps#addRingDestroy 1373-1375; EEMergeLib#addDestroyOnCraft 13-15). Callers: none in the decompile (the only hit is the definition), so destroyOnCraft stays empty.
- `multiStack(stack, i)`: returns `Object[i]`, every slot the same stack reference (no copies) (EEMaps#multiStack 1377-1385).
- `cobble(i)` = `new aan(pb.w, i)` (1313-1315); `iing(i)` = yr.o (1317-1319); `diamond(i)` = yr.n (1321-1323); `redstone(i)` = yr.aC (1325-1327); `coal(i,j)` = `new aan(yr.m, i, j)` (1329-1331; j = 1 charcoal, 0 coal).

## Klein star merge in crafting
- Hook: EEBase#setupCraftHook 927-948, `onTakenFromCrafting(player, result, craftMatrix)`.
- If the result's id is in mergeOnCraft (the six klein stars): `tempCharge` = sum of `getKleinPoints` over every craft-matrix slot whose item is an ItemKleinStar with points > 0 (EEBase 930-937). The result's points = `tempCharge` (ItemKleinStar#setKleinPoints 80-82: NBT int "points"). No cap in this path, and the matrix is not cleared.
- Stars are not "charge": the value is the klein points NBT int, not the damage.

## Ring destroy in crafting
- EEBase 940-944: only when the result id is in destroyOnCraft AND equals `EEItem.arcaneRing` id: clears every craft-matrix slot (`craftMatrix.a(i, null)`). Since destroyOnCraft is empty (no addRingDestroy caller), this never fires.

## Do ingredients stay in the grid? Does the result carry charge or damage?
- Container items: the EE decompile has no `ContainerItem` or `hasContainerItem` text (find returned no lines). So no EE item (the philosopher's stone, klein stars, tools) is registered to stay in the grid. Consumption is the vanilla 1.2.5 one-per-craft rule; that code is not in the decompile (NOT READ).
- Results of the EEMaps recipes are the stacks as written in the recipe (a new stack); no code copies a charged input into them, apart from the two cases below.
- Klein merge: the result gets the summed klein points (see above); its damage is not changed by the hook.
- Repair: the result is `in.k()` (a copy of the tool stack) with `b(0)` applied, i.e. damage 0 (EEMaps#AddRepairRecipe 136-153). `b(int)` is read as set-damage (same use as ItemEECharged#resetCharge 293-301, `itemstack.b(0)`); `k()` is read as copy. Whether `k()` copies the NBT is NOT READ, so the charge NBT (ItemEECharged chargeLevel, 281-283) is carried only if `k()` copies it. The repaired tools are vanilla tools (no charge), so this does not matter for them.
- The philosopher's stone's charge is NBT chargeLevel (ItemEECharged#chargeLevel 281-283), not damage. A recipe that uses the stone as an ingredient neither copies nor reads its charge.

## AddRepairRecipe and InitRepairRecipes
- `AddRepairRecipe(in, dusts)` (EEMaps 136-153): if `in` is not null: result = `in.k()` with damage 0; shapeless recipe with ingredients = the dust stacks, then `in` (the tool at damage -1, the wildcard used as written). Repair = n dust + 1 tool -> the tool at full durability.
- `InitRepairRecipes` (EEMaps 973-1028), in order. Dust counts (n of the dust listed):

Low covalence dust (lcov, meta 0):
| Tool (letter, id) | Dust |
|---|---|
| yr.W leather_chestplate | 8 |
| yr.Y leather_boots | 4 |
| yr.X leather_leggings | 7 |
| yr.V leather_helmet | 5 |
| yr.aR fishing_rod | 1 |
| yr.k bow | 3 |
| yr.s wooden_shovel | 1 |
| yr.r wooden_sword | 1 |
| yr.N wooden_hoe | 1 |
| yr.u wooden_axe | 1 |
| yr.t wooden_pickaxe | 1 |
| yr.aa chainmail_chestplate | 8 |
| yr.ac chainmail_boots | 4 |
| yr.ab chainmail_leggings | 7 |
| yr.Z chainmail_helmet | 5 |
| yr.w stone_shovel | 1 |
| yr.v stone_sword | 2 |
| yr.O stone_hoe | 2 |
| yr.y stone_axe | 3 |
| yr.x stone_pickaxe | 3 |

Medium covalence dust (mcov, meta 1):
| Tool | Dust |
|---|---|
| yr.ae iron_chestplate | 8 |
| yr.ag iron_boots | 4 |
| yr.af iron_leggings | 7 |
| yr.ad iron_helmet | 5 |
| yr.be shears | 1 |
| yr.i flint_and_steel | 1 |
| yr.f iron_shovel | 1 |
| yr.q iron_sword | 2 |
| yr.P iron_hoe | 2 |
| yr.h iron_axe | 3 |
| yr.g iron_pickaxe | 3 |
| yr.am golden_chestplate | 8 |
| yr.ao golden_boots | 4 |
| yr.an golden_leggings | 7 |
| yr.al golden_helmet | 5 |
| yr.H golden_shovel | 1 |
| yr.G golden_sword | 1 |
| yr.R golden_hoe | 1 |
| yr.J golden_axe | 1 |
| yr.I golden_pickaxe | 1 |

High covalence dust (hcov, meta 2):
| Tool | Dust |
|---|---|
| yr.ai diamond_chestplate | 8 |
| yr.ak diamond_boots | 4 |
| yr.aj diamond_leggings | 7 |
| yr.ah diamond_helmet | 5 |
| yr.A diamond_shovel | 1 |
| yr.z diamond_sword | 2 |
| yr.Q diamond_hoe | 2 |
| yr.C diamond_axe | 3 |
| yr.B diamond_pickaxe | 3 |

That is 49 repair recipes (20 low, 20 medium, 9 high). Dust counts per tool class: armour 8/4/7/5 (chest/boots/legs/helm), tools 1/2/3 by tier.

- Covalence dust recipes (InitRepairRecipes 974-978), shapeless, each makes 40 dust:
  - low (meta 0): 8 cobblestone + 1 charcoal (coal meta 1)
  - medium (meta 1): 1 iron ingot + 1 redstone
  - high (meta 2): 1 diamond + 1 coal (meta 0)

- Addon repairs (only if the addon loads), EEAddonIC2 61-65: treetap 1 low; rubberBoots 1 low; bronzePickaxe 3 medium; bronzeAxe 3 medium; bronzeSword 2 medium. Lines after 65 of EEAddonIC2 are NOT READ.

## Alchemical bags: display names
- ItemAlchemyBag ctor 11-15: `super(i, 0)` (maxCharge 0), stack size 1, `setHasSubtypes(true)`.
- Names registered: EEItem 208 `ModLoader.addName(alchemyBag, "Alchemy Bag")`. That is the only name for the bag item; no per-colour names are registered (the 26 text hits for "Alchemy" in the decompile contain no colour name).
- So the 16 bags have no English names in the source. The display name in the port is the one chosen for the port (not from the original).

## yr.ba (red bed): resolved
- EEMaps 599: `addEMC(yr.ba.bQ, getEMC(pb.ab.bO) * 3 + getEMC(pb.x.bO * 3))`.
- `getEMC(pb.ab.bO)` = wool meta 0 (`getEMC(int)` = `getEMC(i, 0)`, EEMaps 317-327). Wool was set at EEMaps 596 (loop dmg 0..15): `getEMC(yr.K.bQ) * 4`. String = 12 (EEMaps 589), so wool meta 0 = 48. Nothing else writes pb.ab's EMC (EEMaps 879 `addMeta(pb.ab.bO, 15)` is a meta registration, not an addEMC call).
- `pb.x.bO * 3`: pb.x is oak planks; its block id is the vanilla 1.2.5 planks id, 5 (not in the decompile: NOT READ). So the key is 15.
- `getEMC(15)`: the table has no entry for key 15: there is no emc.json entry for iron ore (pb.H, the vanilla id 15), and no other key is 15 (EE item keys are item ids >= 256). A missing key reads 0 (EEMaps 321-327). Caveat: EE's own block ids come from config and were not checked against 15.
- Result: 48 * 3 + 0 = **144** (red bed, item id yr.ba). This resolves the "not computed" note in emc.json. If the planks id were not 5, the result changes by whatever is stored at planks id * 3.

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forestry map: storage, mail, food, pipes, plugin scope

## Description

Map mode for the named modules of Forestry, both versions (1.7.10-4.2.16.64 wins). Writes planning/mods/forestry.parts/map_NAME.md and map_NAME.features.json. NAME=goods

## Comments

### 2026-12-28T07:02:36Z · @spec-writer

[spec-writer] partial: Mapped forestry storage, mail, food, propolis pipe (OLD) and the compat plugin scope. Wrote map_goods.md and map_goods.features.json (5 blocks, 73 items, 8 features). Compat bodies for HarvestCraft, PlantMegaPack and MagicalCrops were only partly read; crate recipe helpers and most post/mailbox classes were not read.
Files: planning/mods/forestry.parts/map_goods.md, planning/mods/forestry.parts/map_goods.features.json
REGISTERED vs OUTLINED (in-scope registrations, NEW unless noted): blocks 5 registered (BlockRegistryMail 3 mail types, IC2 compat 2 engines) vs 5 outlined. Items: 23 registrations (ItemRegistryStorage 15, ItemRegistryMail 3, ItemRegistryFood 5) expand to 31 variants, outlined 31; compat crates 42 (Natura 36, IC2 6) plus base crate, outlined 43 of 43 in scope; crates from other modules not read. Backpacks: 14 registered (NEW), 14 outlined; OLD has 13 (no lepidopterist), none old-only. Recipes: 36 static recipes registered in NEW scope (storage 15, mail 20, food 1), outlined 36 (stamps grouped by 7); OLD 27 static, outlined in md summary; dynamic crate crating/uncrating recipes NOT counted (addCrating/addUncrating 391-400 not read). Old-only feature: propolis pipe (version 1.4.7). UNREAD: PluginHarvestCraft registerRecipes beyond line 100, PluginPlantMegaPack beyond 100, PluginMagicalCrops beyond 100 and its helpers, PluginBiomesOPlenty addFarmCrops/addFermenterRecipes/addSqueezerRecipes/addFlowers, PluginBuildCraft initLiquids, OLD PluginIC2 initFermentation and initLiquidContainers, PluginNatura helpers, PostRegistry, PostOffice, POBox, PostalCarrier, Letter, LetterProperties, TileMailbox, TileTrader, TileStampCollector, ItemLetter, ItemStamps, ItemCatalogue, BlockMail, EnumPostage, EnumStationState, EnumDeliveryState, BeverageEffect bodies, InfuserMixtureManager, PickupHandlerStorage and ResupplyHandler bodies, PipeItemsPropolis, ProxyPipes beyond lines 14-26. Vanilla Items fields (field_151008_G, field_151103_aS, field_151119_aD, field_151121_aF, field_151122_aG, field_151123_aH, field_151156_bN) are not identified. Secondary backpack colours not read. Beverage meta uses the enum ordinal (not verified in ItemBeverage). Features JSON 'java' for backpacks reads 'ItemBackpack tier T1' (tier, not meta). Partial: no fleet-tickets run.

### 2026-12-28T07:11:32Z · @spec-writer

[spec-writer] done: Finished map_goods: crates in JSON (79 added, 42 compat moved to feature compat_crates), crate process, backpack pickup/modes/resupply, mail postage and trade/stamp collector, food and infuser, all MCP names resolved.
Files: planning/mods/forestry.parts/map_goods.md, planning/mods/forestry.parts/map_goods.features.json
Map goods scope done. Crates: JSON items now 110 (79 new Forestry and vanilla crate entries from PluginCore 52, PluginApiculture 20, PluginArboriculture 7; the 42 IC2 and Natura crate entries removed and kept in the md table as feature compat_crates). Crate process: 9 items per crate, packing 3x3 with empty crate + 100 mB water + 5 ticks, unpacking 1 crate to 9 items, 5 ticks, no fluid (ItemCrated, PluginStorage addCrating/addUncrating). Backpacks: pickup order is top-up of partial player stacks, then player slots in order, LOCKED skipped; modes NORMAL/LOCKED/RECEIVE/RESUPPLY from meta, cycled by sneak right-click in air (RESUPPLY skipped when config off); resupply runs per world tick END for ContainerPlayer, RESUPPLY counter 3 to 40 then one item per backpack slot per tick; slots APIARIST 125, T2 45, T1 15. Mail: letters need postage 1 + attachments, paid by stamp value sum; lodging is immediate (no delivery interval in the Java read), unpaid letters are NOT_POSTPAID and stay with the sender; mailbox right-click dispatches; trade station per order takes 1 paper (2 with owner notice), offer slots 1-4, trade good slot 0, stamps = reply postage; stamp collector every 20 ticks takes 1 stamp into 27 buffer slots. Food: honeyed slice 8/0.6, honey pot 2/0.2 (drink), ambrosia 8/0.6 (drink, regeneration 40 ticks chance 1.0), mead short and curative 1/0.2, mead 10/0.1 (32-tick drink, always edible); beverage effects only from NBT: weakAlcoholic chance 0.2 confusion 500 ticks, weakAntidote 0.5 and strongAntidote 1.0 remove poison; infuser is reachable (shaped recipe) and getSeasoned appends matching mixture effects and sets meta. Names: all field_/func_ names replaced with minecraft ids (wool, string, feather, bone, clay_ball, book, nether_star, onItemRightClick). Not read: ContainerInfuser slot layout, PipeItemsPropolis body, TradeStation helpers, ItemStamps and ItemCatalogue bodies.

## Resolution

### 2026-12-28T07:11:32Z · @conductor

Finished map_goods: crates in JSON (79 added, 42 compat moved to feature compat_crates), crate process, backpack pickup/modes/resupply, mail postage and trade/stamp collector, food and infuser, all MC

# Thaumcraft 4.2.3.5 (1.7.10) spec, part I3: gaps left by I2, A3, A4, F2, J3

Sources are the decompiled tree under assets/decompiled/Thaumcraft-1.7.10-4.2.3.5 (Java read only through java_outline). Vanilla names come from target/fleet/slices/map1710 (Searge ids resolved there). Behaviour is written in plain words.

## 1. Runic shielding (EventHandlerRunic, Config Runic_Shielding, runic bauble and armour getters)

Scope: a per-player shield that absorbs incoming damage to a player. State lives in the handler per player id (not saved): charge, next recharge time, last charge sent, cooldown per (player, type), and one global recharge delay counter.

Charge sources (method getFinalCharge, per worn item that implements IRunicArmor):
- Base charge = getRunicCharge of the item. ItemRunic returns its constructor charge field. Baubles:
  - Ring of shielding (ItemRingRunic meta 0): 1.
  - Ring meta 1 (plain shielding ring): 5.
  - Ring meta 2 (charged) and meta 3 (revitalizing): 4 each.
  - Amulet of emergency shielding (ItemAmuletRunic meta 1): 7; amulet meta 0: 8.
  - Kinetic girdle (ItemGirdleRunic meta 1): 9; girdle meta 0: 10.
- Plus the NBT byte "RS.HARDEN" if present on the stack (augment hardening). Used by the augment recipe as hardening + 1 base.
- Armour pieces (IRunicArmor implementers) give their own ItemRunic charge; per-piece numbers are not in this part (unverified here; see I2 section 4).
- Helmet, boots, cultist and fortress pieces return 0 from getRunicCharge only where their class says so (fortress: 0).

Recharge and bookkeeping:
- Every 40 ticks (or when the dirty flag is set) the server rescans the 4 worn armour slots and the 4 bauble slots. Sum = max charge. Counts kept: [0] max, [1] charged rings, [2] kinetic girdles (meta 1), [3] healing rings (meta 3), [4] emergency amulets (meta 1).
- If max is 0 the player's entry is removed, charge set to 0 and a charge packet sent (PacketRunicCharge). If charge exceeds max after a rescan it is clamped to max and resent.
- Global rechargeDelay (one int for all players, not per player): each server tick it counts down by 1 while above 0. Recharge is skipped while it is above 0.
- Recharge tick (per player with info and charge below max, and the time has passed nextCycle): consumes vis from the inventory with WandManager.consumeVisFromInventory: Config shieldCost aer and shieldCost terra (default 50 each; unit is centi-vis, so 0.5 vis of each per shield point; minimum 0). Only if both are paid, charge goes up by 1 and nextCycle = now + interval.
- Interval in milliseconds (real time, not ticks): shieldRecharge (default 2000 ms, minimum 500) minus 500 ms per charged ring. Four charged rings make interval 0; with more it goes negative, so the shield recharges every tick. Port: convert to ticks (2000 ms = 40 ticks) and clamp the interval at 0 or above.
- The recharge check runs in the living-tick hook for players only; it does nothing on the client.

Absorption (LivingHurtEvent, victim is a player):
- Damage sources that skip the shield entirely: drown, wither, out-of-world and starve (vanilla DamageSource constants; the code tests them by identity).
- Attacker id sent in the visual packet: the attacking entity's id; fall gives -2, falling block gives -3, no attacker gives -1. The visual packet goes to players within 64 blocks.
- If charge > damage: charge = charge - damage (integer), damage becomes 0. Otherwise damage = damage - charge and charge = 0. Fractional damage passes through.
- Only when charge is 0 after the hit do the emergency effects fire, each with its own cooldown key "playerId:type" (checked against current time, in ms):
  - Kinetic girdle (count of meta 1 girdles > 0), cooldown 20000 ms: explosion at the player's centre height, power 1.5 + 0.5 per girdle, not flaming, not smoking. Whether the explosion damages the player is unverified.
  - Healing ring (count > 0), cooldown 20000 ms: Regeneration for 240 ticks, amplifier = the ring count (one ring gives level II, two give level III). Sound thaumcraft:runicShieldEffect, volume 1.0, pitch 1.0 at the player.
  - Emergency amulet (count > 0), cooldown 60000 ms: charge set to min(max, 8 per amulet). Sound thaumcraft:runicShieldCharge, volume 1.0, pitch 1.0 at the player. Marks the entry dirty.
- If charge is still 0 after those: rechargeDelay = shieldWait (default 80 ticks, minimum 0). Global, so one player's hit stalls every player.
- Charge is written back and sent (PacketRunicCharge with charge and max).
- Sound on a plain absorbed hit: thaumcraft:runicShieldEffect is not played on every hit by this handler; the hit packet (PacketFXShield, radius 64) is the visual.

Fortress armour masks (helmet NBT "mask", values 1 and 2; ItemFortressArmor):
- Attacker side: if the attacker is a player wearing the fortress helmet with mask 2, and random < damage/12, the attacker heals 1.0 health. Checked in the same hurt event.
- Victim side: if the victim player wears the fortress helmet with mask 1, and the attacker is a living entity, and random < damage/10, the attacker gets Wither (vanilla potion) for 80 ticks at amplifier 0.

Champion mobs (same hook, EntityMob with champion modifier, not runic): champion type 5 with absorption hearts above 0 raises a shield visual (radius 32) and plays thaumcraft:runicShieldEffect at volume 0.66 and pitch 1.1 plus a random 0.0-0.1 at the mob. Other champion types with type 2 modify damage through ChampionModifier.effect.

Ring-specific effects summary (no other effects found in livingTick or entityHurt):
- Charged ring: faster recharge (500 ms each).
- Kinetic girdle: explosion on depletion.
- Healing ring: regeneration on depletion.
- Emergency amulet: refill on depletion.
- Shield ring (meta 1) and the base ring (meta 0): charge only.

Oddities and bugs:
- rechargeDelay is global (see above). Recommendation: keep it per player in the port.
- Interval can go to 0 or below (four or more charged rings). Recommendation: clamp to 0 ticks and document that recharge is then one unit per tick, costing 1 vis point per tick.
- Real-time milliseconds in a tick-based game; recommendation: tick counters.
- Cooldowns are per player per type and are not saved; a relog resets them (unverified: saved state elsewhere is not read).
- Explosion attribution uses the player as the source entity; self-damage is unverified.

## 2. Vis amulet and Thaumometer (ItemAmuletVis, ItemThaumometer)

Vis amulet (bauble type AMULET, stack 1, not repairable, max damage 0, creative tab TC, runic charge 0):
- Meta 0 (lesser): capacity 2500 centi-vis (25 vis). Meta 1 (full): 25000 centi-vis (250 vis). Tooltip shows capacity divided by 100; meta 0 has the extra first tooltip line (item.ItemAmuletVis.text, aqua). Then each stored primal with its chat colour, name and amount /100 (two decimals max).
- Stores only the six primal aspects (addRealVis refuses any other aspect; the amount over capacity is returned as leftover). Each aspect stored as an int NBT tag named by the aspect tag, in centi-vis.
- Every 5 ticks while worn, on the server only:
  - Wand: if the player holds a casting wand, for each aspect the wand has room for (getAspectsWithRoom) and the amulet has, move min(5, wand room, amulet amount) from amulet to wand.
  - Relay: if a vis relay has registered this player (TileVisRelay.nearbyPlayers) and the player is within squared distance 26 (about 5.1 blocks) of it, for each aspect take up to min(5, capacity minus stored) from the relay with consumeVis and add it. Per aspect that moved more than 0, the relay plays its consume effect for that aspect. If the player is out of range the entry is removed.
- Amulet rarity and other numbers: see I2 section 3 (not repeated).

Thaumometer (ItemThaumometer, uncommon, stack 1 per I2 table, creative tab TC):
- Use: right-click starts use. Use duration 25 ticks, action type none (no bow/eat pose).
- Scan timing: a scan completes when the remaining use count is 5 or less, i.e. after 20 ticks of holding. Then the use is stopped and the scan is sent to the server (completeScan, PacketScannedToServer). Releasing early cancels the scan.
- Sound while scanning: thaumcraft:cameraticks, volume 0.2, pitch 0.45 plus a random 0.0-0.1, played every 2 ticks (count even). Played only on the client for the local player.
- Targets, in order:
  1. Living entity: EntityUtils.getPointedEntity with reach 10 blocks and border 0.5. Scan kind 2 (entity). Valid scan targets are checked with ScanManager for the "@" thaumometer tag. Rune particles: count = entity height times 15, 0.03 speed, at the entity's mid-height.
  2. Node (block tile implementing INode): scan kind 3, key "NODE" plus node id. Rune particles count 15 at the node top + 0.25.
  3. Block: raytrace with Item.getMovingObjectPositionFromPlayer (vanilla default reach, 5 blocks; not overridden here). The scan is the block's pick item (kind 1, item id and meta) or, if it has no pick item, its block id and meta. Rune particles 15 at the block top + 0.25.
  4. Anything else: each registered ThaumcraftApi scan event handler (scanPhenomena) in order; first non-null wins.
- Particles are client-side only (blockRunes). Rune colour random per call.
- Nothing is consumed by the thaumometer; completion writes research progress through the scan.

Oddities and bugs:
- Amulet capacity is shown divided by 100 in the tooltip (25 and 250). Port should show the same units.
- Relay and wand transfers are per 5 ticks, so a full amulet empties to a wand in 500 ticks at 5 units per aspect per step (100 ticks per 100 units, or fewer with several aspects: all aspects move in the same step).
- Thaumometer block reach: vanilla default assumed (5 blocks). Unverified against the item's own reach override (none found in this class).

## 3. Bath salts, sanity soap, purifying fluid, warp ward (ItemBathSalts, ItemSanitySoap, TileSpa, BlockFluidPure, PotionWarpWard, EventHandlerEntity)

Bath salts (ItemBathSalts, plain item, creative tab TC, not on any warp path):
- Its own code has no warp effect. Its only numbers: entity lifespan 200 ticks (a dropped bath salts item despawns after 200 ticks).
- Used in the Arcane Spa (TileSpa, slot 0 limited to bath salts, slot x/y 65,31 in ContainerSpa): see below.

Arcane Spa (TileSpa, extends TileThaumcraft, fluid tank 5000 mB, one item slot, mix flag default true, toggleMix switches):
- Runs on the server every 40 ticks, unless the block is receiving redstone power.
- Mix mode (flag on): needs at least 1000 mB water in the tank and one bath salts in slot 0. Target fluid: purifying fluid (BlockFluidPure).
- Non-mix mode: needs at least 1000 mB of a placeable fluid in the tank (the fluid in the tank is the target).
- Placing: if the block above the spa is already the target fluid at level 0 (a source), it looks in a 5 by 5 area at that height for a valid place to put a new source and places there; otherwise it places at the block directly above when valid. One conversion uses one bath salts (mix mode only) and drains 1000 mB from the tank. After placing, the placed fluid's quanta are set from its percentage.
- Other tile data: tank and item saved (NBT), mix flag saved.

Purifying fluid (BlockFluidPure): walking into a source of it while the player does not have the warp ward potion gives the player Warp Ward for min(32000, 200000 divided by a divisor) ticks at amplifier 0, hidden (particles off). Divisor and trigger are in A4 section 4; kept there.

Sanity soap (ItemSanitySoap, use time 200 ticks, stack in hand, use action is the bubble/roots action in A4):
- Each use runs its finish code once when the elapsed use count is above 195 ticks (the soap item count goes down by 1 on the server). Client side: sound thaumcraft:craftstart, volume 0.25, pitch 1.0 on the player, and bubble particles (20 per step).
- Server, on finish:
  1. Sticky warp: chance 0.33; +0.25 if the player has the warp ward potion; +0.25 if the block at the player's feet is purifying fluid. If a random roll is below the chance AND the player has sticky warp above 0, sticky warp drops by 1.
  2. Temporary warp: if the temporary warp is above 0, it is removed in full (the whole temporary value, applied as a negative temporary change).
- So one soap always clears temporary warp; it removes at most one point of sticky warp, with a chance from 0.33 up to 0.83.

Warp ward potion (PotionWarpWard, beneficial, no per-tick effect, icon at 3,2, colour 14742263, Config.potionWarpWardID default 23 unless the id config moves it):
- Effect on warp: EventHandlerEntity skips the periodic warp check (every 2000 ticks for living players not in wuss mode, see A3 3.3) while the potion is on. Also raises the soap sticky-warp chance by 0.25 (above).
- Only source found in this part: the purifying fluid (above), duration min(32000, 200000 / divisor) ticks.
- No item that grants it was found in these classes (unverified; the ward item, if any, is in the potion-source tables of A4).

Oddities and bugs:
- Bath salts do nothing to warp; the only warp cure is soap. Recommendation: keep it that way; the research reward for BATHSALTS is the sole use of the salts in warp terms (see A3 section 3.5).
- Soap finish triggers at elapsed > 195 ticks while the item use is 200 ticks: a 4-tick window. Recommendation: fire the finish at tick 196 and consume one soap there.
- Sticky-warp chance math above is the whole rule; no per-tick reduction exists.

## 4. Loot: urns, crates, loot bag, chest additions (BlockLoot, ItemLootBag, Utils.generateLoot, ThaumcraftApi.addLootBagItem, Config.initLoot)

Selection (Utils.generateLoot(rarity)):
- Rarity 0 common, 1 uncommon, 2 rare (any other value is treated as common).
- If rarity is above 0 and a roll below 0.025 times rarity (2.5 percent uncommon, 5 percent rare) hits, the result is a generated gear piece (genGear); if genGear returns nothing, the function retries the whole roll.
- Otherwise one weighted pick from the list for that rarity.
- Any enchanted book (vanilla book) from the pick gets enchantments at level min scale 5 + 0.75 times rarity times a random 0..17.
- Result is a copy of the stack.

Weighted lists: ThaumcraftApi.addLootBagItem(stack, weight, bagTypes...). Each bag type given adds the entry to that list; no bag types means common only. Lists are per rarity and never de-duplicated.

Gear (genGear): slot is random 0..4 (five gear slots). Quality starts at random 0..1; +1 at 20 percent; then +1 with 15, 10, 9.5 and 9.5 percent independent rolls. Item from the slot and quality table (vanilla armour and tools per slot; table not expanded here). Damage value random up to 1 + max durability divided by 6. Enchant chance: random 0..3 below rarity (so 25 percent at rarity 1 ... rare gets 3 of 4), level 5 + 0.75 times rarity times random 0..17.

Loot bag (ItemLootBag, meta 0 common, 1 uncommon, 2 rare; right-click use):
- Consumes one bag. Rolls q = 8 + random 0..4 items (8 to 12), each a generateLoot call with the bag's meta; each non-null result is dropped as an item entity at the player. Sound thaumcraft:coins volume 0.75 pitch 1.0 on the server.
- Rarity colour and tooltip: see I2 section 6 (not repeated).

Urns and crates (BlockLoot, same class for both, meta 0 common, 1 uncommon, 2 rare; ItemBlock BlockLootItem):
- Drops on break: q = 1 + meta + random 0..2 rolls, so common 1 to 3, uncommon 2 to 4, rare 3 to 5 rolls, each a generateLoot with the block meta. Null results are skipped. Fortune is ignored.
- Silk touch and drop-on-break behaviour beyond this: unverified (not read).

Weighted loot bag lists (weight, bag types; common=0, uncommon=1, rare=2):
- Resource meta 18 (x1, x2, x3): weight 2500 common; 2250 uncommon; 2000 rare.
- Eldritch object meta 3: weight 1, rare. Nether star: weight 1, rare.
- Diamond: weight 10 common; 50 uncommon and rare.
- Emerald: weight 15 common; 75 uncommon and rare.
- Gold ingot: weight 100, all three. Ender pearl: weight 100, all three. Resource meta 9: weight 25, all three.
- Baubles blank meta 0, 1, 2: weight 10 common each.
- Baubles blank meta 3 to 8: weight 5 uncommon and 7 rare, each meta.
- Vis amulet (full loot amulet, meta 0 lesser and meta 1 full via initLoot stack with 5 random primal vis per aspect): weight 6, uncommon and rare.
- Runic ring meta 0: weight 5, uncommon and rare.
- Experience bottle: weight 5 common, 10 uncommon, 20 rare.
- Golden apple meta 0: weight 3 common, 6 uncommon, 9 rare. Enchanted golden apple meta 1: weight 1 common, 2 uncommon, 3 rare.
- Book (enchanted from generateLoot): weight 10, all three.
- Potions: for each potion metadata in the PotionHelper list, one entry per bag type. Base metadata is the potion id bits 0..14 with a flag 8192 or 16384 (two flags; names and meaning unverified), and a variant bit 32 or 64 (or none). Variant weight is 1 (no extra bit), 2 (bit 32) or 3 (bit 64). Potion entries are added to all three bag types.

Chest additions (Config.initLoot, Forge ChestGenHooks; format: stack, min, max, weight):
- Common list (Config 587-589): loot bag meta 0, resource meta 2, resource meta 6.
- Uncommon list (loot bag 1, baubles blank 0, 1, 2, resource 9): dungeon and pyramid chests 1 to 2, weight 4; mineshaft and stronghold chests 1 to 2, weight 3.
- Stronghold library only: resource 9, 3 to 6 items, weight 20.
- Rare list (loot bag 2, Thaumonomicon, thaumium sword, pick, axe, hoe meta 0, runic ring meta 0, baubles blank 3 to 8, vis amulet): dungeon, pyramids, mineshaft, strongholds: 1 item each, weight 1.
- Village blacksmith chest: resource meta 2, 1 to 3 items, weight 10.

Oddities and bugs:
- Config.initLoot adds the vis amulet with random vis in each primal aspect, rolled once at startup (new Random from the clock). Every run gives a different amulet. Recommendation: roll per drop instead, or keep a fixed table.
- The "rare" urn and crate use the same class with meta 2 and fortune ignored; no separate crate behaviour was read here.
- Loot tables are registered at init; the port needs one table per bag (common, uncommon, rare) and the same chest table, with weights above.
- Resource metas (18, 9, 2, 6) and the eldritch object meta 3 are named in the I-part resource tables; names not repeated here.

## 5. Potions (common/lib/potions, api/potions; registration in Config)

Registration: each potion is constructed with its config id, a beneficial flag and a liquid colour (decimal RGB as in the source). Names are the registry names set in init (potion.<name>). Icon index is the (col, row) on the potions sheet. Effectiveness set to 0.25 by every init here (vanilla setter; meaning unverified).

| Potion (class) | Name key | Beneficial | Colour (decimal) | Icon | Tick behaviour |
|---|---|---|---|---|---|
| Flux taint (PotionFluxTaint, api) | potion.fluxtaint | no | 6697847 | 3,1 | Every (40 >> level) ticks, 1.0 taint damage (DamageSourceThaumcraft.taint); on a rare branch heals 1.0 instead (the branch test is not read). Interval 40 ticks at level 0, 20 at level 1, 10 at level 2. |
| Vis exhaust (PotionVisExhaust, api) | potion.visexhaust | yes (true) | 6702199 | 5,1 | Tick body not read (unverified). |
| Infectious vis exhaust (PotionInfectiousVisExhaust, api) | (not read) | yes | 6706551 | (not read) | Not read (file path differs; unverified). |
| Unnatural hunger (PotionUnnaturalHunger) | potion.unhunger | no | 4482611 | 7,1 | Every tick interval (test at 43 not read), on players only: adds exhaustion 0.025 times (level + 1). |
| Warp ward (PotionWarpWard) | potion.warpward | no (false) | 14742263 | 3,2 | No tick effect. See I3 section 3. |
| Death gaze (PotionDeathGaze) | potion.deathgaze | yes | 6702131 | 4,2 | Tick body not read; the warp death-gaze timer (every 10 ticks, marks visible entities) is in A3 section 3.3. |
| Blurred vision (PotionBlurredVision) | potion.blurred | yes | 8421504 | 5,2 | Tick body not read (unverified). |
| Sun scorned (PotionSunScorned) | potion.sunscorned | yes | 16308330 | 6,2 | Every 40 ticks (par1 % 40 == 0). Server only. Based on light (f): with low light, 1 in 30 (times (f - 0.4) * 2) chance to set a fire-like effect at the target block (the placed block and branch are truncated in the grep, unverified); with f below 0.25 and random above f * 2, heals 1.0. |
| Thaumarhia (PotionThaumarhia) | potion.thaumarhia | yes | 6702199 | 7,2 | Every 20 ticks (par1 % 20 == 0). Server only, 1 in 15 chance per check: if the block at the target's feet position is air, it is replaced with flux goo (ConfigBlocks.blockFluxGoo). |

Warp-related potions with timings (values from A3 section 3.4): exhaustion 5000, thaumarhia 32000 cap, unhunger 5000, blindness 32000 cap, sun scorned 5000, death gaze 6000 ticks; warp ward per I3 section 3.

Config defaults: see the config section below.

## 6. Config keys (class Config): not read in this part

Config has 62 Property reads (config.get lines). Only these were read in this part: Runic_Shielding (runic_recharge_speed default 2000, minimum 500; runic_recharge_delay default 80, minimum 0; runic_cost default 50, minimum 0); general biome_taint_spread (default taintSpreadRate, chance 1 in n), glowing_taint (default true; false removes the taint fibre nodules). Potion ids: potionWarpWardID default 23; the other potion ids are set at startup from the config start id (defaults not read). The remaining keys are unverified.

## 7. Banker and wizard villagers, village towers, hilltop stones and totems

Not read in this pass (the time and turn cap were reached by sections 1 to 5). Existing coverage: I2/F2 hilltop stones and wizard tower and banker house summaries are in planning/mods/thaumcraft_4.partF2.md section 3 (WorldGenHilltopStones, ComponentWizardTower, ComponentBankerHome); trade lists and totems are unverified.

## Oddities and bugs (this part)
- Runic rechargeDelay is global, not per player (section 1).
- Runic interval uses real milliseconds and can reach 0 or below (section 1).
- Soap finish window is 196 to 200 ticks (section 3).
- Config.initLoot rolls the vis amulet once at startup (section 4).
- Several potion tick bodies are unverified (section 5).

## Unclear
- Potion tick bodies: vis exhaust, infectious vis exhaust, blurred vision, death gaze, sun-scorned branch details.
- Config keys beyond runic shield, taint and warp ward ids.
- Villager trades and tower/totem details (section 7).
- The gear table in genGear (vanilla item per slot and quality) and the meaning of potion meta flags 8192, 16384, 32, 64.
- Thaumometer block reach: vanilla default assumed.

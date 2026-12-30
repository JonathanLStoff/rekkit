# blood_magic devices part (spec-writer, devices pass)

Read in this pass: TETeleposer (update), BlockTeleposer#swapBlocks, TelepositionFocus, TECrucible (update), PlayerSacrificeHandler, OmegaArmour (tick, enchant substitute, key), OmegaParadigm (convert, drain, regen gate), OmegaStructureHandler (isStructureIntact), ArmourForge (activation, paradigm validity), AlchemicalWizardryEventHooks (most handlers), rune getRuneEffect, SoulNetworkHandler#setMaxOrbToMax, orbLevel of the six orb classes, ImperfectRitualStone#func_149727_a.
Not read (after the gap-fill pass): getRSPowerOutput, incense decay (where APISpellHelper incense drops), OmegaParadigm#getMaxAdditionalHealth, onEntityUpdate (custom potions, other agent), RitualEffectLeap and RitualEffectBiomeChanger bodies, routing focus logic bodies (filter match), commands bodies, incense decay body, mimic rendering and drops, spectral container return.

## Teleposer (TETeleposer, BlockTeleposer)
- Trigger: a rising redstone edge (power goes from 0 to nonzero). No period; one swap per edge. Server side only.
- Needs a TelepositionFocus in slot 0 whose stored target is another TETeleposer in its world (or another dimension). Same teleposer as target: nothing.
- Focus level L (telepositionFocus = level 1). Swap area: (2L-1) wide, (2L-1) wide, 2L-1 layers, starting one above the teleposer and one above the target.
- Cost: damage = floor(0.5 * sqrt(dx^2 + (dy+1)^2 + dz^2)) to the target. Check: damage*(2L-1)^3 + damage*entities against the focus's soul network. Then syphon damage*(blocks swapped) + damage*entities (entities counted only within the same world).
- Swap per block pair (BlockTeleposer#swapBlocks): both air = no-op. Fires a cancellable TeleposeEvent. Portal blocks are not swapped unless the caller is a demon portal. Mob spawners may swap. Tile entities are recreated at the other side. Sounds at both ends.
- Entities in the box above the teleposer (radius L-1) and above the target move to the other side (SpellHelper.teleportEntityToDim across dimensions).
- Blacklist (onTelepose): swap cancelled if either block (id+meta) is on the teleposer blacklist.

## Soul armour forge (ArmourForge)
- Right-click on the server with the forge's layout (getArmourType, getDirectionForArmourType not read). isParadigmValid: every component offset must hold a TESocket, else nothing.
- Each component socket is emptied and set to air. An ArmourUpgrade item in a socket is added to the armour piece (hasAddedToInventory). Other items are lost.
- A lightning bolt strikes 5 above the forge at a random offset within radius 5. The bound armour piece (plate, leggings, helmet or boots by type) drops 1 above the forge.

## Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler)
- Activation (OmegaParadigm#convertPlayerArmour): the player must wear bound helmet, plate, leggings and boots. Each is replaced by the paradigm's omega piece via getSubstituteStack. The caller of convertPlayerArmour is not read.
- Substitute stack: copies NBT; enchantability capped at 70; enchantment level passes capped at 30 (extra passes beyond 30 add more rolls); enchants in illegalEnchantmentList removed; for each enchant, two of one level add half a count to the next level. Stability and affinity parameters only seed the random.
- Reagent drain: OmegaParadigm#getCostPerTickOfUse = 1.0 per tick from the player's reagent; no drain when the chest piece has omega stalling active.
- Regen (omegaUpdateReagentAndHpEvent): needs the full set worn and reagent > 0. Every tickRate ticks (Haste divides it by 1.5^(amp+1), min 1) heal min(reagent/costPerPoint, healPerTick, missing) additional HP, costing that much reagent times costPerPoint. A hit sets the regen cooldown to 400 ticks; cooldown drops by 1 each tick (Soul Harden and Soul Fray change it randomly).
- Missing the full set: reagent set to 0, max reagent 0, additional HP 0. Reagent at 0: every omega piece reverts (revertArmour).
- Damage (onLivingHurtEvent): additional HP absorbs damage first. Overflow is applied to the player. The paradigm's onHPBarDepleted runs when the bar breaks while its chest piece is worn.
- Structure check: OmegaStructureHandler.isStructureIntact always returns true (stub). Stability factor not read.
- Anvil: bound armour cannot be combined on an anvil (onAnvilUpdateEvent cancels when either input is BoundArmour).

## Routing (common/routing)
- RoutingFocusLogicLimitDefault: limit 0 by default, implements ILimitingLogic (getRoutingLimit). Other limit variants: global, ignore-meta, match-NBT, mod-items. Filter variants: ignore-meta, match-NBT, mod-items. Item ids in items.json (input_routing_focus, output_routing_focus_*, default_output_routing_focus). Logic bodies not read. No routing tile entity checked.

## Incense crucible (TECrucible, PlayerSacrificeHandler)
- Slot 0 takes an IIncense item. When the timer is empty it takes one item and copies colour, duration (ticksRemaining), min, max and tick rate from it. Radius 5 (horizontal and vertical).
- Each tick each player in range: if incense is at least min and below max, add min(tickRate, max - incense), and ticksRemaining drops by 1 per player incremented.
- State: 2 when at least one player was incremented; 1 when all players are at max; 0 when none in range or the timer ends. Redstone output (getRSPowerOutput) not read.
- Sacrifice modifier: 1 + incense * 0.001 (PlayerSacrificeHandler.getModifier). Soul Fray duration 400 ticks (constant only).

## Event hooks (AlchemicalWizardryEventHooks, custom-potion logic left out)
- onEntityInteractEvent: Omega wearer with empty hand -> paradigm empty-hand interact; holding an EnergySword -> bound-sword interact.
- onAnvilUpdateEvent: cancels when either input is BoundArmour.
- onLivingHurtEvent (HIGHEST): see Omega damage above; regen cooldown 400 when additional max HP > 0.
- omegaUpdateReagentAndHpEvent (LivingUpdate): see Omega regen above.
- onPlayerDamageEvent (HIGHEST): projectile protection potion only (skip).
- onLivingSpawnEvent (CheckSpawn): denies mob spawns inside a running AW028SpawnWard master stone's box (horizRadius, vertRadius); allows forced spawns in AW029VeilOfEvil boxes (not creepers).
- onPlayerRespawnEvent: if respawnWithDebuff, Soul Fray for 6000 ticks at amplifier 0.
- onLivingJumpEvent, onEndermanTeleportEvent, onEntityDamaged: custom-potion only (skip).
- onEntityUpdate: 207 lines, mostly custom potions (not read here).
- onTelepose: cancels swap when a block matches the teleposer blacklist.
- onEntityDeath: killing an IDemon grants demonSpawn; killing an IHoardDemon grants demons.
- onConfigChanged and isManaBurst (Botania): not read.

## Runes (getRuneEffect)
- speed_rune 1, efficiency_rune 2, rune_of_sacrifice 3, rune_of_self_sacrifice 4. What the effect ids do in ritual logic not read.

## Orbs (orbLevel)
- weak 1 (EnergyBattery default), apprentice 2, magicians 3, master 4, archmages 5, transcendent 6.
- EnergyBattery calls SoulNetworkHandler.setMaxOrbToMax(owner, orbLevel): sets owner's LifeEssenceNetwork maxOrb to max(given, current) and saves. Call site context not read.

## Imperfect ritual stone (ImperfectRitualStone#func_149727_a)
- Right-click, not for fake players. Block above decides the effect; the costs are the ritualWeakCost* and ritualWeakDisabled* config values (read from the config class, not read here).
- Water above: thunderstorm, lightning 2 above, network drain (not in creative).
- Block field_150402_ci above: spawns a zombie with fire resistance (2000 ticks), strength amp 7 (20000 ticks), resistance amp 3 (20000 ticks), lightning. Potions by obfuscated field name; names not confirmed.
- Block field_150368_y above: lightning, time set to the next 13800 mark; network drain.
- Block field_150357_h above: resistance amp 1 for 1200 ticks on the clicker; lightning. The block's return value is false (no further use).

## Config (BloodMagicConfiguration)
- DEFAULT_COLOR_LIST "100,f; 80,7; 60,e; 40,6; 25,c; 10,4" (incense colour thresholds). Other options and their defaults: syncConfig not read.

## Commands (common/commands)
- /bloodmagic (CommandBloodMagic) holds a map of sub-commands: CommandBind, CommandUnbind, CommandSN. Bodies not read.

## Harvest (common/harvest)
- BloodMagicHarvestHandler implements IHarvestHandler: canHandleBlock, getHarvestMeta, harvestAndPlant, getSeedItem. Bodies not read.

## Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Only the player-noticed options; ritual and potion blacklists are all false by default. Ritual costs are in rituals_a.md and left out here. Config file sections, default in brackets:
- Dungeon Loot Chances: standardBindingAgent [30], mundanePowerCatalyst [20], averagePowerCatalyst [10], greaterPowerCatalyst [5], mundaneLengtheningCatalyst [20], averageLengtheningCatalyst [10], greaterLengtheningCatalyst [5].
- Potion ID: Drowning 100 through Amphibian 116 (17 custom potion ids, Drowning 100, Boost 101, ProjProt 102, ... SoulFray 111, SoulHarden 112, Deaf 113, FeatherFall 114, DemonCloak 115, Amphibian 116).
- meteor: maxChance [1000]; doMeteorsDestroyBlocks [true]; diamondMeteorRadius [5]; stoneMeteorRadius [16]; ironBlockMeteorRadius [7]; netherStarMeteorRadius [3]; four ore-weight string arrays (diamond: oreDiamond 100, oreEmerald 75, oreCinnabar 200, oreAmber 200; stone: oreCoal 150, oreApatite 50, oreIron 50; iron: 8 ores; netherStar: 7 ores).
- oreCrushing allowedOres [iron, gold, copper, tin, lead, silver, osmium].
- WimpySettings: IDontLikeFun [false]; RespawnWithDebuff [true]; causeHungerWithRegen [true]; causeHungerChatMessage [true]; disableBoundToolsRightClick [false]; UseFancyBoundArmour [true] (client render). lockdownAltar is forced false in code.
- Ritual Blacklist (one boolean per ritual, all [false]) and Ritual Blacklist.Weak (Night, Resistance, Thunderstorm, Zombie, all [false]).
- Alchemy Potion Blacklist: 26 booleans, all [false].
- Teleposer Blacklist: Blacklist [empty]; entries are modid:blockname:meta on new lines.
- Demon Configs: Building Grid Delay [25]; Road Grid Delay [10]; Demon Hoard Delay [40]; Demon Road Chance [0.3]; Demon House Chance [0.6]; Demon Portal Chance [0.5]; Demon Hoard Chance [0.8]; Portal Tick Rate [0.1]; canRoadGoDown [true]; tunnelIfObstructed [false]; createBridgeInAirIfObstructed [false]; demonGridSpaceLimit [100]; demonHoardLimit [100]; IsDemonRitualCreativeOnly [false].
- Lp Costs (sigils, not rituals): Air Sigil [50]; Sigil of the Blood Lamp [10]; Harvest Goddess Sigil [500]; Lava Sigil [1000]; Sigil of Elemental Affinity [200]; Sigil of Ender Severance [200]; Sigil of the Green Grove [150]; Sigil of Haste [250]; Sigil of Magnetism [50]; Sigil of Suppression [400]; Sigil of the Phantom Bridge [100]; Sigil of the Fast Miner [100]; Sigil of the Whirlwind [250]; Sigil of Compression [200]; Void Sigil [50]; Water Sigil [100]. Weak rituals ([Weak Ritual] Night, Resistance, Thunderstorm, Zombie): [5000] each.
- ClientSettings (client only): AlchemyHUDxOffset [50]; AlchemyHUDyOffset [2]; LPHUDxOffset [12]; LPHUDyOffset [75]; Display Ritual Animation [true].
- Incense colour thresholds: DEFAULT_COLOR_LIST "100,f; 80,7; 60,e; 40,6; 25,c; 10,4".

## Gap fill: teleposition focus tiers
TelepositionFocus(level) stores the level; the item is unstackable (max stack 1). Levels from the constructors: base TelepositionFocus takes the level passed in by registration (1 per the earlier note; the registration call not read); EnhancedTelepositionFocus = level 2; ReinforcedTelepositionFocus = level 3; DemonicTelepositionFocus = level 4. Swap cube per teleposer is (2L-1) on each side: level 1 = 1 block, 2 = 3x3x3, 3 = 5x5x5, 4 = 7x7x7. Distance and LP cost per the Teleposer section above.

## Gap fill: incense
- APISpellHelper#getCurrentIncense / setCurrentIncense: the player's current incense is a float in the player's entity data under "BM:CurrentIncense" (0 when unset). Decay: not read.
- ItemIncense (IIncense) tiers, EnumIncense (min, max, tickRate per tick, duration in ticks, colour):
  - WOODASH: min 0, max 200, tickRate 1.0, duration 1000, colour (0.937, 0.898, 0.82). Also the default for an out-of-range meta.
  - RED: 200-600, tickRate 1.5, duration 1000, colour (1, 0, 0).
  - BLUE: 600-1200, tickRate 3.0, duration 1000, colour (0, 0, 1).
  - GREEN: 1200-2000, tickRate 4.0, duration 1000, colour (0, 1, 0).
  - PURPLE: 2000-3000, tickRate 5.0, duration 1000, colour (1, 0, 1).
- Crucible burns: per the Incense crucible section above; the timer is the item's duration (1000 ticks for every tier).
- Sacrifice modifier: 1 + incense * 0.001 (PlayerSacrificeHandler scalingOfSacrifice 0.001).

## Gap fill: mimic and spectral blocks
- MimicBlock (BlockContainer, TEMimicBlock): a disguised block. shouldSideBeRendered (func_149646_a) and canConnectRedstone (func_149747_d) defer to the contained block (true or default when no TE or no block). TEMimicBlock counts ticksRemaining down by 1 per tick; at 0 it returnContainedBlock() (puts the original block back). Created by createMimicBlockAtLocation(world, x, y, z, duration, block, meta[, reagent]). Rendering, hit effects, bounding box and drops not read.
- SpectralBlock (BlockContainer, TESpectralBlock): a temporary air-like block. Right-click (not sneaking): with an ItemBlock in hand, replaces itself with that block at the item's meta and uses one item (not in creative); with an empty hand, nothing and returns true; with any other item, returns false. TESpectralBlock counts ticksRemaining down by 1 per tick; at 0 it sets the block to air. createSpectralBlockAtLocation(world, x, y, z, duration) sets the duration; setDuration and resetDuration also change it (bodies beyond the signatures not read).
- BlockSpectralContainer (TESpectralContainer, holds one item): isReplaceable and isAir overrides (bodies not read). Its TE counts ticksRemaining the same way and returnContainedBlock() on expiry (returnContainedBlock body not read). The omega structure check treats it as passable (see below).

## Gap fill: omega structure check and glyphs
- OmegaStructureHandler#getStructureStabilityFactor(world, x, y, z, expLim, offset): flood fill over a (2*expLim+1)^3 box from the offset cell. A neighbour that is air or a blockSpectralContainer joins the fill; any other block is a wall and stops it. If the fill reaches the box edge (index 0 or 2*expLim), the function returns emptyParam (structure is open, no stability). Tally (lines 126-175): for each wall cell (-1), counts its neighbours that are inside the fill; a glyph block adds its own per-face stability (IStabilityGlyph, face count = that neighbour count) and, for enchantment glyphs, enchantability and enchantment level; any other wall adds the neighbour count. Result is OmegaStructureParameters(tally, enchantability, enchantmentLevel). Glyph numbers not read.
- BlockEnchantmentGlyph (IEnchantmentGlyph, a block, no TE): getAdditionalStabilityForFaceCount, getEnchantability and getEnchantmentLevel are per-meta values read from the block (numbers not read).
- BlockStabilityGlyph (IStabilityGlyph, a block, no TE): getAdditionalStabilityForFaceCount per meta (numbers not read); one stability1 icon.
- ItemEnchantmentGlyphBlock and ItemStabilityGlyphBlock: ItemBlock wrappers with meta names.

## Gap fill: routing ritual tick (RitualEffectItemRouting#performEffect, lines 30-168)
- Runs only when world time % 20 == 0, so once per second (20 ticks), never per tick.
- Four output buffer chests (getOutputBufferChestLocation 0-3) and four input buffer chests (getInputBufferChestLocation 0-3), at fixed offsets from the ritual stone.
- Each output chest: a run of OutputRoutingFocus items builds a RoutingFocusParadigm (position and facing per focus, logic per focus); the items after the run are the filter keys. A focus run after filters starts a new paradigm.
- Each input chest: each InputRoutingFocus names a source chest (its xyz) and a set direction. The source's slots are checked (ISidedInventory: only slots allowed on that side). A stack that matches a filter key (doesItemMatch) is inserted into the output chest, limited to paradigm.maximumAmount when above 0 (0 = unlimited) using the output's facing.
- Cost per refresh is in getCostPerRefresh (line 201-203), not read here. Essence is read at the start but not checked against the cost in this pass (not read).
- Routing focus limit: OutputRoutingFocus default stack limit (getDefaultStackLimit, line 114) and RoutingFocusLogicLimitDefault per the routing section above.

## Gap fill: harvest handler (BloodMagicHarvestHandler)
- canHandleBlock: four crops only: wheat (field_150464_aj), carrot (field_150459_bM), potato (field_150469_bN), nether wart (field_150388_bm).
- getHarvestMeta: ripe meta 7 for wheat, carrot and potato; 3 for nether wart.
- getSeedItem: wheat seeds, carrot, potato, nether wart item respectively; null otherwise.
- harvestAndPlant(world, x, y, z, block, meta): only when the block is handled and meta is ripe. Gets drops (fortune 0), removes one seed item from them (a stack of one is removed, a larger stack loses one). If no seed was in the drops nothing happens. If found: the block is broken (no drop), replaced with the seed's plant block and plant meta, and the remaining drops spawn as EntityItems. Returns false in every path, so the caller cannot tell it harvested.

## Gap fill: incense decay and commands
- Incense decay: not read (no decrement found in the incense classes; it is likely in an event hook, to be checked with onEntityUpdate).
- Commands: CommandBloodMagic holds a map of sub-commands (CommandBind, CommandUnbind, CommandSN); argument and permission bodies not read.

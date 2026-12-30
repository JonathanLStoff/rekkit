# Blood Magic 1.3.3-17 (1.7.10): spells slice

Source: assets/decompiled/BloodMagic-1.7.10-1.3.3-17, root WayofTime/alchemicalWizardry. Read: common/spell/simple (all 9 spells, ctors and 4 uses each), api/spell base classes (SpellEffect, SpellParadigm and its four subclasses' default cost and cast, SpellEffectRegistry, ComplexSpellEffect, ProjectileImpactEffect/SelfSpellEffect bases), common/spell/complex/effect/cse (getCostOfEffect of all 64 complex effects), common/tileEntity TESpell* chain methods (modifySpellParadigm, castSpell, the four applySpellChange, TESpellEnhancementBlock#getLimit and enhancementType, TESpellEffectBlock#getSpellEffect). Not read: every impact/effect body under complex/effect/impactEffects, the CSE modifyParadigm bodies, TESpellParadigmBlock#getSpellParadigm (paradigm per meta), TESpellModifierBlock#getSpellModifier, TESpellEnhancementBlock#getSpellEnhancement, the spell table (TEHomHeart) and the spell item registries, the spell crystal NBT (paradigm list, LP storage), SoulNetworkHandler.syphonAndDamageFromNetwork (LP side).

## Simple spells (common/spell/simple)

Held item keeps a paradigm index 0..3 (ranged, melee, defensive, environmental). Sneak + use cycles 0 to 1 to 2 to 3 to 0 and does nothing else. A normal use checks the owner, not sneaking, then syphons the energy of the item (creative players skip it) and runs the effect. Energies are `setEnergies(offensiveRanged, offensiveMelee, defensive, environmental)` in each constructor. Spell names are the class names; no lang key was found for them.

### Earth Bender (SpellEarthBender) 100 / 150 / 350 / 200
- Ranged: fires one MudProjectile (power 8).
- Melee: 9 MudProjectiles in a 3x3 fan (yaw step 10 degrees, pitch step 5 degrees).
- Defensive: places a 4x4 wall ring at distance 2 around the player and a 4x4 glass roof at +3 (only where air); 20 mobSpell particles.
- Environmental: within radius 3 horizontally and 1 vertically, water or flowing water becomes sand or dirt (random 50/50).

### Explosions (SpellExplosions) 400 / 500 / 1900 / 1500
- Ranged: ExplosionProjectile (power 6, flaming true).
- Melee: explosion 4 blocks in front, strength 3.0, flaming true.
- Defensive: explosion on the player, strength 4, not flaming.
- Environmental: 10 explosions (every 36 degrees) at radius 3 around the player, strength 2.0, flaming. The use returns null, not the item.

### Fire Burst (SpellFireBurst) 100 / 300 / 400 / 100
- Ranged: FireProjectile (power 7).
- Melee: 9 FireProjectiles fan (power 8, 2 as second argument).
- Defensive: every living entity in a box of 2 blocks around the player (not the player) is set on fire for 100 ticks and takes 2 damage.
- Environmental: each air block in the 3x3x3 around the player becomes fire with 80 percent chance.

### Frozen Water (SpellFrozenWater) 100 / 200 / 150 / 100
- Ranged: IceProjectile (power 6).
- Melee: 5 IceProjectiles in a fan (5 degree steps).
- Defensive: places a 5-wide layer of the block in Blocks field 150432 (named as ice from the spell; field not verified) in front of the player, the side picked by yaw; looking up or down (pitch beyond 40 or below -40) places it at the feet or the head.
- Environmental: water within radius 3 becomes the same block.

### Holy Blast (SpellHolyBlast) 100 / 300 / 500 / 400
- Ranged: HolyProjectile (power 8).
- Melee: damage 5 in a small box 2 blocks ahead (x3 against undead), explosion strength 1.0, not flaming; 5 particles.
- Defensive: 20 HolyProjectiles in a ring (every 18 degrees, power 8, 3).
- Environmental: all living entities within 3 blocks (not the player) take 5 damage (x3 undead), explosion strength 2.0 on the player.

### Lightning Bolt (SpellLightningBolt) 75 / 200 / 700 / 700
- Ranged: LightningBoltProjectile (power 8, not flagged). The owner check is inverted here (the use runs when checkAndSetItemOwner is false). Java quirk, verify in play.
- Melee: same inverted owner check; sets the world to rain and thunder (rain time 0).
- Defensive: 5 lightning bolts within 32 blocks horizontally and 8 vertically of the player.
- Environmental: LightningBoltProjectile (power 8, flagged true).

### Teleport (SpellTeleport) 500 / 300 / 500 / 1000
- Ranged: TeleportProjectile (power 8, true). Owner check inverted (as all four uses here).
- Melee: TeleportProjectile (power 8, false).
- Defensive: the player teleports randomly within 128 blocks.
- Environmental: every living entity within 3 blocks (not the player) teleports randomly within 128 blocks.

### Watery Grave (SpellWateryGrave) 250 / 350 / 500 / 750
- Ranged: WaterProjectile (power 8). Owner check inverted (all four uses).
- Melee: 9 WaterProjectiles fan (power 3, 3).
- Defensive: living entities within 3 blocks (not the player) take 2 damage (x2 if the flag from isInWater applies) and get Drowning for 100 ticks (level x-1).
- Environmental: a 5x5 layer of water at the player's feet level where air.

### Wind Gust (SpellWindGust) 300 / 400 / 300 / 500
- Ranged: WindGustProjectile (power 8).
- Melee: every living entity in a box 3 blocks ahead (not the player) gets velocity 2 horizontal along the look and 2 up.
- Defensive: the player gets velocity 5 along the look, fall distance reset to 0, plus a sound and 8 particles.
- Environmental: every living entity within 3 blocks (not the player) is pushed radially away at speed 2.

## Complex spells (common/spell/complex, api/spell)

### Chain (tile entities, common/tileEntity TESpell*)
- A Spell Paradigm block (the caster end) runs `castSpell`: it reads its paradigm, calls `modifySpellParadigm` (the chain), then `applyAllSpellEffects`, then `paradigm.castSpell(world, player, crystal)`.
- Each spell block applies its own change, then passes the paradigm to the block at its output direction (`getTileAtOutput`), and only if that block accepts input from that side (`canInputRecieveOutput`). The chain runs from the paradigm block outward, one block at a time.
- Effect block (Crucible of Fire, Ice Maker, Wind Generator, Earth Former; meta 0 fire, 1 ice, 2 wind, 3 earth): adds a new SpellEffect of its type to the buffered effect list (`addBufferedEffect`).
- Modifier block (default, offensive, defensive, environmental): sets the modifier of the last buffered effect.
- Enhancement block (meta 0 to 4 power, 5 to 9 cost, 10 to 14 potency; limits 1 to 5 by meta order): if the buffered list is empty, enhances the paradigm (melee has no paradigm enhancement, so it does nothing); otherwise adds one level to the last buffered effect, but only when that effect's current level is below the limit. Above the limit the block does nothing (`doBadStuff` is empty).
- A spell effect keeps type, modifier and the three enhancement counts (power, cost, potency). NBT tag: class name, type key, modifier key, and the three counts.

### Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool)
- Default cost with no effects: projectile 50, self 100, melee 0, tool 100.
- Total cost = (sum of each effect's cost) x sqrt(number of buffered effects), truncated to int. An effect with no registry entry for its paradigm, type and modifier costs 0.
- Projectile: cost, then one EntitySpellProjectile from the player with the buffered effects, returned via SoulNetworkHandler. Cost is taken from the network before the spawn.
- Self: takes the cost once, then runs each self effect. The effects are applied twice (TESpellParadigmBlock#castSpell:44 and SpellParadigmSelf#castSpell:19), so the whole chain runs twice, in order, for the one cost.
- Melee: takes the cost, then runs entity effects and world effects (both lists), server side only for the world effects.
- Tool: server side only; takes the cost, prepares the tool from the crystal, puts it in held slot 0, and runs `onSummonTool`.

### Element x modifier x paradigm effects: cost formula (cse getCostOfEffect)
P = power enhancements, Q = potency enhancements, C = cost enhancements. Every formula is multiplied by 0.85^C unless shown otherwise. Impact class = the effect class in complex/effect/impactEffects/<element>/ (effect body not read). "none" = no class with that name exists in impactEffects; the cost class exists in cse.

Earth (impact classes exist for all but Tool Default and Tool Defensive):

| paradigm / modifier | cost (per effect) | impact class |
|---|---|---|
| melee / default | 50 (1.5Q+1)^3 (0.5P+1) | MeleeDefaultEarth |
| melee / defensive | 5 (1.2P+1) (Q^2/3 + 2 + 0.5Q) | MeleeDefensiveEarth |
| melee / environmental | 500 (2Q+1)^3 (0.25P+1) | MeleeEnvironmentalEarth |
| melee / offensive | 20 (1.5P+1)^3 (0.25P+1) | MeleeOffensiveEarth |
| projectile / default | 10 (P+3)^3 | ProjectileDefaultEarth |
| projectile / defensive | 3 (2P+1)^2 (2Q+1) | ProjectileDefensiveEarth |
| projectile / environmental | 20 (0.1(Q+1)) 3.47^Q | ProjectileEnvironmentalEarth |
| projectile / offensive | 10 (1.5Q+1) (P+1)^2 | ProjectileOffensiveEarth |
| self / default | 20 (1.5P+1)^2 (2Q+1) | SelfDefaultEarth |
| self / defensive | 750 (1.1P+1) (0.5Q+1) | SelfDefensiveEarth |
| self / environmental | 250 (1.2Q+1) (3P+2.5) | SelfEnvironmentalEarth |
| self / offensive | 10 (2P+1)^2 (Q+1) | SelfOffensiveEarth |
| tool / default | 1000 (1+0.1Q) (1+0.2P) | none (CSEToolDefaultEarth exists) |
| tool / defensive | 1000 (1+0.1Q) (1+0.2P) | none (CSEToolDefensiveEarth exists) |
| tool / environmental | 10 (1+0.8Q) (1.5P+3)^2 | ToolEnvironmentalEarth (DigAreaEffect) |
| tool / offensive | 1000 (no enhancement term) | ToolOffensiveEarth (ItemManipulator) |

Fire (impact classes exist for all but Tool Defensive):

| paradigm / modifier | cost | impact class |
|---|---|---|
| melee / default | 25 (1.2Q+1) (2.5P+2) | MeleeDefaultFire |
| melee / defensive | 30 (1.5Q+1) (3P+1) | MeleeDefensiveFire |
| melee / environmental | 25 (1.5P+1)^3 (0.25P+1) | MeleeEnvironmentalFire |
| melee / offensive | 500 (1+Q) (P+1) | MeleeOffensiveFire |
| projectile / default | 5 (1.5P+1)^2 (1.5Q+1) + 15Q | ProjectileDefaultFire |
| projectile / defensive | 25 (P+1)^2 (Q+1) | ProjectileDefensiveFire |
| projectile / environmental | 75 (0.5P+1) (0.5Q+1) | ProjectileEnvironmentalFire |
| projectile / offensive | 10 (1.3P+1)^2 (1.5Q+1) | ProjectileOffensiveFire |
| self / default | 10 x floor(10 x 1.5^(P+1.5Q)) | SelfDefaultFire |
| self / defensive | 25 (3Q+1) (2P+1) | SelfDefensiveFire |
| self / environmental | 15 x 1.7^P + 10 x Q^1.8 | SelfEnvironmentalFire |
| self / offensive | 300 (3P+1) (2Q+1) | SelfOffensiveFire |
| tool / default | 1000 (no enhancement term) | ToolDefaultFire (ItemManipulator) |
| tool / defensive | 500 (1+0.5P) (1+Q) | none (CSEToolDefensiveFire exists) |
| tool / environmental | 0 | ToolEnvironmentalFire (OnBreakBlockEffect) |
| tool / offensive | 1000 (1+0.3P) (1+0.2Q) | ToolOffensiveFire (LeftClickEffect) |

Ice (impact bodies: see the Ice section below):

| paradigm / modifier | cost |
|---|---|
| melee / default | 250 (Q+1) (1.5P+1) |
| melee / defensive | 50 (0.5Q+1) (0.7P+1) (0.5P+1) |
| melee / environmental | 20 (0.5Q+1) |
| melee / offensive | 40 (1.5Q+1) 1.5^P |
| projectile / default | 30 (Q+1) |
| projectile / defensive | 75 (2P+1) (Q+1) |
| projectile / environmental | 200 (2P+1) (2Q+1) |
| projectile / offensive | 60 (P+1) (3Q+1) |
| self / default | 20 (P+1) |
| self / defensive | 200 (3P+1) (2Q+1) |
| self / environmental | 10 (1.5Q+1) (3P+1) |
| self / offensive | 100 (2P+1) (2Q+1) |
| tool / default | 500 (1+0.3P) (1+0.1Q) |
| tool / defensive | 500 (1+0.2P) (1+0.5Q) |
| tool / environmental | 1000 (C only) |
| tool / offensive | 1000 (1+0.3P) (1+0.2Q) |

Wind (impact classes: no ProjectileDefensiveWind and no ToolDefaultWind in impactEffects/wind):

| paradigm / modifier | cost |
|---|---|
| melee / default | 350 (Q+1) (1.2P+1) |
| melee / defensive | 150 (Q+1) (0.7P+1) |
| melee / environmental | 100 (Q+1) (0.7P+1) |
| melee / offensive | 250 (Q+1) (0.7P+1) |
| projectile / default | 100 (Q+1) |
| projectile / defensive | 100 (Q+1), no cost enhancement term |
| projectile / environmental | 50 (P+1) (Q+1) |
| projectile / offensive | 100 (0.5Q+1) (P+1) |
| self / default | 100 (C only) |
| self / defensive | 500 (0.7P+1) (0.8Q+1) |
| self / environmental | 500 (0.7P+1) (0.2Q+1) |
| self / offensive | 100 (0.5P+1) |
| tool / default | 1000 (1+0.1Q) (1+0.2P) |
| tool / defensive | 150 (1+0.4P) (1+0.3Q) |
| tool / environmental | 150 (1+P) |
| tool / offensive | 0 |

Impact bodies: Earth and Fire (projectile, self, melee, tool), Ice (all 16) and Wind (14 of 16) are in the sections below. Missing impact classes: see "Cost classes without an impact body" below.

## Impact bodies: Earth and Fire, projectile and self (impactEffects/earth, fire)
Power P, potency Q (cost enhancements not used by impact bodies). Block-breaking loops skip air and fluids; "smash" is SpellHelper.smashBlock.
- ProjectileDefaultEarth: entity hit does nothing; tile hit removes every non-air, non-fluid, breakable block in a cube of radius int(0.5P+1) around the hit point.
- ProjectileDefensiveEarth: entity hit nothing; tile hit smashes blocks in a box of P horizontal and Q vertical, each with 60 percent chance.
- ProjectileEnvironmentalEarth (per tick): breaks blocks in a cube of P+1 horizontal and 0.5(P+1) vertical until the projectile has broken 2 x 3.47^Q; silk touch drops the block as an item.
- ProjectileOffensiveEarth: entity hit removes six natural terrain blocks (stone, gravel, dirt, grass and two others, not named here) in P horizontal and 3Q+1 deep under the target; tile hit nothing.
- SelfDefaultEarth: for each air column in P radius at feet-1, swaps it with the first solid block found going down up to 5+10Q blocks (raises the ground, teleposer swap).
- SelfDefensiveEarth: player gets potion field_76434_w and customPotionHeavyHeart, duration 1200(P+1) ticks, amplifier 2Q+1.
- SelfEnvironmentalEarth: living entities within 2P+1.5 blocks get potion field_76437_t for 5P x 20 + 60 ticks at amplifier Q.
- SelfOffensiveEarth: smashes blocks in P horizontal and Q+1 deep under the player, each with 70 percent chance.
- ProjectileDefaultFire: entity hit places fire where the target stands if air (radius 0); tile hit places fire on the impact block if air (radius 0).
- ProjectileDefensiveFire: entity hit sets target on fire for 3(Q+1) seconds; tile hit smelts every non-air block in a P-radius box (SpellHelper.smeltBlockInWorld).
- ProjectileEnvironmentalFire (per tick): evaporates water in a cube of P+1 horizontal and 0.5(P+1) vertical.
- ProjectileOffensiveFire: entity hit replaces air in P horizontal and 3Q+1 deep under the target with block field 150356_k at meta 7 (block name not verified); tile hit nothing.
- SelfDefaultFire: player set on fire for int(10 x 1.5^(P+1.5Q)) seconds.
- SelfDefensiveFire: replaces air in P horizontal and 3Q+1 deep under the player with block field 150356_k at meta 7 (name not verified, as ProjectileOffensiveFire).
- SelfEnvironmentalFire: fire on air in a cube of radius P around the player; smelts non-air in radius Q-1.
- SelfOffensiveFire: player gets customPotionFlameCloak for 300(2P+1) ticks, amplifier Q.

## Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
- Paradigm block (TESpellParadigmBlock#getSpellParadigm): meta 0 projectile, 1 self, 2 melee, 3 tool; any other meta gives self.
- Modifier block (TESpellModifierBlock#getSpellModifier): meta 0 default, 1 offensive, 2 defensive, 3 environmental; any other meta gives default.
- Enhancement block (TESpellEnhancementBlock#getSpellEnhancement): meta 0 to 4 power, 5 to 9 cost, 10 to 14 potency; any other meta gives cost.
- Effect block (TESpellEffectBlock#getSpellEffect): meta 0 fire, 1 ice, 2 wind, 3 earth; any other meta gives fire. Each call returns a new SpellEffect of that type (the SpellEffect constructor, and its default modifier and counts, not read).

## Impact bodies: Ice (impactEffects/ice, all 16 read)
P = powerUpgrades, Q = potencyUpgrades; cost enhancements are not read by any Ice body. Block ice = Blocks field_150432_aD, snow = field_150433_aE, block field_150431_aC (vanilla names not verified). Potion "slow" = Potion field_76421_d (id field_76415_H; vanilla name not verified). SpellHelper.freezeWaterBlock and the other SpellHelper calls are not read.
- ProjectileDefaultIce: entity hit nothing; tile hit places ice on the air block on the hit face (radius 0).
- ProjectileDefensiveIce: entity hit nothing; tile hit runs over a cube of horizontal radius P+1 and vertical radius Q around the hit point: freezes water, then places snow on each air block that has a non-air block below it.
- ProjectileEnvironmentalIce (per tick): freezes water in a box of horizontal radius P+1 and vertical radius Q+1 around the projectile's block.
- ProjectileOffensiveIce: entity hit on a living entity gives slow for 60(P+1) ticks, amplifier Q; tile hit nothing.
- MeleeDefaultIce: target's hurt-resistant time drops by Q+1 (floor 0) when above 0; returns true.
- MeleeDefensiveIce (world effect): from the player's compass look direction, at range Q+1 blocks ahead, places ice on air in a strip of width P each side (2P+1 across) and height P+2 starting at the player's block level.
- MeleeEnvironmentalIce: spawns P+1 snowballs about 3 blocks from the target with random velocities; returns true.
- MeleeOffensiveIce: sets target's upward velocity to 0.3P+0.9, places up to 2 ice blocks on air at the target's column (y and y+1), zeroes its fall distance; returns true.
- SelfDefaultIce: sets player's upward velocity to 0.4P+0.75 (horizontal kept), places ice on air at the player's feet and head block (2 blocks), zeroes fall distance.
- SelfDefensiveIce: player gets customPotionIceCloak (AlchemicalWizardry static field) for 300(2P+1) ticks, amplifier Q.
- SelfEnvironmentalIce: from the look direction, a strip starting at the player's block, length 5P+3 forward and width Q+1 each side (2Q+3 across), at feet-1 level, places ice on each air block.
- SelfOffensiveIce: up to P+1 living entities (not the player) within horizontal P+1 and vertical 0.5P+1 get slow for 60(1+P) ticks, amplifier Q.
- ToolDefaultIce (left click on entity): target gets slow for 200 ticks, amplifier P; returns 0.
- ToolDefensiveIce (summon): living entities (not the owner) within horizontal 2P+2 and vertical 3P+2 get slow for 200 ticks, amplifier 2Q; then over the same cube, freezes water and places block field_150431_aC on each air block above a solid top face.

## Impact bodies: Wind (impactEffects/wind, 14 of 16 read; ProjectileDefensiveWind and ToolDefaultWind absent)
P = powerUpgrades, Q = potencyUpgrades, C = costUpgrades (read only by ToolOffensiveWind). Potion "heavy heart" = AlchemicalWizardry customPotionHeavyHeart (static field). Potion effect durations in Java int arithmetic: `1 / (Q+1)` is integer division, so 100(2P+1)/(Q+1) is 100(2P+1) when Q = 0 and 0 when Q >= 1 (ProjectileOffensiveWind and ToolOffensiveWind). "Pull" and "push" are the sign of the velocity written.
- MeleeDefaultWind: living target: velocity -(0.5+0.7P) along the line to the player (pulls it in); non-living target returns false. Divides by sqrt of the distance as written (func_70032_d is already a distance).
- MeleeDefensiveWind: EntityLiving target gets upward velocity 0.5+0.5P; others return false.
- MeleeEnvironmentalWind (centred world effect at the hit point): item entities within radius 5Q+3 get pickup delay 0 and are collected by the player.
- MeleeOffensiveWind: living target pushed away from the player at speed 1+P, with +0.5 added to the vertical offset; non-living returns false.
- ProjectileDefaultWind: entity hit copies the projectile's horizontal x and z velocity to the target; tile hit nothing.
- ProjectileEnvironmentalWind (per tick): if the projectile's shooter is a player, item entities within horizontal P+1 and vertical Q+1 are collected by that player.
- ProjectileOffensiveWind: entity hit on a living target gives heavy heart, duration 100(2P+1)/(Q+1) (see int note), amplifier Q; tile hit nothing.
- SelfDefaultWind: extinguishes the player (Entity method func_70066_B, name not verified) and zeroes fall distance.
- SelfDefensiveWind: living non-player entities within radius 1.5P+1.5 get heavy heart for 200 ticks, amplifier Q.
- SelfEnvironmentalWind: living non-player entities within radius 1.5Q+1 of a point 0.7 below the player are pushed away from that point at speed 0.7+0.7P.
- SelfOffensiveWind: player's velocity set to the look vector times 1.5+0.4P; zeroes fall distance.
- ToolDefensiveWind (left click on entity): target's horizontal velocity += look (flattened, normalised) times 0.5(1+0.8P); vertical += that speed times (0.1+0.3Q); returns 0.
- ToolEnvironmentalWind (on block broken, server side only): item entities within 0.5 + P(P+1)/2 of the broken block's centre are collected by the player. Returns 0.
- ToolOffensiveWind (left click on entity): target gets heavy heart, duration 100(2P+1)/(Q+1) (see int note), amplifier Q; returns int 100(0.5Q+1)(P+1) x 0.85^C. The caller of that return value is not read.

## Impact bodies: Earth and Fire melee (impactEffects/earth, fire; part 1)
P = powerUpgrades, Q = potencyUpgrades. Melee bodies run on the centred hit point (onCenteredWorldEffect) or the target (entityEffect) or the look-direction strip (onWorldEffect). Block field_150480_ab (Fire defensive) name not verified.
- MeleeDefaultEarth (centred): every non-air block with no tile entity and breakable hardness in a cube of radius Q is turned into a falling block entity (EntityFallingBlock, same meta) at its position. The source block is not set to air in this body.
- MeleeDefensiveEarth (centred): from the player's look direction, a row of horizontal half-width Q+1 is swapped down column by column (BlockTeleposer.swapBlocks) for vertical depth int(2 + 0.5Q^2 + 0.5Q) blocks.
- MeleeEnvironmentalEarth (centred): in a cube of radius Q, each non-air block without a tile entity that has a dust form (SpellHelper.getDustForOre) drops that dust x3 as an item at the hit point, and the block is set to air.
- MeleeOffensiveEarth (centred): SpellHelper.smashBlock on every position in a cube of radius Q around the hit point.
- MeleeDefaultFire (entity): living target set on fire for 3P+3 seconds; non-living returns false.
- MeleeDefensiveFire (look strip): from the look direction, width Q+1 each side and length 5P+3 forward, starting one block ahead of the player's block, at heights feet-1 to feet+1 (3 layers), places block field_150480_ab on each air block.

## Impact bodies: Earth and Fire melee and tool (part 2; Earth tool digSurroundingArea and ToolOffensiveEarth#isMundaneBlock: see below)
- MeleeEnvironmentalFire (centred): SpellHelper.evaporateWaterBlock on every position in a cube of radius Q.
- MeleeOffensiveFire (entity): living target gets customPotionFireFuse (AlchemicalWizardry static field) for 20(7-P) ticks, amplifier Q; non-living returns false.
- ToolOffensiveFire (left click on entity): target set on fire for 3+4P seconds; returns int 10(1+P) x 0.85^C (the caller of that value not read).
- ToolDefaultFire (drops filter): each dropped item is replaced by its furnace-smelted result when one exists (FurnaceRecipes), else kept.
- ToolEnvironmentalFire (on block broken): in a cube of radius P around the broken block (offset one step back from the broken side), each block that is one of Blocks field_150351_n, field_150348_b, field_150347_e (vanilla names not verified) is replaced by block field_150353_l (name not verified) with chance 0.35+0.15Q; each one returns cost int 250(1-0.1P) x 0.85^C added to the return value, which is returned.
- ToolOffensiveEarth (drops filter): keeps only ItemBlock drops whose block is not in the static list mundaneList (Blocks field_150348_b, field_150347_e, field_150354_m, field_150351_n, field_150424_aL, field_150346_d; vanilla names not verified); other drops are removed.
- ToolEnvironmentalEarth (dig area, DigAreaEffect.digSurroundingArea): on a block hit, if the hit is not a block the method returns 0. Otherwise it breaks (breakBlock, DigAreaEffect method not read) every block in a box of horizontal half-width P on the two axes across the hit face and depth 2Q (2Q+1 layers including the hit layer) going into the block from the hit face (UP/DOWN faces extend down/up respectively; the four side faces extend along their axis). Returns 0.

## Cost classes without an impact body; CSE modifyParadigm (cse/*)
- Missing impact classes (checked against every class name in the decompile; none exists): ToolDefaultEarth, ToolDefensiveEarth, ToolDefensiveFire, ProjectileDefensiveWind, ToolDefaultWind. Only their CSE classes exist (cse/earth, cse/fire, cse/wind).
- What the game does then: the CSE's modifyParadigm runs on every cast whose paradigm matches, and it never adds an impact class. Nothing calls an impact body for these five, so the element of that effect is only its paradigm change, and its cost is still charged (getCostOfEffect of the CSE).
  - CSEToolDefaultEarth, CSEToolDefensiveEarth, CSEToolDefaultWind (tool paradigm only): set dig speed for one tool class (pickaxe, shovel, axe) from power enhancement (7, 9, 12, 16, 21, 27 for levels 0 to 5) and harvest level potency+2. So tool default and defensive Earth change digging, not a hit.
  - CSEToolDefensiveFire (tool paradigm only): crit chance +potency for "defFire", duration 1200 x power, tool string "Unbreaking" (power+1 numeral). No hit effect.
  - CSEProjectileDefensiveWind (projectile paradigm only): sets isSilkTouch on the projectile. So a Wind projectile defensive cast only makes block drops silk-touch; no impact body runs.
- CSE modifyParadigm in general: each CSE checks `instanceof` its paradigm and does nothing else for others. Projectile CSEs add an impact class with addImpactEffect(new <Impact>(power, potency, cost)), e.g. CSEProjectileDefaultEarth adds ProjectileDefaultEarth. Tool CSEs set tool dig speed, harvest level, crit, duration or tool strings on the SpellParadigmTool. Melee and self CSE bodies not read (the melee and self paradigm side is not read).

## Open questions
- Melee and self CSE modifyParadigm bodies not read; only the projectile and tool CSEs listed above.
- SoulNetworkHandler.syphonAndDamageFromNetwork (109-132): a network too short for the cost loses nothing, the caster loses cost/100 health (not in creative), and the spell still runs.
- Simple spell "energy" is the item's own store (EnergyItems); its capacity and the item registry are not read.
- Vanilla block and potion names behind SRG fields (field_150432_aD ice, field_76421_d slow, etc.) are not verified; the Java only gives the field names.
- Wind tool offensive returns a cost value (100(0.5Q+1)(P+1) x 0.85^C) that the table above gives as cost 0; the caller of that return is not read, so which one is charged is open.

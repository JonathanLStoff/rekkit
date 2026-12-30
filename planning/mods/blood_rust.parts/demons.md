# Blood Magic: demons, summons, meteors, demon village (outline)

Source: BloodMagic-1.7.10-1.3.3-17, root WayofTime.alchemicalWizardry. Numbers marked "not read" were not opened.

### Demon base (EntityDemon)
EntityDemon extends EntityTameable implements IDemon (common/entity/mob/EntityDemon.java). Ownership is vanilla tameable; ctors call setTamed(false). Drops a demon crystal when dropCrystal is set (func_70628_a, not read in full). Owner set in the summon path: not read.

### Summoned demons (common/entity/mob)
- Fallen Angel (FallenAngel, id 20): 0.3 speed, arrow attack 1.0 every 40 ticks, range 15.
- Lower Guardian (id 21): 0.3 speed, melee only (7-21 damage, throws the target up 0.4).
- Bile Demon (id 22): 0.2 speed, 1.3x2.0 size, melee and follow.
- Winged Fire Demon (id 23): speed 0.3, health 200 untamed, 100 tamed; ranged only (fire projectile, damage 20). It walks: field_70178_ae is the fire immunity flag, not flight.
- Small Earth Golem (id 24): 0.2x1.0, speed 0.4, health 10 untamed, 20 tamed; ranged only: mud projectile (damage 3, slowness III for 100 ticks) every 25 ticks within 15.
- Ice Demon (id 25): 0.5x2.0, speed 0.4, health 30 untamed, 50 tamed; ranged only: ice projectile (damage 3) every 30 to 50 ticks (longer with distance) within 15; each tick every water cell within 2 has a 25% chance to become ice.
- Boulder Fist (id 26): 0.8x1.2, speed 0.3, health 50 untamed, 60 tamed; melee only (7 damage, 6 tamed), leaps 0.4 at its target; wolf sounds. Its shot method is never called.
- Shade (id 27): 0.8x2.0, speed 0.3, health 100 untamed, 50 tamed; melee only (7 damage, 6 tamed); silent. Its shot method is never called.
- Elementals (ids 28-33, Air, Water, Earth, Fire, Shade, Holy): EntityElemental base, 100 max health, 0.3 speed, armour 10, silent, 1-3 experience; flies between waypoints within 16 blocks per axis (one push of 0.1 every 2-6 ticks, only when the way is free), stopped by blocks, no gravity or fall damage; inflictEffectOnEntity per element with a ghast shot's sound. Its task AI is off.
- Demon grunts (ids 34-43): EntityMinorDemonGrunt in demonHoard/demon (0.3 speed, arrow attack 1.0 per 40 ticks, collide 1.2, portal Int3). Fire, Wind, Ice, Earth and Guardian variants are registered; they differ in damage, hit effect and shot only; fire ones are fire immune, wind ones take no fall damage. From 5 blocks on a grunt stands within 15 and shoots every 40 ticks; nearer it chases a player at 1.2 and hits. Silent, wolf death sound.

### Projectiles (common/entity/projectile, ids 0-13)
Tracking range 128 (meteor 120), update rate 5 or 3. Fire, Ice, Explosion, Holy, WindGust, LightningBolt, Water, Mud, Teleport, EnergyBlast (base), BazookaMain and Secondary, BloodLight: one class each, hit effects not read. EntityMeteor extends EnergyBlastProjectile; onImpact runs the meteor paradigm.

### Demon summons (SummoningRegistry, AlchemicalWizardry init lines 1443-1577)
Each summon is registerSummon(helper, ring1, ring2, ring3, amountUsed=0, orbLevel). Level 4 for most, level 5 for Bile Demon and Winged Fire Demon. Ingredients use the essence variables (sanctus, aether, tenebrae, terrae, crepitous, crystallos, aquasalus, incendium, magicales). Full list in demons.json. LP cost is 0 in every registration. Orb level-to-name mapping (4 master, 5 archmage) is by item order, not read.
Lookup: SummoningHelperAW#getEntity maps the id to a class; unknown id gives EntityPig.

### Meteors (common/summoning/meteor)
MeteorRegistry.registerMeteorParadigm(stack, oreArray, radius) for diamond (default radius 5), stone (16), iron block (7), nether star (3). Radii come from BloodMagicConfiguration (meteor category). Ore arrays are config defaults in BloodMagicConfiguration.syncConfig (demons.json meteors; weight out of maxChance 1000). MeteorParadigm.createMeteorImpact (not read) uses MeteorParadigmComponent chances out of 1000.

### Demon village and portal (common/demonVillage)
- Start: TEDemonPortal#start and createParty. Party for a delay, 1 in 20 chance per tick, then an explosion of power 15 and initialize (TEDemonPortal#initialize, line 213).
- initialize: random DemonType, a 3x3 grid (border type 3, centre type 1), roadCooldown 10, houseCooldown 25, hoardCooldown 40, one road, then one tier-1 portal building (buildingStage 0).
- Tick (func_145845_h, line 259): lockdown timer down, incrementPoints/assignPoints, then either build stages 0-2 (createPortalBuilding) or, on cooldown: road (createRandomRoad), house (createRandomBuilding 0, tier), demon hoard (createRandomDemonHoard, while hoardList size is at most 100). When demonHouseCooldown exceeds tierCostList (1500) the tier rises.
- Chances: road 0.3, house 0.6, portal 0.5, hoard 0.8. Portal tick rate 1.0. Limits: limit 100, demonLimit 100.
- Roads: DemonVillagePath, constructFullPath(clearance); canGoDown true, tunnelling and bridges off. Road radius and block rules not read.
- Buildings: BuildingSchematic (name, door, tier, type, blockList of BlockSet, buildAll); DemonBuilding BUILDING_HOUSE 0 and BUILDING_PORTAL 1. Schematic contents not read.
- Hoards: DemonPacketRegistry.spawnDemons by name and DemonType, tier and guardian flag; packets (DemonHoardPacket, DemonPacketMinorGrunt) not read beyond their abstract methods.
- Demon chest: TEDemonChest extends TileEntityChest; on open it notifies its portal. DemonVillageLootRegistry.init: vanilla dungeonChest and pyramidDesertyChest contents plus base items 28 and 29 (1-2 each, weight 5). populateChest(tier) uses the one pool.

### Not read
Projectile hit effects, Winged Fire Demon and Small Earth Golem ranged attacks (func_82196_d), Lower Guardian AI, schematic contents, hoard packets, DemonType values beyond WIND and FIRE, grunt Guardian variant constructors.

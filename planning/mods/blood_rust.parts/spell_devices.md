# Blood Magic spell and alchemy devices (gap pass)

Gap pass over the devices of the spell and alchemy lanes that have tickets but no spec section. Java: `assets/decompiled/BloodMagic-1.7.10-1.3.3-17`. Numbers are from the methods named in each section. Items outside the list below are not read.

## Spell table (BlockHomHeart and TEHomHeart)

- Block `spell_table` (BlockHomHeart, a BlockContainer, registry `blockHomHeart`; tile entity TEHomHeart, registry `containerHomHeart`). Three icons: top, bottom, side. Which side uses which icon (func_149691_a, 42-51) not read.
- Activation (BlockHomHeart.func_149727_a, 53-74): ignored while the player is sneaking. Right-click while holding a BlankSpell (unbound_crystal) writes `xCoord`, `yCoord`, `zCoord` and `dimensionId` into that stack's NBT and returns true. Any other held item, or no item, returns false. No GUI opens.
- Binding is therefore the only way an unbound_crystal becomes bound: the crystal stores the heart's position and dimension and holds no spell itself. The spell comes from the altar next to the heart (below).
- Spell source (TEHomHeart.getSpell, 56-102): checks four horizontal neighbours at the heart's Y in this order: x-1, x+1, z-1, z+1. A neighbour counts only if it is a TEAltar, and only its slot 0 item is read. The first item that matches the spell registry wins. The heart holds no inventory and no spell of its own.
- Registry match (HomSpellRegistry.getSpellForItemStack, 15-34): walks the spell list in registration order. A block-item entry matches by block class and the same block; any other entry matches by item identity. First match wins.
- canCastSpell (12-14): always true.
- getCostForSpell (16-32): the spell's energy for the modified paradigm: 0 offensive ranged, 1 offensive melee, 2 defensive, 3 environmental. Returns 0 with no spell. getModifiedParadigm (104-124) reads the skull above the heart: skeleton 0, wither skeleton 1, zombie 2, creeper 3; a player head or no skull gives -1, which costs 0 and casts nothing.
- castSpell (34-54): runs the spell's right-click handler for the same paradigm and returns that spell's energy for it. Returns 0 with no spell. The heart itself draws no LP.
- LP path of a cast (BlankSpell.onItemRightClick, 50-70): if the player is sneaking or the owner check fails, nothing happens. If the heart is found and canCastSpell is true, the first syphon draws getCostForSpell from the soul network. Only if that syphon succeeds does the spell run: the second syphon draws the value castSpell returns, and its result is ignored. So a failed first syphon means the spell does not run. A failed second syphon cannot stop the spell, which has already run. The same paradigm value is drawn twice (cost, then castSpell's return). A fizz sound plays either way. The syphon itself (EnergyItems.syphonBatteries, 65-87) forwards to SoulNetworkHandler.syphonAndDamageFromNetwork on the server, which is not read.

### HomSpell trigger items (AlchemicalWizardry 1434-1442)

Each row is one `HomSpellRegistry.registerBasicSpell(new ItemStack(...), new Spell...())` call. Only ModItems.apprenticeBloodOrb is a mod item. The other eight triggers are vanilla items or blocks, named in the Note column.

| Trigger (Java) | Spell class | Note |
|---|---|---|
| Items.field_151033_d | SpellFireBurst | vanilla item `minecraft:flint_and_steel` |
| Blocks.field_150432_aD | SpellFrozenWater | vanilla block `minecraft:ice` |
| Blocks.field_150335_W | SpellExplosions | vanilla block `minecraft:tnt` |
| ModItems.apprenticeBloodOrb | SpellHolyBlast | mod item `apprentice_blood_orb`, in items |
| Items.field_151073_bk | SpellWindGust | vanilla item `minecraft:ghast_tear` |
| Items.field_151114_aO | SpellLightningBolt | vanilla item `minecraft:glowstone_dust` |
| Items.field_151131_as | SpellWateryGrave | vanilla item `minecraft:water_bucket` |
| Blocks.field_150343_Z | SpellEarthBender | vanilla block `minecraft:obsidian` |
| Items.field_151079_bi | SpellTeleport | vanilla item `minecraft:ender_pearl` |

- Lang names and sprites: not read. The vanilla triggers use the game's own sprites. The apprentice blood orb sprite is not read.
- Items missing from planning/mods/blood_magic.features.json: none of the mod's own trigger items. The eight vanilla triggers are not in items by design.

## Energy Blaster and Energy Bazooka

Both are EnergyItems. Ids: `energy_blaster` (EnergyBlast, registry `energyBlaster`, the unlocalised name is `energyBlast`) and `energy_bazooka` (EnergyBazooka).

- Activation (both): sneak right-click, or a right-click when the item is not owned by the player, toggles the active flag and stores `worldTimeDelay` = (world time - 1) mod 100 in the NBT. A plain right-click when inactive does nothing.
- Charge or cooldown: a delay counter. Blaster: 15 ticks after each shot. Bazooka: 150 ticks after each shot. Each tick (func_77663_a, 79-100 blaster, 93-114 bazooka) the delay counts down on the server.
- LP upkeep (both): every 100 world ticks, when the stored `worldTimeDelay` matches and the flag `isActive` is set and the player is not in creative, 50 LP is syphoned. If that fails, the item is set inactive. The per-shot cost is getEnergyUsed(), whose value is not read (defined in EnergyItems, not read).
- Shot (blaster, EnergyBlast.func_77659_a, 50-77): needs active, delay 0, and a successful syphon of getEnergyUsed() (creative skips it). On the server it spawns one EnergyBlastProjectile with the item's `damage` field (set in its constructor, lines 24-32, not read) and sets delay 15. Sound `random.bow`.
- Shot (bazooka, EnergyBazooka.func_77659_a, 50-91): same gates. Spawns one EntityEnergyBazookaMainProjectile with the item's `damage` field, sets delay 150, and pushes the player backwards: velocity = -(look vector) x 3.0 per axis, fall distance reset to 0. Sound `random.fizz`.
- Sprites: two fields, activeIcon and passiveIcon. Which one getIcon (41-48) returns is not read.
- The item's damage value is set to 0 every tick (func_77964_b(0)).
- Not read: the constructor values (damage, durability) and the tooltip (func_77624_a).

## Energy Bazooka projectile family

Base class EnergyBlastProjectile (extends Entity, see the spell projectile section for the shared body). Main bazooka: EntityEnergyBazookaMainProjectile. Secondary: EntityEnergyBazookaSecondaryProjectile.

- Main launch: the base constructor (shooter) sets speed 0.8 x 1.5 = 1.2 blocks per tick (plus a gaussian jitter of 0.0075), maxTicksInAir 600, projectileDamage = the damage argument. No gravity term in the base update.
- Main, block hit (onImpact(MOP), 49-62): explosion power 5.0, no env damage (flag false), then spawnSecondaryProjectiles, then it dies.
- Main, entity hit (onImpact(Entity), 65-79): the shooter takes 1.0 damage and it dies if the entity is the shooter after tick 3. Otherwise, if the entity is living, it spawns the secondaries. Then explosion power 5.0 and it dies.
- spawnSecondaryProjectiles (81-96): 20 secondaries at the main's position, each with damage 15. Each velocity axis is (rand - rand) x 0.5, so up to about ±0.5 per axis, not normalised. The shooter is copied to each.
- Secondary, damage: the damage field is set by its constructor to 15. An entity hit (onImpact(Entity), 335-346) deals `damage + d6()` (d6 at 348-350, not read), explosion power 2.0 with no env damage, and it dies. The shooter hit is as for the main (1.0 damage, dies after tick 3).
- Secondary, block hit (onImpact(MOP), 321-332): groundImpact(side) then explosion power 2.0 with no env damage at the hit. It does not die on the block hit.
- Secondary ricochet (ricochet, 392-451, private): flips the velocity axis of the hit face (sides 0/1 flip y, 2/3 flip z, 4/5 flip x) and adds 1 to ricochetCounter. When the counter passes getRicochetMax() (453-455, value not read), it is scheduled to die with 4 smoke particles per face.
- Secondary update (func_70071_h_, 124-238), life and gravity: not read.
- Secondary launch values (velocity set directly in the main; its own func_70186_c at 81-98): not read.

## Spell projectile bodies (fire, ice, explosion, holy, lightning, water, mud, teleport, wind)

All extend EnergyBlastProjectile (package common/entity/projectile). The shared body (func_70071_h_, 179-293):

- Speed 1.2 blocks per tick on launch, straight line, no gravity term. Life 600 ticks (maxTicksInAir), then it dies.
- Hit test each tick: a ray from the old to the new position against blocks (no collision flags), and entities whose box is grown by 0.3. The shooter counts only from tick 5 on. The nearest hit wins. A hit calls onImpact(MovingObjectPosition).
- A shooter hit after tick 3 (onImpact(Entity) in every subclass unless noted): the shooter takes 1.0 damage and the projectile dies.
- Base hit on a block: explosion power 0.1 at the hit, then it dies. Base hit on an entity: potion `field_76437_t` for 60 ticks at level 2 (vanilla potion, name not resolved), `doDamage(projectileDamage)`, explosion power 0.1, then it dies.

Per projectile (block hit, then entity hit):

- FireProjectile (block 51-72, entity 75-96): block hit sets each air cell in the 3x3x3 around the hit to fire (Blocks.field_150480_ab). Entity hit: sets the target on fire for 10 x projectileDamage seconds, sets the attacker, and if the target has no fire resistance and is not in fire, deals projectileDamage and clears its invulnerable time. Otherwise deals 1.0. Then a fire block at the hit position if that cell is air. Dies.
- IceProjectile (block 52-63, entity 66-85): block hit does nothing (empty branch). Entity hit: if the target is in water, 2 x damage and potion `field_76421_d` for 200 ticks at level 2. Else damage and the same potion for 100 ticks at level 1.
- WaterProjectile (block 46-57, entity 60-75): block hit does nothing. Entity hit: if in water, 2 x damage and Drowning (customPotionDrowning) for 80 ticks at level 1. Else damage and Drowning for 80 ticks at level 0. The shooter hit does no damage.
- WindGustProjectile (block 50-61, entity 64-75): block hit does nothing. Entity hit: the target's x and z velocity = projectile velocity x 0.25 x damage, its y velocity = 1.5.
- ExplosionProjectile (block 63-76, entity 79-89): block hit explosion power 2.0 with the flag `causesEnvDamage`. Entity hit: damage, then explosion power 2.0 with the same flag, then dies.
- HolyProjectile (block 50-61, entity 64-81): block hit does nothing. Entity hit: 2 x damage if the target is undead, else damage.
- LightningBoltProjectile (block 51-63, entity 66-84): flag `causeLightning`. Block hit with the flag spawns a lightning bolt at the hit. Entity hit with the flag spawns a bolt at the target. Without the flag, the entity takes damage.
- MudProjectile (block 66-77, entity 80-95): block hit does nothing. Entity hit: flag `doesBlindness` gives blindness (vanilla potion `field_76440_q`, not resolved) for 100 ticks at level 0. Without it, potion `field_76421_d` for 100 ticks at level 2. Then damage.
- TeleportProjectile (block 66-91, entity 94-119): flag `isEntityTeleport`. Block hit: when the flag is set, the shooter is an EntityPlayerMP in the same world, EnderTeleportEvent is not cancelled, the shooter dismounts and is moved to the event target (the hit point). Entity hit: with the flag, the same move of the shooter. Without it, SpellTeleport.teleportRandomly(target, 64.0).
- Not read: EntityBloodLightProjectile (a projectile in the same package, not in the spell list above). The constructor arguments the spells pass (damage, flags) are read in the spell classes, not here.

## Custom potion details (ids, colour, icon, bad flag)

The 17 custom potions are created in AlchemicalWizardry.java 1106-1123 as `new Potion...(id, isBad, colour).func_76399_b(0, 0).func_76390_b(name)`. Effects and logic are in alchemy.json (effects list). This section gives the registration values the effects table does not.

| id | Name | Class | Bad | Colour | Icon index | Default Potion ID |
|---|---|---|---|---|---|---|
| drowning | Drowning | PotionDrowning | true | 0 | (0,0) | 100 |
| boost | Boost | PotionBoost | false | 0 | (0,0) | 101 |
| projectile_protect | Whirlwind (unlocalised; the effect is Projectile Protection) | PotionProjectileProtect | false | 0 | (0,0) | 102 |
| inhibit | Inhibit | PotionInhibit | false | 0 | (0,0) | 103 |
| flight | Flight | PotionFlight | false | 0 | (0,0) | 104 |
| reciprocation | Reciprocation | PotionReciprocation | false | 16777215 (white) | (0,0) | 105 |
| flame_cloak | Flame Cloak | PotionFlameCloak | false | 0 | (0,0) | 106 |
| ice_cloak | Ice Cloak | PotionIceCloak | false | 0 | (0,0) | 107 |
| heavy_heart | Heavy Heart | PotionHeavyHeart | true | 0 | (0,0) | 108 |
| fire_fuse | Fire Fuse | PotionFireFuse | true | 0 | (0,0) | 109 |
| planar_binding | Planar Binding | PotionPlanarBinding | true | 0 | (0,0) | 110 |
| soul_fray | Soul Fray | PotionSoulFray | true | 0 | (0,0) | 111 |
| soul_harden | Soul Harden | PotionSoulHarden | false | 0 | (0,0) | 112 |
| deaf | Deafness | PotionDeaf | true | 0 | (0,0) | 113 |
| feather_fall | Feather Fall | PotionFeatherFall | false | 0 | (0,0) | 114 |
| demon_cloak | Demon Cloaking | PotionDemonCloak | false | 0 | (0,0) | 115 |
| amphibian | Amphibian | PotionAmphibian | false | 0 | (0,0) | 116 |

- Every class is a stub (constructor and func_76399_b only) except PotionSoulFray, which adds an override that clears curative items each tick (func_76394_a, 17-19) and returns true for every duration/level (func_76397_a, 21-23). Its effect is in alchemy.json.
- Ids are read from config with the defaults above (BloodMagicConfiguration 58-74). They are config values, so the port keeps them as named entries, not numbers.
- Deafness: the only use found is a client check (ClientEventHandler:31). Its action is not read.
- Demon Cloaking: the only references found are the declaration, registration and config id. No logic was found; the alchemy.json entry says the same.
- Amphibian: client water overlay check (ClientEventHandler:42) is in alchemy.json.

## Cores and plates

- Not read. The items Empty Core, Projectile Core, Self Core, Melee Core, Tool Core, Fire Core, Icy Core, Gusty Core, Earthen Core, Offensive, Defensive, Environmental, Power, Reduction and Potency Core, and the plates (Paradigm, Runic, Cracked Runic, Imbued Runic, Soul Runic, Unattuned Core, Input and Output Spell Cable), are not found as classes in common/items. Their behaviour, if any, is not read.

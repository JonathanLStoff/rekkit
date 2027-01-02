# Ferris Weaponry (Balkon's WeaponMod): technical specification

Every class is in `assets/decompiled/WeaponMod` unless a line says otherwise. The Java is obfuscated 1.2.5; vanilla names below were resolved from the 1.2.5 field order. Registry ids are `ferris_weaponry:<name>` for now. The port's decided name is **Ferris Weaponry**, id `ferris_weaponry` (`planning/mod-names.json`).

Sections 1 to 11 are the map; what each weapon and projectile does is in Part details (`entities`, `other`), read from the Java. Where they differ, Part details win.

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 8.6.0 (client) | Tekkit Classic | 1.2.5 | `assets/tekkit/client/mods/WeaponMod.zip` | `assets/decompiled/WeaponMod` (53 classes) |
| 8.6.0 (server) | Tekkit Classic | 1.2.5 | `assets/tekkit/mods/BalkonsWeaponMod1.2.5.jar` | `assets/decompiled/BalkonsWeaponMod1.2.5` |

- **Author**: Balkon, from the mod's own name; neither archive has a credits file.
- **Licence**: neither archive has a licence file (Q1).
- **What it is**: melee weapons in five materials, thrown weapons, guns that reload, dynamite, a cannon and a training dummy. 48 items, 12 entities, no blocks, no GUI, no world generation.
- Both archives report `1.2.5 v8.6.0`, so there is nothing to merge. The server jar has one class the client lacks, `WM_WarhammerCharge`, which keeps the warhammer's charge per player.

## 2. Systems

**Read or inferred.** 2.1, 2.5 (mining speed), 2.20, 2.21, the client side of 2.22, every number, name and recipe were read from the Java. What the other weapons and entities *do* (2.2 to 2.19) was inferred from names and then corrected from the part passes; the full numbers are in Part details.

- 2.1 Weapon stats and melee hits (`WM_EnumWeapon`, `WM_ItemWeaponMod`)
- 2.2 Projectile base (`WM_EntityProjectile`, `WM_WeaponDamageSource`)
- 2.3 Spears (`WM_ItemSpear`, `WM_EntitySpear`, `WM_RenderSpear`)
- 2.4 Halberds and stab mode (`WM_ItemHalberd`)
- 2.5 Battleaxes (`WM_ItemBattleAxe`)
- 2.6 Warhammers and the charged smash (`WM_ItemWarhammer`, `WM_WarhammerCharge`)
- 2.7 Knives (`WM_ItemKnife`, `WM_EntityKnife`, `WM_RenderKnife`)
- 2.8 Flails and the swinging ball (`WM_ItemFlail`, `WM_EntityFlail`, `WM_RenderFlail`)
- 2.9 Javelins (`WM_ItemJavelin`, `WM_EntityJavelin`, `WM_RenderJavelin`)
- 2.10 Reloadable weapons (`WM_ItemReloadable`, `WM_ReloadProgress`)
- 2.11 Musket, bayonet and rounds (`WM_ItemMusket`, `WM_EntityMusketBullet`, `WM_RenderMusketBullet`)
- 2.12 Blunderbuss and shot (`WM_ItemBlunderbuss`, `WM_EntityBlunderShot`, `WM_RenderBlunderShot`)
- 2.13 Crossbow and bolts (`WM_ItemCrossbow`, `WM_EntityCrossbowBolt`, `WM_RenderCrossbowBolt`)
- 2.14 Blowgun and poisonous darts (`WM_ItemBlowgun`, `WM_EntityBlowgunDart`, `WM_RenderBlowgunDart`)
- 2.15 Dynamite (`WM_ItemDynamite`, `WM_EntityDynamite`, `WM_RenderDynamite`)
- 2.16 Fire rod (`WM_ItemFireRod`)
- 2.17 Cannon and cannon balls (`WM_ItemCannon`, `WM_EntityCannon`, `WM_EntityCannonBall`, `WM_ModelCannon`, `WM_RenderCannon`, `WM_RenderCannonBall`)
- 2.18 Training dummy (`WM_ItemDummy`, `WM_EntityDummy`, `WM_ModelDummy`, `WM_RenderDummy`)
- 2.19 Explosions and knockback (`WM_Explosion`, `WM_PhysHelper`)
- 2.20 Dispensers fire ammunition (`mod_WeaponMod#dispenseEntity`)
- 2.21 Settings file (`WM_Properties`, `WM_WeaponStorage`)
- 2.22 Server to client packets (`mod_WeaponMod#receiveCustomPacket`)

### 2.1 Weapon stats and melee hits
Every weapon takes its numbers from one `WM_EnumWeapon` row and its tool material: durability = `durabilityBase + uses * durabilityMultiplier`, damage = `damageBase + material damage * damageMultiplier`, both cut to a whole number. A null material counts as wood. A hit costs `entityDamage` durability, a mined block `blockDamage`, and hits push with `WM_PhysHelper#knockBack` (gold adds 0.2, so the golden flail pushes too). The material's enchantability (15, 5, 14, 10, 22) has no effect: 1.2.5's table offers nothing for these items, and the port gives no `enchantable` component.

| Row | Durability | Damage | Mining speed | Knockback | Wear per hit / block |
|---|---|---|---|---|---|
| SPEAR | x1 | 3 + 2m | 1.0 | 0.2 | 1 / 0 |
| HALBERD | x1 | 5 + 2m | 1.5 | 0.6 | 1 / 2 |
| BATTLEAXE | x0.7 | 6 + 2m | 1.5 | 0.8 | 1 / 2 |
| WARHAMMER | x1 | 4 + 2m | 1.0 | 0.8 | 1 / 2 |
| KNIFE | x0.5 | 3 + 2m | 1.5 | 0.2 | 1 / 2 |
| FLAIL | x1 | 1 | 1.0 | 0 | 0 / 0 |
| FIREROD | 1 | 1 | 1.0 | 0 | 2 / 0 |
| MUSKET | x1 | 1 | 1.0 | 0 | 0 / 0 |
| NONE | 0 | 1 | 1.0 | 0 | 0 / 0 |

m is the material's damage: wood 0, stone 1, iron 2, diamond 3, gold 0. Damage is what the item returns (`getDamageVsEntity`), in half hearts, before the player's own 1.2.5 modifiers.

### 2.2 Projectile base
Shared flight, sticking in blocks, pick-up and saved data of everything thrown or shot; each weapon overrides `onEntityHit`, `onGroundHit`, `getGravity`, `getMaxArrowShake`.

### 2.3 Spears
Melee, and thrown on right-click when `can-throw-spear` is on (`WM_ItemSpear#a(aan, xd, yw)`).

### 2.4 Halberds and stab mode
Right-click switches a stab mode (`stabMode`) that changes the knockback, damage and mining speed, kept in the item object, not the stack (see Hazards).

### 2.5 Battleaxes
Slow heavy axe; mining speed doubles to 3.0 on logs, and it counts as the right tool for logs (`pb.J` only).

### 2.6 Warhammers and the charged smash
Mining speed is multiplied by material: wood 2, stone 3, iron 4, diamond 5, gold 2. Held for 25 ticks and let go, it makes a `superSmash`, then rests 30 seconds (`CHARGE_DELAY` 30000 ms). See 'Warhammer smash'.

### 2.7 Knives
Melee, and thrown on right-click when `can-throw-knife` is on.

### 2.8 Flails and the swinging ball
Right-click throws a ball that stays tied to its owner and swings back. The icon changes to the ball-less handle (index 96) while it is out. The hit's damage is the entity's (`weaponDamage`), not the item's 1.

### 2.9 Javelins
Drawn like a bow and thrown; stack of 16, crafted 2 at a time.

### 2.10 Reloadable weapons
The base of musket, bayonet, blunderbuss, crossbow and blowgun: held right-click reloads in steps when unloaded; loaded, right-click aims and letting go fires. Steps are 2 for the muskets, 1 for the others. It needs ammunition (`getAmmoItemId`) to start, and uses it when it fires. The original keeps progress per stack object in a static map; the port keeps it on the stack (a fix). See 'Reloading'.

### 2.11 Musket, bayonet and rounds
Fires musket rounds. The bayonet version hits as an iron knife (7) and has the iron knife's durability doubled (250). Made of a barrel and a gun stock.

### 2.12 Blunderbuss and shot
Fires several pellets of blunderbuss shot. Made of a barrel and a gun stock.

### 2.13 Crossbow and bolts
Fires crossbow bolts; icon 53 unloaded, 54 loaded. Its material is null, so it has no durability.

### 2.14 Blowgun and poisonous darts
Fires poisonous darts. Its material is null, so it has no durability.

### 2.15 Dynamite
Lit in the hand (`primed`, `fuse`), where it goes out by itself and never explodes; thrown (`throwDynamite`), it explodes after its fuse (`detonate`) unless water puts it out (`extinguished`). The setting `dynamite-block-damage` governs block damage.

### 2.16 Fire rod
A torch on two sticks that sets what it hits on fire for 12 to 14 seconds. Durability 1 and a hit costs 2, so it lasts one hit.

### 2.17 Cannon and cannon balls
Placed with the item as an entity the player loads (`loadCannon`, `handleReloadTime`) and shoots (`shootCannon`). It takes damage, can drop parts by chance (`dropItemWithChance`), and breaks from lightning, the only source of `isSuperPowered`, so no player ever has a powered one. The ball makes a crater (`createCrater`); the setting `cannon-block-damage` governs block damage.

### 2.18 Training dummy
A placed target entity that rocks and plays a sound when hit. No attacker of any kind wears it; damage without one (falls, blasts) does, until it breaks into leather.

### 2.19 Explosions and knockback
`createAdvancedExplosion` (small and big particles, block destruction switchable) and the custom `knockBack`.

### 2.20 Dispensers fire ammunition
See the table below.

Speed and spread are the last two arguments of `setArrowHeading`; the aim is the dispenser's facing with this upward part. The port fires in all 6 directions, straight up and down included (a fix: 1.2.5 dispensers only face sideways).

| Item | Up | Speed | Spread | Sound |
|---|---|---|---|---|
| musket round | 0 | 5 | 3 | explosion and thunder |
| javelin | 0.1 | 1.1 | 4 | bow |
| crossbow bolt | 0 | 5 | 4 | bow |
| poisonous dart | 0 | 5 | 4 | bow |
| dynamite | 0.1 | 1 | 4 | fuse |
| blunderbuss shot | `WM_EntityBlunderShot#fireFromDispenser` | | | old explosion |
| cannon ball or gunpowder | 0.1 | 2 | 2 | explosion and thunder at volume 8, flame |

A cannon ball fires only when the same dispenser also holds gunpowder, and gunpowder only when it holds a cannon ball: one of each is used. Otherwise the item drops as usual. Every other item, spears and knives included, drops as usual.

### 2.21 Settings file
The original's flat file `mods/weaponmod/weaponmod.properties`; in the port the table `[weaponmod]` with the same keys. On or off per weapon family (`spear`, `halberd`, `battleaxe`, `warhammer`, `knife`, `flail`, `javelin`, `musket`, `crossbow`, `blowgun`, `dynamite`, `firerod`, `cannon`, `blunderbuss`, `dummy`), plus `cannon-block-damage`, `dynamite-block-damage`, `can-throw-knife`, `can-throw-spear`. Everything defaults to true, and Tekkit ships it all on. Ammunition and parts follow their weapon; the bayonet needs both `musket` and `knife`; the gun stock needs `musket` or `blunderbuss`. The item and entity id settings are not ported.

### 2.22 Server to client packets
`wpnmodCannon` (entity id, loaded, loading, reload time), `wpnmodFireCann` (entity id: the shot's smoke and sound), `wpnmodFlail` (entity id, item id). `wpnmodCannon` also goes from client to server, with the rider's yaw and pitch; the server sends to all players. In the port this is synced entity data; no packets of its own unless a part writer finds one is needed.

## 3. Machines / devices

No blocks and no block entities. The cannon (2.17) and the training dummy (2.18) are entities.

## 4. Tools, armor, items

Every item is in section 6.1. Plain `WM_Item`s with no behaviour of their own: `musket_barrel`, `musket_round`, `crossbow_bolt`, `poisonous_dart`, `cannon_ball`, `blunderbuss_shot`, `blunderbuss_barrel`, `gun_stock`. No armor.

## 5. World generation & resources

None.

## 6. Complete registry

### 6.1 Items

Registered in `mod_WeaponMod#addWeapons`, named in `#registerWeapons`. The original id is Tekkit's (`assets/tekkit/client/mods/weaponmod/weaponmod.properties`). The sprite is the index in `gui/weaponmod/weapons.png`. Durability is the `setMaxDamage` value. The Java column ends with the original item name.

| Rekkit id | Name | Original id | Java | Sprite | Stack | Durability | Damage |
|---|---|---|---|---|---|---|---|
| `wooden_spear` | Wooden Spear | 30323 | `WM_ItemSpear spearWood` | 0 | 1 | 59 | 3 |
| `stone_spear` | Stone Spear | 30324 | `WM_ItemSpear spearStone` | 1 | 1 | 131 | 5 |
| `iron_spear` | Iron Spear | 30325 | `WM_ItemSpear spearSteel` | 2 | 1 | 250 | 7 |
| `diamond_spear` | Diamond Spear | 30326 | `WM_ItemSpear spearDiamond` | 3 | 1 | 1561 | 9 |
| `golden_spear` | Golden Spear | 30327 | `WM_ItemSpear spearGold` | 4 | 1 | 32 | 3 |
| `wooden_halberd` | Wooden Halberd | 30328 | `WM_ItemHalberd halberdWood` | 16 | 1 | 59 | 5 |
| `stone_halberd` | Stone Halberd | 30329 | `WM_ItemHalberd halberdStone` | 17 | 1 | 131 | 7 |
| `iron_halberd` | Iron Halberd | 30330 | `WM_ItemHalberd halberdSteel` | 18 | 1 | 250 | 9 |
| `diamond_halberd` | Diamond Halberd | 30331 | `WM_ItemHalberd halberdDiamond` | 19 | 1 | 1561 | 11 |
| `golden_halberd` | Golden Halberd | 30332 | `WM_ItemHalberd halberdGold` | 20 | 1 | 32 | 5 |
| `wooden_battleaxe` | Wooden Battleaxe | 30333 | `WM_ItemBattleAxe battleaxeWood` | 32 | 1 | 41 | 6 |
| `stone_battleaxe` | Stone Battleaxe | 30334 | `WM_ItemBattleAxe battleaxeStone` | 33 | 1 | 91 | 8 |
| `iron_battleaxe` | Iron Battleaxe | 30335 | `WM_ItemBattleAxe battleaxeIron` | 34 | 1 | 175 | 10 |
| `diamond_battleaxe` | Diamond Battleaxe | 30336 | `WM_ItemBattleAxe battleaxeDiamond` | 35 | 1 | 1092 | 12 |
| `golden_battleaxe` | Golden Battleaxe | 30337 | `WM_ItemBattleAxe battleaxeGold` | 36 | 1 | 22 | 6 |
| `wooden_warhammer` | Wooden Warhammer | 30338 | `WM_ItemWarhammer warhammerWood` | 48 | 1 | 59 | 4 |
| `stone_warhammer` | Stone Warhammer | 30339 | `WM_ItemWarhammer warhammerStone` | 49 | 1 | 131 | 6 |
| `iron_warhammer` | Iron Warhammer | 30340 | `WM_ItemWarhammer warhammerIron` | 50 | 1 | 250 | 8 |
| `diamond_warhammer` | Diamond Warhammer | 30341 | `WM_ItemWarhammer warhammerDiamond` | 51 | 1 | 1561 | 10 |
| `golden_warhammer` | Golden Warhammer | 30342 | `WM_ItemWarhammer warhammerGold` | 52 | 1 | 32 | 4 |
| `wooden_knife` | Wooden Knife | 30343 | `WM_ItemKnife knifeWood` | 64 | 1 | 29 | 3 |
| `stone_knife` | Stone Knife | 30344 | `WM_ItemKnife knifeStone` | 65 | 1 | 65 | 5 |
| `iron_knife` | Iron Knife | 30345 | `WM_ItemKnife knifeSteel` | 66 | 1 | 125 | 7 |
| `diamond_knife` | Diamond Knife | 30346 | `WM_ItemKnife knifeDiamond` | 67 | 1 | 780 | 9 |
| `golden_knife` | Golden Knife | 30347 | `WM_ItemKnife knifeGold` | 68 | 1 | 16 | 3 |
| `wooden_flail` | Wooden Flail | 30348 | `WM_ItemFlail flailWood` | 80 | 1 | 59 | 1 |
| `stone_flail` | Stone Flail | 30349 | `WM_ItemFlail flailStone` | 81 | 1 | 131 | 1 |
| `iron_flail` | Iron Flail | 30350 | `WM_ItemFlail flailSteel` | 82 | 1 | 250 | 1 |
| `diamond_flail` | Diamond Flail | 30351 | `WM_ItemFlail flailDiamond` | 83 | 1 | 1561 | 1 |
| `golden_flail` | Golden Flail | 30352 | `WM_ItemFlail flailGold` | 84 | 1 | 32 | 1 |
| `javelin` | Javelin | 30353 | `WM_ItemJavelin javelin` | 5 | 16 | - | 1 |
| `musket` | Musket | 30354 | `WM_ItemMusket musket` | 21 | 1 | 250 | 1 |
| `musket_bayonet` | Musket with Bayonet | 30355 | `WM_ItemMusket bayonet` | 22 | 1 | 250 | 7 |
| `musket_barrel` | Musket Barrel | 30356 | `WM_Item musket_iron_part` | 23 | 64 | - | - |
| `musket_round` | Musket Round | 30357 | `WM_Item bullet` | 24 | 64 | - | - |
| `crossbow` | Crossbow | 30358 | `WM_ItemCrossbow crossbow` | 53 | 1 | - | 1 |
| `crossbow_bolt` | Crossbow Bolt | 30359 | `WM_Item bolt` | 55 | 64 | - | - |
| `blowgun` | Blowgun | 30360 | `WM_ItemBlowgun blowgun` | 69 | 1 | - | 1 |
| `poisonous_dart` | Poisonous Dart | 30361 | `WM_Item dart` | 70 | 64 | - | - |
| `dynamite` | Dynamite | 30362 | `WM_ItemDynamite dynamite` | 7 | 64 | - | - |
| `fire_rod` | Fire Rod | 30363 | `WM_ItemFireRod fireRod` | 8 | 1 | 1 | 1 |
| `cannon` | Cannon | 30364 | `WM_ItemCannon cannon` | 85 | 1 | - | - |
| `cannon_ball` | Cannon Ball | 30365 | `WM_Item cannonBall` | 86 | 64 | - | - |
| `blunderbuss` | Blunderbuss | 30366 | `WM_ItemBlunderbuss blunderbuss` | 37 | 1 | 250 | 1 |
| `blunderbuss_shot` | Blunderbuss Shot | 30367 | `WM_Item blunderShot` | 39 | 64 | - | - |
| `blunderbuss_barrel` | Blunderbuss Barrel | 30368 | `WM_Item blunder_iron_part` | 38 | 64 | - | - |
| `training_dummy` | Training Dummy | 30369 | `WM_ItemDummy dummy` | 9 | 1 | - | - |
| `gun_stock` | Stock | 30370 | `WM_Item gunStock` | 6 | 64 | - | - |

Other sprites on the sheet: 54 the loaded crossbow, 96 the flail with its ball out.

### 6.2 Blocks

None.

### 6.3 Entities

Registered in `mod_WeaponMod#registerWeapons`. Tracking is the range and the update interval in ticks, as Forge was given them.

| Rekkit id | Original name | Java | Network id | Tekkit entity id | Tracking | Velocity sent |
|---|---|---|---|---|---|---|
| `spear` | Spear | `WM_EntitySpear` | 2 | 255 | 16 / 5 | yes |
| `knife` | Knife | `WM_EntityKnife` | 3 | 254 | 16 / 5 | yes |
| `javelin` | Javelin | `WM_EntityJavelin` | 1 | 251 | 16 / 5 | yes |
| `musket_bullet` | Bullet | `WM_EntityMusketBullet` | 5 | 250 | 8 / 5 | yes |
| `crossbow_bolt` | Bolt | `WM_EntityCrossbowBolt` | 6 | 248 | 8 / 5 | yes |
| `blowgun_dart` | Dart | `WM_EntityBlowgunDart` | 7 | 249 | 8 / 5 | yes |
| `dynamite` | Dynamite | `WM_EntityDynamite` | 8 | 252 | 16 / 5 | yes |
| `flail` | Flail | `WM_EntityFlail` | 4 | 253 | 16 / 2 | yes |
| `cannon` | Cannon | `WM_EntityCannon` | 9 | 247 | 32 / 16 | no |
| `cannon_ball` | CannonBall | `WM_EntityCannonBall` | 10 | 246 | 32 / 5 | yes |
| `blunder_shot` | Shot | `WM_EntityBlunderShot` | 11 | 245 | 8 / 5 | yes |
| `training_dummy` | Dummy | `WM_EntityDummy` | 12 | 244 | 32 / 16 | no |

## 7. Recipes

48 shaped recipes, all in `mod_WeaponMod#registerWeapons`; no smelting, no machine recipe types. A space is an empty slot and `/` parts the rows. Materials (`#` in the first six rows): any planks, cobblestone, iron ingot, diamond, gold ingot. Planks, logs and wool match every kind, so use tags.

| Makes | Count | Grid | Key |
|---|---|---|---|
| 5 spears, one per material | 1 | `  # /  X  / X  ` | X stick, # material |
| 5 halberds, one per material | 1 | ` ## /  X# / X  ` | X stick, # material |
| 5 battleaxes, one per material | 1 | `### / #X# /  X ` | X stick, # material |
| 5 warhammers, one per material | 1 | `#X# / #X# /  X ` | X stick, # material |
| 5 knives, one per material | 1 | `#X` | X stick, # material |
| 5 flails, one per material | 1 | `  O /  XO / X #` | X stick, # material, O string |
| `javelin` | 2 | `  # /  X  / X  ` | X stick, # flint |
| `musket_bayonet` | 1 | `#X` | # musket, X iron knife |
| `musket` | 1 | `# / X` | # musket barrel, X gun stock |
| `musket_barrel` | 1 | `XX# /   X` | X iron ingot, # flint and steel |
| `musket_round` | 8 | `X / # / O` | X iron ingot, # gunpowder, O paper |
| `crossbow` | 1 | `O## / #X  / # X` | O bow, # iron ingot, X any planks |
| `crossbow_bolt` | 4 | `# / X` | # iron ingot, X feather |
| `blowgun` | 1 | `X   /  X  /   X` | X sugar cane |
| `poisonous_dart` | 4 | `# / X / O` | # stick, X cactus, O feather |
| `dynamite` | 2 | `# / X / X` | # string, X gunpowder |
| `fire_rod` | 1 | `#   /  X  /   X` | # torch, X stick |
| `cannon` | 1 | `XX# /   X / XXO` | X iron ingot, # flint and steel, O any log |
| `cannon_ball` | 4 | ` X  / XXX /  X ` | X `minecraft:stone`, not cobblestone |
| `blunderbuss` | 1 | `# / X` | # blunderbuss barrel, X gun stock |
| `blunderbuss_barrel` | 1 | `X   /  X# / X X` | X iron ingot, # flint and steel |
| `blunderbuss_shot` | 8 | `X / # / O` | X gravel, # gunpowder, O paper |
| `gun_stock` | 1 | `XX#` | X stick, # any planks |
| `training_dummy` | 1 | ` U  / XOX /  # ` | U any wool, X wheat, O leather chestplate, # stick |

The port's recipes also take a worn musket, iron knife and flint and steel (a fix).

Vanilla overlap to check: vanilla's spears are believed to use this same diagonal grid (Q2). No grid here was compared with the 26.4.1 recipe files.

## 8. Hazards

- Cannon balls, dynamite and `WM_Explosion` break blocks, unless `cannon-block-damage` / `dynamite-block-damage` are off. Lit dynamite never explodes in the hand. The warhammer's smash breaks none.
- Fire rod: fire, as 2.16.
- **Shared state, fix**: the item objects hold per-player state in fields: the halberd's `stabMode`, the flail's `ball` and `flailThrown`, dynamite's `primed`, `fuse` and `ep`, the client warhammer's static charge. Fields on an item object are shared by every player. The port keeps it per stack or per player.
- **Leak, fix**: `WM_ReloadProgress.itemStacks` is a static map keyed by stack objects (`cleanList` prunes it). The port keeps reload progress on the stack, so it also survives a save.
- **Desync, fix**: the server sends the cannon's shot on `wpnmodFireCann`, the client listens for `wpnmodFirecannon`, so remote players never get the smoke and sound of a shot. The port sends them to everyone near.
- **Crash, fix**: `dispenseEntity` reads `musketBullet`, `javelin` and the rest without a null check, so with the musket turned off any dispenser that fires anything crashes (another weapon off: whenever the checks reach it).
- Uncapped entities (blunderbuss pellets, dispensed bullets) need the project's entity and velocity guard (`planning/classic-bug-policy.md`). Everything else stays as the original.

## 9. Hooks needed

`mod_api` (Horizon 26.4.1), in `mods/ferris_weaponry/hooks`; declarations in `horizon/crates/horizon-mod-vocab/src/hooks/` and `.../src/host/`. Picked by name from those folders; signatures were not read.

| mod_api | Feature |
|---|---|
| `ItemPart` per weapon: `use_item`, `living_entity_use_item_tick`, `release_using` | throwing, drawing, reloading, stab mode, charging |
| `item_attack`, `item_attribute_modifier`, `item_durability_cancel` | melee damage, knockback, wear per hit (2.1) |
| `inventory_tick` | dynamite's fuse in hand, fire rod, flail out |
| `item_model_property` / `item_model_select_property` | loaded crossbow, flail without its ball |
| `get_arm_pose`, `render_hand` | bow-like aiming poses |
| `EntityPart`, `general_entity_tick` | the 12 entities |
| `entity_interact`, `entity_start_riding`, `entity_struck_by_lightning` | loading, using and lightning on the cannon and dummy |
| `register_entity_renderers`, `register_layer_definitions` | the cannon and dummy models, the flail, the projectiles |
| `dispense_item` / `dispense_method` | 2.20; gunpowder is a vanilla item, so return early unless a cannon ball is in the dispenser |
| `level_explode`, `level_send_particles`, `explosion_*` | 2.19 |
| `mod_configs` (`register_configs`, `config_loading`, `config_reloading`) | 2.21 |

No engine gap is known yet, but `hurt_enemy` does not hear hits on players (Q-O5). To prove early: a tethered entity (the flail) whose owner is synced, and the cannon if its interact method mounts the player.

## 10. Uses from rekkit_core

- `util`: `TickTimer` (reload, fuse and charge delays) and `XorShift64` (spread).
- `hooks`: the `HorizonNativeMod` trait.
- Nothing from energy, inventory, fluid, side, grid, frequency or multiblock. Nothing is missing.

## 11. Open questions

- **Q1**: no licence or author file in either archive.
- **Q2**: Minecraft 26.4.1 has its own spears and crossbow, with the same names and, it is believed, the same spear grid (check the 26.4.1 recipe files). The map keeps Balkon's (`not_vanilla`) with the original recipes. Someone has to decide how a player gets both: which recipe wins, or a changed grid.
- **Q3**, answered: the server's `WM_WarhammerCharge` was read; see 'Warhammer smash'.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### entities

### Projectile flight
`WM_EntityProjectile#J_`, `#setArrowHeading`, `#onGroundHit`, `#bounceBack`. The base of ten of the twelve entities (all but the cannon and the training dummy). Box 0.5 x 0.5, no shadow.
- **Launch**: normalise the direction, add gaussian * 0.0075 * spread to each axis, multiply by speed. A living shooter's shot starts at eye height - 0.1, moved 0.16 to its side: x - cos(yaw) * 0.16, z - sin(yaw) * 0.16. The shooter's own velocity is not added.
- **Each tick in flight**, in order: raytrace blocks along the motion (liquids do not stop it); search entities in the box stretched by the motion and grown by 1.0, each target's box grown by 0.3, nearest wins over the block; the shooter can be hit from flight tick 5; act on the hit; move by the motion; multiply the motion by drag; subtract gravity from y. Drag 0.99 and gravity 0.05 unless the entity says otherwise; in water drag is 0.8 for every kind, with 4 bubbles a tick.
- **Aim**: it turns to its motion, 0.2 of the way each tick, unless `aimRotation` is off (bullet, pellet, dynamite, a knife in the air).
- **Default entity hit, and a hit the target refuses**: bounce back, motion * -0.1, yaw + 180, flight ticks to 0.
- **Default ground hit**: stop 0.05 short of the hit point, remember the block, stick, shake for the kind's shake ticks, play its hit sound.
- **Stuck**: removed after 200 ticks when a player shot it, 800 otherwise. In creative a bullet, a pellet and a cannon ball still count as the player's; a spear, knife, javelin, bolt and dart do not. If the block changes, it comes loose with each motion axis * random 0 to 0.2, and both counters restart.
- `isCritical` leaves 2 crit particles a tick. Only a javelin (set by `WM_ItemJavelin`) and a powered cannon ball have it.

### Projectile pick-up and saving
`WM_EntityProjectile#a(yw)`, `#b(ady)`, `#a(ady)`.
- Picked up on touch by any player when it is stuck, has stopped shaking, was shot by a player, has a pick-up item and the inventory has room. Always (no chance). `random.pop`, volume 0.2.
- Dispensed ones are not a player's, so they never can be picked up and stay 800 ticks.
- Saved: stuck block position, id and state; stuck, shake, player's, critical, been in ground. Not saved: shooter and the tick counters.
- **Bug, port right**: it is written as `beenInGround` and read as `beenInGrond`, so that flag is lost (a stuck knife would spin again when knocked loose after a reload). The block id is saved as a byte.

### Weapon damage source
`WM_WeaponDamageSource`. Type `weapon`: indirect, projectile damage, caused by the shooter; with no shooter (a dispenser) the projectile is both. A `weapon` damage type (data file) in `#minecraft:is_projectile`, with a death message. Vanilla 1.2.5 defines knockback and the hurt cooldown; no projectile class touches them. No enchantment reaches a projectile.

### Musket bullet entity
`WM_EntityMusketBullet`, `WM_RenderMusketBullet`. Speed 5.0, spread from the gun; drag 0.98; gravity 0 at speed 3 or more, else 0.07.
- Damage 25 - ticks in the air, the tick of the hit counted: 24 at most, at least 1. Gone after any entity hit, also a refused one.
- Trail: above speed 2, 15 `explode` puffs spread along the tick's motion; stuck, 1 in 4 a tick to smoke.
- **Ricochet** (`#onGroundHit`): off stone-like blocks each motion axis * (0.5 - random); off iron-like blocks the hit axis is reversed and all motion * 0.6. Both play `note.hat` (volume 2, pitch 0.4 to 0.8). Any other block: it sticks, silently. It breaks nothing.
- **Bug, port right**: the iron ricochet puts the bullet at the block's corner instead of the hit point.
- Cannot be picked up. Drawn from `musket_bullet.png` (16x16, the 5x5 corner): six 2x2 quads crossed at 90 degrees, scale 0.07.

### Blunderbuss shot entity
`WM_EntityBlunderShot`, `WM_RenderBlunderShot`. Ten pellets a shot (`#fireSpreadShot`, `#fireFromDispenser`), speed 5.0, spread 15; drag 0.99; gravity 0 at speed 2 or more, else 0.04.
- Damage 25 - the distance from where it was fired to the target's feet, rounded down, 1 to 20. Gone only if the target takes it; a refused pellet flies on. The hurt cooldown therefore refuses most of the ten.
- Gone on its 5th tick in the air (about 25 blocks); a stuck one stays 200 or 800 ticks.
- Same ricochet as the bullet (and the same corner bug). No pick-up.
- **Bug, port right**: the start position is not saved; after a reload the distance is from 0, 0, 0.
- Drawn as the bullet at scale 0.04, with a 1 px tracer line (1.0, 1.0, 0.8) from its position to its last one. **Bug, port right**: the line is drawn in world coordinates, so it shows in the wrong place.

### Crossbow bolt entity
`WM_EntityCrossbowBolt`, `WM_RenderCrossbowBolt`. Speed 4.0, spread from the crossbow; drag 0.99, gravity 0.05, shake 4.
- Damage: its real speed * 4 rounded up: 16 or 17 from a crossbow (the spread changes the speed a little), 18 to 23 from a dispenser (speed 5). Taken: adds an arrow to the target's body, `random.bowhit` (pitch 2 to 3), gone. Refused: bounces.
- Gives back 1 crossbow bolt.
- `crossbow_bolt.png` (32x32): four fins 10 long and 4 high (u 0-16, v 0-5) and a 4x4 tail (u 0-5, v 5-10), scale 0.05625, turned 45 degrees on its axis.
- Vanilla's crossbow shoots vanilla arrows; this one is a different entity, and vanilla's crossbow does not take it (Q-E1).

### Blowgun dart entity
`WM_EntityBlowgunDart`, `WM_RenderBlowgunDart`. Speed 3.0 * the blowgun's draw f (at most 1) with spread 1, from a dispenser 5 with spread 4; drag 0.99, gravity 0.03, shake 4.
- Damage 1. Taken: Poison I and Slowness I for 160 ticks, `random.bowhit` (pitch 3 to 6), gone. Refused: bounces, no effects.
- Gives back 1 poisonous dart.
- `blowgun_dart.png` (32x32), as the bolt with fins 8 long and the tail 3 back.

### Thrown spear entity
`WM_EntitySpear`, `WM_RenderSpear`. Carries the thrown stack. Speed 0.6, spread 3; drag 0.99, gravity 0.05, shake 10.
- Damage: the stack's own melee damage. Taken: `random.bowhit` (pitch 0.77 to 1.1), 1 durability; it breaks and is gone only when that goes past the maximum (a hit that wears it to exactly the maximum leaves it), else it stays, motion random within 0.1 on each axis, and drops at the target's feet. Refused: bounces.
- Gives back the same stack, wear kept. Saves it (`thrownItem`).
- `spear.png` (32x32): a shaft 28 long and 4 high (u 0-32, v 0-5), end cap 4x4 (u 0-5, v 5-10), scale 0.05625, turned 45 degrees. One texture for all five materials.
- **Crash, fix**: saved without a stack, it dies on its next hit; the port discards it on load.
- Vanilla 26.4.1's spear is a jab and charge weapon and is never thrown, so there is no vanilla entity it overlaps, only the item name (Q-E1).

### Thrown javelin entity
`WM_EntityJavelin`, `WM_RenderJavelin`. Speed 1.1 * the draw, spread 3; drag 0.99, gravity 0.03, shake 10.
- Damage: speed * 3 rounded up; critical: n * 3 / 2 + 2 in whole numbers. Taken: the spear's hit sound, gone. Refused: bounces.
- Stuck in the ground it gives back 1 javelin. Drawn exactly as the spear, with `spear.png`.

### Thrown knife entity
`WM_EntityKnife`, `WM_RenderKnife`. Carries the thrown stack. Speed 0.8, spread 3; drag 0.99, gravity 0.03, shake 4.
- Damage as the spear's, but 2 durability a hit (it breaks only when that goes past the maximum) and no hit sound. Then it drops, as the spear does.
- In the air, until it has first touched ground, it spins 70 degrees of pitch a tick and whirs: `random.bow`, volume 0.6, falling pitch, on tick 4 and every 3 after. Water ends the spin and the whir.
- Gives back the same stack. Saves it.
- `knife.png` (32x32): shaft 16 long and 4 high (u 0-16, v 0-5), cap 1 from its end (u 0-5, v 5-10), scale 0.05625. One texture for all five materials.

### Flail ball entity
`WM_EntityFlail`, `WM_ItemFlail`. Thrown at 0.75, spread 3, from eye height - 0.4; drag 0.99, gravity 0.03; `random.bow`, volume 0.5.
- Damage 4 + 2 * the material's damage: wood 4, stone 6, iron 8, diamond 10, gold 4, as the owner's melee attack (mob or player damage, not `weapon`). Taken: `damage.hurtflesh`, then it is pulled back. Refused: motion * -0.8. It never leaves on a hit and costs no durability; the throw costs 1.
- **Tether** (`#returnToOwner`): the point it hangs from is 2 blocks ahead of the owner, 27 degrees to the side, 0.4 above the feet. It flies free while swinging. 2.5 to 3 blocks from that point the swing ends and the pull starts at once; beyond 3 it is put at the point. Once the swing is over its motion each tick is the offset to that point * 0.2 * the distance, so it orbits and trails the owner.
- It never sticks: any block it lands in lets go next tick. No pick-up, and no time limit in the air; the ticks it lies in a block still count, and at 200 it is gone.
- Gone when the owner holds another kind of item (another flail of the same kind keeps it), or uses the flail again (which throws a new one).
- **Fix (item state)**: the item class keeps the ball and the thrown icon in fields shared by everyone. The port keeps the ball's owner on the ball, and "thrown" on the owner; one ball a player.
- **Fix (leak)**: with no owner (logged out, dead, reloaded) it falls and lies forever: only the damage byte is saved. The port does not save the ball, and discards it when its owner is gone.

### Flail ball and chain drawing
`WM_RenderFlail#func_154_a`. `flail.png` (32x32) at scale 0.15: four quads 16 long and 4 high (u 0-16, v 0-5) and a 4x4 cap (u 0-5, v 5-10), tinted: wood (0.6, 0.4, 0.1), stone (0.5, 0.5, 0.5), iron none, diamond (0, 0.8, 0.8), gold (1, 0.9, 0). Shadow 0.2.
- Chain: a black line of 16 pieces from the ball (y + 0.25) to the hand, sagging: height at t is dy * (t * t + t) / 2.
- Hand: first person (-0.5, 0.03, 0.8) turned with the view and the swing; third person 0.35 to the side, 0.85 ahead, 0.45 below the eyes of the body's yaw. **Bug, port right**: the choice follows the watcher's own camera, so another player's chain hangs wrong in first person. The first-person offset is only for the owner's own view.
- The original also draws a camera-facing quad left from the fishing bobber it was copied from; its pixels in `flail.png` are transparent, so nothing shows and the port leaves it out.

### Dynamite entity
`WM_EntityDynamite`, `WM_RenderDynamite`. Thrown at 0.7, spread 4, with the item's remaining fuse (dispensed: 20 to 49 ticks); drag 0.99, gravity 0.05. Pitch turns 50 degrees a tick in the air; it lies flat once down.
- **Fuse**: counts down every tick, one smoke a tick; at 0 it explodes with power 2, no fire, and is gone. Blocks break only with `dynamite-block-damage` on; entities are hurt either way.
- **Bounces**: on a top face it stays, with x and z * -0.2. Off any other face, x and z * -0.2, `random.fizz` and it flies on. On an entity: 2 damage, `random.fizz`, and each motion axis * random 0 to 1; it does not explode on contact.
- **Water** puts it out for good: `random.fizz`, 8 puffs, no more smoke, no explosion. It stays as a dud and goes after 800 ticks, also a player's.
- It can never be picked up, lit or not: it is never marked as a player's.
- **Crash, fix**: the fuse is saved as a byte and read as a short, which fails on load in 1.2.5. The port saves both fuse and "out", and carries on.
- `dynamite.png` (32x32), shaped as the knife (shaft 16, cap 1 from the end, scale 0.05625). Shadow 0.2.

### Cannon ball entity
`WM_EntityCannonBall`, `WM_RenderCannonBall`. Starts 1.4 above the cannon's foot, 1.2 ahead along the rider's look and 0.16 to the side. Speed 2.0, spread 2 (powered: 4.0 and 0.1); drag 0.97, gravity 0.03. Above speed 1 it leaves 7 smokes a tick.
- Entity in its way: 30 damage, `damage.hurtflesh`; it flies on through. The port's ball never hits its shooter, and its blast spares the shooter and the cannon they ride.
- **Crater** (`#createCrater`): on touching ground out of water it explodes with power 2.5 (powered 5), no fire, and is gone. The blast is centred where the ball was before the tick it hit in (0.05 back), not at the wall. Blocks break only with `cannon-block-damage` on.
- Under water it does not explode: it lies there, and gives back 1 cannon ball if a player shot it; one that came down in water can be taken after 7 ticks.
- A cube 0.7 wide with the whole of `cannon_ball.png` (16x16) on each face. Shadow 0.5.

### Cannon: loading and firing
`WM_EntityCannon#c`, `#loadCannon`, `#handleReloadTime`, `#shootCannon` (server jar), `#shootEffects`. States: empty, loading, loaded.
- **Load**: right-click with a cannon ball while empty takes 1 gunpowder and 1 cannon ball from the inventory (creative too) and loads for 100 ticks. `tile.piston.in` with 80, 70 and 60 ticks left, `random.breath` with 40 left. Without gunpowder the click gets on instead. Anyone may load, also with somebody else riding.
- **Fire**: the rider holds jump. One ball, state back to empty. Not loaded: nothing.
- **Shot**: `random.explode` and `ambient.weather.thunder` at volume 8, 10 smokes at the muzzle, the rider's view kicks 10 degrees (down when the pitch is above 0, else up, so also up at pitch 0), and the cannon takes 2 damage, so it rocks. It does not roll back. The smoke is ten puffs 0.85 ahead of the cannon's middle, 0.5 to 1.0 up, drifting 0 to 0.1.
- **Fix**: loading and its timer are not saved, so a reload loses the ball and the powder. The port saves both.
- **Fix**: a shot with no rider crashes the ball's constructor. The port fires only for a rider.

### Cannon: riding and aiming
`WM_EntityCannon#c`, `#i_`, `#J_`. Any other right-click gets on; again gets off. One rider; refused while another player rides.
- It takes the rider's yaw and pitch at once; only the drawing follows half the way each tick. No limit on the aim; only the drawn barrel stops at 0.25 rad down.
- The rider sits 0.85 behind the middle, 0.15 up. Falling (motion below -0.1) or the rider's death throws them off.

### Cannon: damage, drops and movement
`WM_EntityCannon#a(md, int)`, `#dropItemWithChance`, `#J_`, `#e`, `#a(d)`. Box 1.5 x 1.0, solid, not pushed by touching. Shadow 1.0.
- Each hit adds damage * 5; the sum falls by 0 or 1 at random a tick. Above 100 it breaks and the rider gets off. A bare hand (5 a hit) therefore has to hit well under every 10 ticks to break it. The rider's own projectiles do nothing to it.
- **Drops**: broken by a hit under 3 (a hand, most tools' weakest) and not `DamageSource#k` (read as fire; the vanilla class is not in our archives): the cannon. Else 6 iron ingots, 1 flint and 1 log, each rolled alone. Loading or loaded: also a cannon ball and 1 gunpowder. Each roll is certain up to 10 damage, then 10 / damage. The port always gives back the ball and the gunpowder, however hard the last hit (no item loss).
- **Movement**: falls 0.1 faster each tick with x, z * 0.9; on the ground x, z * 0.1. A fall costs 2 damage for each whole block of its fall distance, which counts nearly twice (its own sum and vanilla's): it stands after 5.5 blocks and breaks from a longer fall. Water clears the distance. It clears snow layers under its four corners and pushes creatures aside.
- **Lightning**: 100 damage first, then "powered". The damage always breaks it, so a powered cannon exists only through saved data (Q-E3). Powered flickers brighter and shoots the powered ball.
- Vanilla arrows and tridents hurt it: ceil(speed * base damage), a critical one adds a random part, a trident 8. It pushes boats and minecarts aside as well as creatures.
- **Fix**: a cannon saved in the middle of loading goes on loading; the original lost the ball and powder.
- **Crash, fix**: an arrow from a dispenser has no shooter and the rider check fails on it.
- Saved: loaded and powered.

### Cannon model
`WM_ModelCannon`, `WM_RenderCannon`. `cannon.png` is 128x64 for a 64x32 layout (double resolution). Boxes as texture offset; origin; size; inflate; pivot:
- barrel 0,14; -4,0,-16; 6,6,12; 4; 0,9,1, turned about x by max(-pitch / 120, -0.25) rad
- bottom 0,1; 0,0,0; 12,1,12; 1; -7,-1,-5
- frame 24,19; 0,0,0; 2,2,2; 1; -2,2,0
- seat bottom 6,5; 0,0,0; 10,1,8; 1; -6,8,8
- seat frame 36,19; 0,0,0; 2,1,12; 1; -2,6,0

Drawn at y - 0.4, turned 180 - yaw, y up, scale 1/16. With `t` = ticks left of the 10 after a hit and `d` = the damage sum, it rocks about z by sin(t) * t * d / 50 degrees, side changing each hit. Powered: 1 in 10 a frame it switches between normal and 1.5 times as bright. **Bug, port right**: that switch is shared by all cannons.

### Training dummy entity
`WM_EntityDummy`. Box 1.5 x 1.9, solid. 50 durability. Shadow 1.0.
- A hit above 0 rocks it for 10 ticks; the rocking sum is damage * 5, at most 50, falling 1 a tick.
- **Hits by a creature, player or any projectile never wear it down**, only a sound: `step.cloth` or `step.wood`, volume 0.7. Only damage with no attacker (falls, explosions without one, fire) costs durability: its whole amount. Lightning is 5 damage and 8 seconds of fire (1 a second); fire goes on for 8 seconds after the contact, lava 15. At 0 it drops leather: 0 to 7, each piece less likely.
- Balkon's projectiles: faster than 0.5, motion * 0.1 and the sound; slower, they are knocked to a random motion within 0.5 on each axis. It answers "not hurt", so they then bounce by their own rule and can be picked up; bullets are gone.
- Right-click with an empty hand or anything but a Balkon weapon, sword or bow takes it down: 1 training dummy.
- Falls 0.05 faster each tick, straight down; a fall costs 1 durability for each whole block of its fall distance, which counts nearly twice, so about 25 blocks break it; water clears the distance, as for the cannon. Clears snow and pushes creatures as the cannon.
- Vanilla arrows rock it and sound, with no wear.
- **Fix**: its wear is saved; the original forgot it on reload (durability back to 50).
- The sound's pitch divides by a random number that can be near 0; the port caps it at 2.

### Training dummy model
`WM_ModelDummy`, `WM_RenderDummy`. `dummy.png` 64x32. Boxes as texture offset; origin; size; inflate; pivot:
- left arm 0,24; 0,0,0; 10,4,4; 0; 6,18,-2
- right arm 0,24; -10,0,0; 10,4,4; 0; -6,18,-2
- body 40,0; 0,0,0; 6,8,6; 3; -3,11,-3
- inside 40,14; 0,0,0; 6,8,6; 2; -3,11,-3
- head 0,0; -5,0,-5; 6,6,6; 2; 1.5,25,1.5
- stick 24,0; 0,0,0; 4,10,4; 0; -2,0,-2

Placed, turned and rocked as the cannon.

### Mod explosion
`WM_PhysHelper#createAdvancedExplosion`, `WM_Explosion#doExplosionB`. Vanilla's blast (same hurt, same block list) with switches for small particles, big particles and breaking blocks. `random.explode` volume 4, one huge puff, an `explode` and a `smoke` a block. Broken blocks drop 3 in 10; the port follows the engine's own rule for blasts. Its fire switch does nothing. Dynamite uses vanilla's own blast when its blocks break and this one when they do not; cannon balls always use this one.

### Weapon knockback
`WM_PhysHelper#knockBack`. Stops the target, then pushes it by k away from the attacker and 0.4 up; the upward push is never more than 0.4. A sprinting player adds 2.5 * k ahead first (0.25 * k up is lost to that cap); the port does not apply this extra. No entity uses it; the weapons do (`items` pass).

### Entities on Horizon
Read from `horizon/crates/horizon-mod-vocab/src` (declarations only, nothing run):
- **Types**: `declare_general_entity`, one each, tracking 8 to 16 blocks = 1 chunk, 32 = 2, with the intervals of 6.3. The flail `NoSave`. Cannon and dummy `set_general_entity_pickable` and `_collidable`. Vanilla's arrow and thrown types do not fit (`SpawnBody::Thrown` is not backed), so all ten projectiles are general entities.
- **State**: `entity_part_with_state`, ticked in `general_entity_tick`. What the client draws (flail material and owner, cannon powered and pitch, rocking) needs an attachment with `sync: true` (`mods/gravrust_gun/hooks/src/flying_block.rs` has one) read into `EntityRenderState.values`.
- **Flight**: move and raytrace ourselves (`level_clip`, `level_entities_in`, `entity_set_velocity`, `entity_teleport_to`, `entity_set_rotation`). Hits: `entity_hurt(target, type, amount, direct, causing)`.
- **Hits on the cannon and dummy**: `entity_hurt` answers false for a general entity. A player's melee comes by `attack_entity`; ours are handed over in the projectile's own code; vanilla projectiles by `projectile_impact` (with `hears_projectile_impacts`), blasts by `explosion_detonate`. Whether vanilla projectiles meet a general entity at all has to be tried first.
- **Riding**: a player cannot ride a general entity (`entity_start_riding`). The port seats the rider on a hidden `minecraft:interaction` that follows the cannon, and discards it with the rider (built as an invisible marker `minecraft:armor_stand`, which nobody can click or hit). Jump: `player_input`.
- **Drawing**: `register_entity_renderers`, with `quad` for the crossed planes, `model_part` for the two models and `submit_custom_geometry` for the flail's chain and the pellet's line.
- **Blast**: `level_explode` with `ExplosionInteraction::Block`, or `None` when the setting is off. Its 3 in 10 drops: `explosion_destroy_blocks` or left to vanilla's.
- **Guard** (`planning/classic-bug-policy.md`): at most 256 of these projectiles in flight a level, oldest out first; speed at most 10. Neither is met in normal play.
- **Sounds** (1.2.5 to now): `note.hat` block.note_block.hat, `random.bowhit` entity.arrow.hit, `random.bow` entity.arrow.shoot, `random.pop` entity.item.pickup, `random.fizz` entity.generic.extinguish_fire, `damage.hurtflesh` entity.player.hurt, `random.explode` entity.generic.explode, `ambient.weather.thunder` entity.lightning_bolt.thunder, `tile.piston.in` block.piston.contract, `random.breath` entity.player.breath, `step.cloth` block.wool.step, `step.wood` block.wood.step.

### Entity questions
- **Q-E1** (with Q2): vanilla 26.4.1 has a spear (a jab and charge weapon, no entity) and a crossbow (shoots vanilla arrows). `spear` and `crossbow_bolt` here are their own entities and touch neither; how the items live side by side is a person's call.
- **Q-E2**: the cannon's rider needs a hidden seat until Horizon lets a player ride a general entity.
- **Q-E3**: lightning was meant to power a cannon but always breaks it. The port does the same (classic behaviour stays) unless a person wants the powered cannon reachable.
- **Q-E4**: a hit by a player never wears the dummy down; kept as the original.

### other

### Counts and what the mod lacks
Registered in the Java against outlined (`mod_WeaponMod#addWeapons`, `#registerWeapons`, `#<ctor>`): items 48 / 48, shaped recipes 48 / 48 (23 patterns, no smelting), entities 12 / 12, packet channels 3 / 3 plus one the client sends (`wpnmodCannon` with the look). Every name, icon, stack size, durability and recipe agrees with 6.1 and 7.
None registered: blocks, block entities, GUIs, HUD, keys, commands, tick handlers, creative tabs, fuels, dungeon loot, achievements, potion effects. The mod has **no structure gen, no biome gen, no ore gen, no mobs and no multiblocks**: the cannon and the dummy are plain entities, not mobs.

### Melee: hits, wear and blocking
`WM_ItemWeaponMod`, numbers in 2.1. For every weapon, guns included.
- **Hit**: first the push of 'Weapon knockback' when the row's strength is not 0, then the row's wear. The strength is 0.2 higher for gold. Reach is the player's own; no class changes it.
- **Wear**: a hit 1 (fire rod 2, flail and guns 0), a mined block 2 (spear, fire rod, flail and guns 0), also for a block that breaks at once: vanilla's `tool` component skips those, so the port adds them.
- **Right-click** raises a weapon that has no other use (battleaxe, fire rod, and spear and knife with throwing off): 1.2.5's sword block, half damage while held, for as long as wanted. In the port `minecraft:blocks_attacks`: no delay, every side, half the damage.
- No attack cooldown, no sweep. The port gives no attack speed modifier (the player's 4.0, so a full swing takes 5 ticks, less than the 10 ticks a target cannot be hurt again) and stays out of `#minecraft:swords`.
- **Enchanting**: 1.2.5's table offers nothing for them (none extends vanilla's sword, tool or bow class; from 1.2.5's rules, not read). The port gives no `enchantable` component. No weapon reads Infinity.
- All are held like a tool. Dynamite and the flail are drawn turned round in the hand, the halberd while it stabs.

### Melee: mining
- Spear, warhammer, fire rod, flail and guns are not tools for any block. Battleaxe: 1.5, on logs 3.0. Knife and halberd: 1.5, on cobweb ten times that, and they count as its right tool (it drops string).
- Warhammer: base 1.0 times wood 2, stone 3, iron 4, diamond 5, gold 2, on every block, and still not the right tool for any.

### Halberd stab mode
`WM_ItemHalberd#a(aan, xd, yw)`. Right-click switches it, silently. On: knockback * 0.6, damage * 1.2 cut to a whole number, mining speed / 1.5. Off: as before.

| Material | Damage off / on | Knockback off / on |
|---|---|---|
| wood | 5 / 6 | 0.6 / 0.36 |
| stone | 7 / 8 | 0.6 / 0.36 |
| iron | 9 / 10 | 0.6 / 0.36 |
| diamond | 11 / 13 | 0.6 / 0.36 |
| gold | 5 / 6 | 0.8 / 0.48 |

- On cobweb it is 10 while stabbing. The model turns round in the hand while it stabs.
- **Fix (shared state)**: the mode is a field of the item, so everyone's halberds of a material switch together. The port keeps it on the stack.

### Warhammer smash
`WM_ItemWarhammer#a(aan, xd, yw, int)`, `#superSmash`; server: `WM_WarhammerCharge`.
- Hold right-click (drawn as a bow); let go after 25 ticks or more ((t * t + 2t) / 4 above 1, t in seconds). Sooner does nothing. Not in water.
- It swings, and a 'Mod explosion' goes off at the player with power damage / 2: wood 2, stone 3, iron 4, diamond 5, gold 2. It breaks no block, lights no fire, shows only the small particles and spares the player who made it. Costs 4 durability.
- Then no warhammer of that player can be raised for 30 seconds of real time. The port counts 600 ticks, for that player, checked when the hold starts, and the rest goes on after leaving and coming back (a fix).
- **Fix (shared state)**: the client keeps the 30 seconds in a static for everyone in the game. The server's per-player class resets itself to "charged" after each smash, so only the client held the player back. The port holds it per player, on the server.
- The centre is the player's y less the eye height: near the head on a client, 1.6 below the feet on a server. The port uses the client's (single player's).

### Throwing spears, knives and javelins
- **Spear, knife** (`WM_ItemSpear`, `WM_ItemKnife#a(aan, xd, yw)`): right-click throws at once, no draw. `random.bow`, pitch 1 / (random * 0.4 + 0.8). The whole stack leaves the hand and flies with its wear. In creative it stays in the hand and the thrown one cannot be picked up. With `can-throw-spear` / `can-throw-knife` off, right-click blocks instead.
- **Javelin** (`WM_ItemJavelin`): hold (drawn as a bow), let go. Draw f = (t * t + 2t) / 3, t in seconds, at most 1 (20 ticks); below 0.1 (under 3 ticks) nothing. Speed is 1.1 * f. The same sound; one javelin is used, in creative too, so that one can be picked up again: from the stack in the hand first, then the first in the inventory (a fix: the original always takes the first).
- **Javelin critical**: thrown off the ground and not in water, looking level or down while falling, or level or up while rising: f * 1.5 and the critical damage of the entity. In hand it hits for 1.

### Flail item
`WM_ItemFlail`. Right-click swings the arm, takes back a ball that is out, then throws a new one: `random.bow` at volume 0.5, pitch 0.4 / (random * 0.4 + 0.8), 1 durability. When that breaks the flail, no ball leaves.
- The icon is the handle without its ball (index 96) while the ball is out. The ball goes when the player holds another item.
- In hand it hits for 1 with no wear. Wood, stone, iron and diamond push as a bare hand; gold pushes 0.2 away and 0.4 up.
- **Fix (shared state)**: ball, icon and "out" are fields of the item. The port asks the player's own ball (`is_out`).

### Reloading
`WM_ItemReloadable`, `WM_ReloadProgress`. Musket, bayonet musket, blunderbuss, crossbow, blowgun.
- **Not loaded**: holding right-click reloads in steps, each one use of the item: musket 2 steps of 20 ticks, blunderbuss and crossbow 1 of 20, blowgun 1 of 10. When a step's time runs out, the held button starts the next; one use more finishes it with its sound. So a musket is loaded about 40 ticks after the first click, a crossbow and a blunderbuss about 20, a blowgun about 10 (vanilla's 4 ticks between clicks run out during the step).
- Letting go in the middle of a step starts the reload over. Interrupted without letting go (another slot chosen), it keeps the steps done. While reloading the item is raised as if blocking, and does halve damage.
- **No ammunition**: the empty sound, nothing starts. Creative needs none.
- **Slot change** (a fix): the original forgets the load when another slot is chosen before the button is let go. In the port a loaded gun stays loaded, whatever slot is chosen, through a relog, a chest, a drop and a pick-up.
- **Loaded**: the button must be let go once (no shot). Then hold to aim (as a bow) and let go to fire.
- One round is used when it fires, not when it loads: from the held stack first, then the first matching one. None left by then: unloaded, no sound. Creative uses none. Infinity does nothing.
- After a shot it is unloaded.
- **Fix (leak, shared state)**: progress hangs on the stack object in a static map (lost on a reload, never freed), and the length of a use is one field per gun kind. The port keeps loaded and step on the stack, so a loaded gun stays loaded through a save.

### Guns: musket, bayonet, blunderbuss
- **Aim** (musket, crossbow): f = min((t * t + 2t) / 3, 1) / 3 + 0.02, t the seconds aimed. Spread: musket 1 / f (50 at once, 2.83 after 20 ticks), crossbow 0.5 / f (25, 1.42). The blunderbuss has no aim: spread 15 always.
- **Wear**: musket and blunderbuss 4 a shot, so 250 lasts 63 shots. The shot that breaks it still flies, without sound, smoke or kick. The bayonet musket has 250 (twice the iron knife's 125), and stabs as an iron knife: 7 damage, 0.2 knockback, 1 a hit, 2 a block, cobweb not included.
- **Musket shot**: `random.explode` volume 3, pitch 1 / (random * 0.4 + 0.7), and thunder volume 3, pitch 1 / (random * 0.4 + 0.4). Pushes the player back 0.1, level whatever the pitch, the view up 15 degrees; sneaking halves both. 3 smoke and 1 flame at the muzzle.
- **Blunderbuss shot**: `random.old_explode` volume 3, pitch 1 / (random * 0.4 + 1.0); back 0.2 (sneaking 0.1), up 25 degrees (sneaking 17.5); the same smoke. It takes one shot from the inventory for the ten pellets.
- **Muzzle**: from the eyes, x -sin(yaw + 23) * cos(pitch), y -sin(pitch) - 0.1, z cos(yaw + 23) * cos(pitch), with the view after the kick.
- **Reload sounds**: musket step 2 `note.hat` volume 2, pitch 0.4 to 0.8; done: `random.click`, pitch 1 / (random * 0.4 + 0.8), and a swing. Blunderbuss done: `random.door_close` volume 0.8 and a swing. Its pitch is 5 or more, beyond what the game plays: the port uses 2.0. Empty: `random.click`, pitch 1.25.

### Crossbow and blowgun
- **Crossbow**: loaded sound `random.click` volume 0.8, pitch 1 / (random * 0.4 + 0.4), a swing, icon 54 while loaded. Shot: `random.bow`, view up 8 degrees (sneaking 4), no push. No wear.
- **Blowgun**: loaded sound as the crossbow's (`random.click` volume 0.8, pitch 1 / (random * 0.4 + 0.4)) and a swing. Starting to aim plays `random.breath`. f = (t * t + 2t) / 3, at most 1; the dart's speed is 3 * f. Shot: `random.bow` pitch 1 / (random * 0.2 + 0.5), one `explode` puff, no kick, no wear. Empty: that same sound.
- Under 3 ticks of aim the blowgun does not fire and stays loaded, but the dart is gone. **Bug, port right**: the port keeps the dart.
- Bolts and darts shot in creative cannot be picked up.
- **Fix (shared state)**: the loaded icon is a field of the item; the port draws it from the stack.

### Dynamite in the hand
`WM_ItemDynamite`. Right-click lights it: a fuse of 60 to 69 ticks, `random.fuse`. It smokes each tick. Right-click again throws one with the fuse that is left, from the held stack first, then the first matching stack. Creative uses none (a fix: the original uses one).
- **It never explodes in the hand**: with 5 ticks left it goes out, `random.fizz`, pitch 1.2 / (random * 0.2 + 0.9), and nothing is lost.
- **Fix (shared state)**: "lit" is a field of the item, so anyone could throw another's, and it froze when the stack left the inventory. The port keeps fuse and lit on the player's stack; put down or moved to a chest, it is out. The stack of 64 is one lit stack; a second stack clicked while one is lit is lit too, with its own fuse.

### Fire rod
`WM_ItemFireRod`. A hit deals 1, sets the target alight for 12 to 14 seconds and breaks the rod (2 wear on a durability of 1). Held in the hand, head out of water: each tick 1 in 5 a flame and 1 in 5 a smoke at its tip (the muzzle formula with 27 degrees). It lights no block and gives no light.

### Placing the cannon and the dummy
`WM_ItemCannon#a(aan, xd, yw)`, `WM_ItemDummy#a(aan, xd, yw)`. Right-click looks 5 blocks ahead, water included. On a block it puts the entity in the middle of the block above (on a snow layer: in its place), the dummy with the player's yaw, and uses one unless creative. No sound. Nothing in reach: nothing happens.
- It does not look at the face or for room: a click on a wall's side puts it on top of the wall. Kept.

### Dispenser details
`mod_WeaponMod#dispenseEntity`, with the table of 2.20. Pitches: bow and fuse 1.2; bullet and shot as their guns; cannon `random.explode` 1 / (random * 0.8 + 0.9) and thunder 1 / (random * 0.4 + 0.6), both volume 8. One flame in front, for the cannon ball only.
- The cannon ball and gunpowder pair: the first slot with the other one loses 1, wherever it is, and one ball flies either way.
- **Fix (crash)**: 8 (Hazards): a weapon family that is off is skipped, not read.

### Settings in the port
A TOML file from `register_configs`, one table, `[weaponmod]`: a switch for each family (`spear`, `halberd`, `battleaxe`, `warhammer`, `knife`, `flail`, `javelin`, `musket`, `crossbow`, `blowgun`, `dynamite`, `firerod`, `cannon`, `blunderbuss`, `dummy`), `cannon-block-damage`, `dynamite-block-damage`, `can-throw-knife`, `can-throw-spear`; all true.
- What an off family takes along: musket: round, barrel, bayonet, and the stock unless the blunderbuss is on; knife: the bayonet; crossbow: bolt; blowgun: dart; blunderbuss: shot, barrel, and the stock unless the musket is on; cannon: ball.
- The original does not register an off family's items at all. The port keeps them registered, so no world loses a stack, but gives them no recipe, no place in the creative tab and no use.
- `firerod` was read but never written to the original's file. A missing block damage or throw key read as false, against its default: the port reads the default. The numeric ids are gone.

### Packets in the port
The client sends the look and the shot of its cannon (`wpnmodCannon`, yaw and pitch); the server sends to all players the loading state (`wpnmodCannon`), the shot's effects (`wpnmodFireCann`) and the flail's item (`wpnmodFlail`). All of it is the cannon's and the flail's synced state and the rider's own input (entities pass): no packet of the port's own.
- **Fix (desync)**: the shot's smoke and sound reach every player near (Hazards).

### Item sounds
1.2.5 to now, beyond the list in 'Entities on Horizon': `random.click` block.lever.click, `random.fuse` entity.tnt.primed, `random.door_close` block.wooden_door.close. `random.old_explode` has no event in 26.4.1 that we know of: entity.generic.explode at the same pitch (Q-O3).

### Item questions
- **Q-O1** (with Q2, Q-E1), a person's call: vanilla 26.4.1 has `wooden_`, `stone_`, `iron_`, `golden_` and `diamond_spear` under the same names, and by our knowledge (not checked against its recipe files) the same diagonal grid with the same materials. Whichever recipe wins, the other spear cannot be crafted. Same names in one creative list, too.
- **Q-O2**, a person's call: vanilla's `crossbow` has the same name. The grids differ (vanilla: sticks, iron, string, tripwire hook; ours: bow, iron, planks), the ammunition too, so both can be crafted. Name clash only.
- **Q-O3**: the sound for `random.old_explode`.
- **Q-O4**: 1.2.5 had no attack cooldown. The port leaves the player's default speed (5 ticks a swing) instead of a modifier; say if it should be none.
- **Q-O5**: `hurt_enemy` does not tell of a hit on a player. The push and the fire rod's fire need another hook for players (`living_damage_post`, or `on_left_click_entity`): to try first.
<!-- parts:end -->

### Projectile flight
`WM_EntityProjectile#J_`, `#setArrowHeading`, `#onGroundHit`, `#bounceBack`. The base of ten of the twelve entities (all but the cannon and the training dummy). Box 0.5 x 0.5, no shadow.
- **Launch**: normalise the direction, add gaussian * 0.0075 * spread to each axis, multiply by speed. A living shooter's shot starts at eye height - 0.1, moved 0.16 to its side: x - cos(yaw) * 0.16, z - sin(yaw) * 0.16. The shooter's own velocity is not added.
- **Each tick in flight**, in order: raytrace blocks along the motion (liquids do not stop it); search entities in the box stretched by the motion and grown by 1.0, each target's box grown by 0.3, nearest wins over the block; the shooter can be hit from flight tick 5; act on the hit; move by the motion; multiply the motion by drag; subtract gravity from y. Drag 0.99 and gravity 0.05 unless the entity says otherwise; in water drag is 0.8 for every kind, with 4 bubbles a tick.
- **Aim**: it turns to its motion, 0.2 of the way each tick, unless `aimRotation` is off (bullet, pellet, dynamite, a knife in the air).
- **Default entity hit, and a hit the target refuses**: bounce back, motion * -0.1, yaw + 180, flight ticks to 0.
- **Default ground hit**: stop 0.05 short of the hit point, remember the block, stick, shake for the kind's shake ticks, play its hit sound.
- **Stuck**: removed after 200 ticks when a player shot it, 800 otherwise. If the block changes, it comes loose with each motion axis * random 0 to 0.2, and both counters restart.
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
- Damage 25 - ticks in the air, at least 1. Gone after any entity hit, also a refused one.
- Trail: above speed 2, 15 `explode` puffs spread along the tick's motion; stuck, 1 in 4 a tick to smoke.
- **Ricochet** (`#onGroundHit`): off stone-like blocks each motion axis * (0.5 - random); off iron-like blocks the hit axis is reversed and all motion * 0.6. Both play `note.hat` (volume 2, pitch 0.4 to 0.8). Any other block: it sticks, silently. It breaks nothing.
- **Bug, port right**: the iron ricochet puts the bullet at the block's corner instead of the hit point.
- Cannot be picked up. Drawn from `musket_bullet.png` (16x16, the 5x5 corner): six 2x2 quads crossed at 90 degrees, scale 0.07.

### Blunderbuss shot entity
`WM_EntityBlunderShot`, `WM_RenderBlunderShot`. Ten pellets a shot (`#fireSpreadShot`, `#fireFromDispenser`), speed 5.0, spread 15; drag 0.99; gravity 0 at speed 2 or more, else 0.04.
- Damage 25 - blocks from where it was fired, rounded down, 1 to 20. Gone only if the target takes it; a refused pellet flies on. The hurt cooldown therefore refuses most of the ten.
- Gone on its 5th tick in the air (about 25 blocks); a stuck one stays 200 or 800 ticks.
- Same ricochet as the bullet (and the same corner bug). No pick-up.
- **Bug, port right**: the start position is not saved; after a reload the distance is from 0, 0, 0.
- Drawn as the bullet at scale 0.04, with a 1 px tracer line (1.0, 1.0, 0.8) from its position to its last one. **Bug, port right**: the line is drawn in world coordinates, so it shows in the wrong place.

### Crossbow bolt entity
`WM_EntityCrossbowBolt`, `WM_RenderCrossbowBolt`. Speed 4.0, spread from the crossbow; drag 0.99, gravity 0.05, shake 4.
- Damage: speed * 4 rounded up (16 at the start). Taken: adds an arrow to the target's body, `random.bowhit` (pitch 2 to 3), gone. Refused: bounces.
- Gives back 1 crossbow bolt.
- `crossbow_bolt.png` (32x32): four fins 10 long and 4 high (u 0-16, v 0-5) and a 4x4 tail (u 0-5, v 5-10), scale 0.05625, turned 45 degrees on its axis.
- Vanilla's crossbow shoots vanilla arrows; this one is a different entity, and vanilla's crossbow does not take it (Q-E1).

### Blowgun dart entity
`WM_EntityBlowgunDart`, `WM_RenderBlowgunDart`. Speed 2.0 * the blowgun's draw, spread 1; drag 0.99, gravity 0.03, shake 4.
- Damage 1. Taken: Poison I and Slowness I for 160 ticks, `random.bowhit` (pitch 3 to 6), gone. Refused: bounces, no effects.
- Gives back 1 poisonous dart.
- `blowgun_dart.png` (32x32), as the bolt with fins 8 long and the tail 3 back.

### Thrown spear entity
`WM_EntitySpear`, `WM_RenderSpear`. Carries the thrown stack. Speed 0.6, spread 3; drag 0.99, gravity 0.05, shake 10.
- Damage: the stack's own melee damage. Taken: `random.bowhit` (pitch 0.77 to 1.1), 1 durability; it breaks and is gone when that passes the maximum, else it stays, motion random within 0.1 on each axis, and drops at the target's feet. Refused: bounces.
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
- Damage as the spear's, but 2 durability a hit and no hit sound. Then it drops, as the spear does.
- In the air, until it has first touched ground, it spins 70 degrees of pitch a tick and whirs: `random.bow`, volume 0.6, falling pitch, on tick 4 and every 3 after; silent in water.
- Gives back the same stack. Saves it.
- `knife.png` (32x32): shaft 16 long and 4 high (u 0-16, v 0-5), cap 1 from its end (u 0-5, v 5-10), scale 0.05625. One texture for all five materials.

### Flail ball entity
`WM_EntityFlail`, `WM_ItemFlail`. Thrown at 0.75, spread 3, from eye height - 0.4; drag 0.99, gravity 0.03; `random.bow`, volume 0.5.
- Damage 4 + 2 * the material's damage: wood 4, stone 6, iron 8, diamond 10, gold 4, as the owner's melee attack (mob or player damage, not `weapon`). Taken: `damage.hurtflesh`, then it is pulled back. Refused: motion * -0.8. It never leaves on a hit and costs no durability; the throw costs 1.
- **Tether** (`#returnToOwner`): the point it hangs from is 2 blocks ahead of the owner, 27 degrees to the side, 0.4 above the feet. It flies free while swinging. 2.5 to 3 blocks from that point the swing ends and motion turns to * -0.5; beyond 3 it is put at the point. Once the swing is over its motion each tick is the offset to that point * 0.2 * the distance, so it orbits and trails the owner.
- It never sticks: any block it lands in lets go next tick. No pick-up, no time limit.
- Gone when the owner holds something else, or uses the flail again (which throws a new one).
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
- **Water** puts it out for good: `random.fizz`, 8 puffs, no more smoke, no explosion. It stays as a dud and goes with the stuck timer (200 or 800 ticks).
- Lying still, thrown by a player, it can be picked up again, lit or not: 1 dynamite.
- **Crash, fix**: the fuse is saved as a byte and read as a short, which fails on load in 1.2.5. The port saves both fuse and "out", and carries on.
- `dynamite.png` (32x32), shaped as the knife (shaft 16, cap 1 from the end, scale 0.05625). Shadow 0.2.

### Cannon ball entity
`WM_EntityCannonBall`, `WM_RenderCannonBall`. Starts at the cannon's place + 1 up, 1.2 ahead along the rider's look. Speed 2.0, spread 2 (powered: 4.0 and 0.1); drag 0.97, gravity 0.03. Above speed 1 it leaves 7 smokes a tick.
- Entity in its way: 30 damage, `damage.hurtflesh`; it flies on through.
- **Crater** (`#createCrater`): on touching ground out of water it explodes with power 2.5 (powered 5), no fire, and is gone. Blocks break only with `cannon-block-damage` on.
- Under water it does not explode: it lies there, and gives back 1 cannon ball if a player shot it.
- A cube 0.7 wide with the whole of `cannon_ball.png` (16x16) on each face. Shadow 0.5.

### Cannon: loading and firing
`WM_EntityCannon#c`, `#loadCannon`, `#handleReloadTime`, `#shootCannon` (server jar), `#shootEffects`. States: empty, loading, loaded.
- **Load**: right-click with a cannon ball while empty takes 1 gunpowder and 1 cannon ball from the inventory (creative too) and loads for 100 ticks. `tile.piston.in` with 80, 70 and 60 ticks left, `random.breath` with 40 left. Without gunpowder the click gets on instead. Anyone may load, also with somebody else riding.
- **Fire**: the rider holds jump. One ball, state back to empty. Not loaded: nothing.
- **Shot**: `random.explode` and `ambient.weather.thunder` at volume 8, 10 smokes at the muzzle, the rider's view kicks 10 degrees (up when aiming up, down when aiming down), and the cannon takes 2 damage, so it rocks. It does not roll back.
- **Fix**: loading and its timer are not saved, so a reload loses the ball and the powder. The port saves both.
- **Fix**: a shot with no rider crashes the ball's constructor. The port fires only for a rider.

### Cannon: riding and aiming
`WM_EntityCannon#c`, `#i_`, `#J_`. Any other right-click gets on; again gets off. One rider; refused while another player rides.
- It turns to the rider's yaw and pitch, half the way each tick. No limit on the aim; only the drawn barrel stops at 0.25 rad down.
- The rider sits 0.85 behind the middle, 0.15 up. Falling (motion below -0.1) or the rider's death throws them off.

### Cannon: damage, drops and movement
`WM_EntityCannon#a(md, int)`, `#dropItemWithChance`, `#J_`, `#e`, `#a(d)`. Box 1.5 x 1.0, solid, not pushed by touching. Shadow 1.0.
- Each hit adds damage * 5; the sum falls by 0 or 1 at random a tick. Above 100 it breaks and the rider gets off. A bare hand (5 a hit) therefore has to hit well under every 10 ticks to break it. The rider's own projectiles do nothing to it.
- **Drops**: broken by a hit under 3 (a hand, most tools' weakest) and not `DamageSource#k` (read as fire; the vanilla class is not in our archives): the cannon. Else 6 iron ingots, 1 flint and 1 log, each rolled alone. Loading or loaded: also a cannon ball and 1 gunpowder. Each roll is certain up to 10 damage, then 10 / damage.
- **Movement**: falls 0.1 faster each tick with x, z * 0.9; on the ground x, z * 0.1. A fall costs whole blocks fallen * 2 damage. It clears snow layers under its four corners and pushes creatures aside.
- **Lightning**: 100 damage first, then "powered". The damage always breaks it, so a powered cannon exists only through saved data (Q-E3). Powered flickers brighter and shoots the powered ball.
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
- **Hits by a creature, player or any projectile never wear it down**, only a sound: `step.cloth` or `step.wood`, volume 0.7. Only damage with no attacker (falls, explosions without one, fire) costs durability, 1 each. At 0 it drops leather: 0 to 7, each piece less likely.
- Balkon's projectiles: faster than 0.5, motion * 0.1 and the sound; slower, they are knocked to a random motion within 0.5 on each axis. It answers "not hurt", so they then bounce by their own rule and can be picked up; bullets are gone.
- Right-click with an empty hand or anything but a Balkon weapon, sword or bow takes it down: 1 training dummy.
- Falls 0.05 faster each tick, straight down; whole blocks fallen cost that much durability. Clears snow and pushes creatures as the cannon.
- **Not saved: durability** goes back to 50 on a reload. The port saves it.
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
`WM_PhysHelper#createAdvancedExplosion`, `WM_Explosion#doExplosionB`. Vanilla's blast (same hurt, same block list) with switches for small particles, big particles and breaking blocks. `random.explode` volume 4, one huge puff, an `explode` and a `smoke` a block. Broken blocks drop 3 in 10. Its fire switch does nothing. Dynamite uses vanilla's own blast when its blocks break and this one when they do not; cannon balls always use this one.

### Weapon knockback
`WM_PhysHelper#knockBack`. Stops the target, then pushes it by k away from the attacker and 0.4 up. A sprinting player adds 2.5 * k ahead and 0.25 * k up first. No entity uses it; the weapons do (`items` pass).

### Entities on Horizon
Read from `horizon/crates/horizon-mod-vocab/src` (declarations only, nothing run):
- **Types**: `declare_general_entity`, one each, tracking 8 to 16 blocks = 1 chunk, 32 = 2, with the intervals of 6.3. The flail `NoSave`. Cannon and dummy `set_general_entity_pickable` and `_collidable`. Vanilla's arrow and thrown types do not fit (`SpawnBody::Thrown` is not backed), so all ten projectiles are general entities.
- **State**: `entity_part_with_state`, ticked in `general_entity_tick`. What the client draws (flail material and owner, cannon powered and pitch, rocking) needs an attachment with `sync: true` (`mods/gravrust_gun/hooks/src/flying_block.rs` has one) read into `EntityRenderState.values`.
- **Flight**: move and raytrace ourselves (`level_clip`, `level_entities_in`, `entity_set_velocity`, `entity_teleport_to`, `entity_set_rotation`). Hits: `entity_hurt(target, type, amount, direct, causing)`.
- **Hits on the cannon and dummy**: `entity_hurt` answers false for a general entity. A player's melee comes by `attack_entity`; ours are handed over in the projectile's own code; vanilla projectiles by `projectile_impact` (with `hears_projectile_impacts`), blasts by `explosion_detonate`. Whether vanilla projectiles meet a general entity at all has to be tried first.
- **Riding**: a player cannot ride a general entity (`entity_start_riding`). The port seats the rider on a hidden `minecraft:interaction` that follows the cannon, and discards it with the rider. Jump: `player_input`.
- **Drawing**: `register_entity_renderers`, with `quad` for the crossed planes, `model_part` for the two models and `submit_custom_geometry` for the flail's chain and the pellet's line.
- **Blast**: `level_explode` with `ExplosionInteraction::Block`, or `None` when the setting is off. Its 3 in 10 drops: `explosion_destroy_blocks` or left to vanilla's.
- **Guard** (`planning/classic-bug-policy.md`): at most 256 of these projectiles in flight a level, oldest out first; speed at most 10. Neither is met in normal play.
- **Sounds** (1.2.5 to now): `note.hat` block.note_block.hat, `random.bowhit` entity.arrow.hit, `random.bow` entity.arrow.shoot, `random.pop` entity.item.pickup, `random.fizz` entity.generic.extinguish_fire, `damage.hurtflesh` entity.player.hurt, `random.explode` entity.generic.explode, `ambient.weather.thunder` entity.lightning_bolt.thunder, `tile.piston.in` block.piston.contract, `random.breath` entity.player.breath, `step.cloth` block.wool.step, `step.wood` block.wood.step.

### Entity questions
- **Q-E1** (with Q2): vanilla 26.4.1 has a spear (a jab and charge weapon, no entity) and a crossbow (shoots vanilla arrows). `spear` and `crossbow_bolt` here are their own entities and touch neither; how the items live side by side is a person's call.
- **Q-E2**: the cannon's rider needs a hidden seat until Horizon lets a player ride a general entity.
- **Q-E3**: lightning was meant to power a cannon but always breaks it. The port does the same (classic behaviour stays) unless a person wants the powered cannon reachable.
- **Q-E4**: a hit by a player never wears the dummy down; kept as the original.

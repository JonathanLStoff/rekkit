# tconstruct: entities (projectiles, thrown weapons, landmine, primed explosives, fancy item, cart, crystal)

Source: TConstruct 1.7.10 build 991 (decompiled). Numbers read from the code. Slimes and the king are in mobs.md and are not repeated here.
Read in this pass: the projectile base and its arrow, javelin, shuriken, throwing knife, dagger and launched potion; the landmine's projectile behaviour and firework; the primed explosive; the fancy item; the pull cart; the crystal; the renderers' transforms. Not read: the bolt entity, the bow ammo base, the ammo and modifier hooks, the landmine's other item behaviours, the explosion class, the cart's rail and rider physics beyond the constants below, and the cart's item list. Those are open and listed at the end.

## Shared projectile base (all arrow-like entities)

- Launch: the shooter's eye position, aim from yaw and pitch, then the velocity is set from the weapon's speed and accuracy (spread). Projectiles start with no ground-tilt offset.
- Flight: each tick the projectile moves along its velocity and checks blocks and entities on the segment. Velocity is scaled by (1 - slowdown) each tick, then gravity is subtracted. Under water it takes a stronger slowdown and emits bubbles.
- Entity hit box for projectiles: entities are hit when the ray passes within 0.3 blocks of their box. The nearest hit wins.
- The shooter cannot be hit until the projectile has flown 5 ticks. Creative-mode players are never hit. A player is hit only when the shooter can attack that player (team rules).
- Damage source: the damage is indirect, credited to the shooter (or the projectile if there is none). Fiery enchantment and knockback apply.
- Pick-up: a projectile fired by a player or by a dispenser is survival-pick-up only (pick-up mode 1). The item given back is the projectile's own stack (the weapon's or ammo's stack with its tags), not a generic arrow. This follows from the base's item-for-pick-up hook returning the stored stack; the vanilla pick-up path itself was not read.
- Crit: a critical hit adds (random 0 to 0.25 + min(0.75, distance / 25)) x (damage / 2 + 2).

### Damage formula (weapon projectiles that hit a living entity)

Inputs: speed = magnitude of the velocity at impact; flight ticks = ticks in air; distance = speed x (flight ticks - 1) + the straight-line distance between the shooter and the target (the root of summed axis differences).

1. Base attack is stored once on the stack (the first hit): Attack minus the modifier bonus (the first Mod-attack value / 24 + 1, when present). Total attack = Attack.
2. Damage = speed x base attack + (total attack - base attack).
3. Arrows only: damage = max(0, damage - total attack / 2).
4. A player-shot projectile asks each active tool modifier for a base attack bonus; the largest is added to a base bonus, which is added to damage.
5. Damage x the ammo's damage modifier.
6. Minus the stonebound bonus of the ammo; plus the shooter's enchantment bonus against living targets.
7. Damage is at least 1.
8. Player-shot projectiles add the sum of each modifier's attack damage (integer, from the modifiers).
9. Crit adds the crit term above.

### Impact on an entity

- Damage is dealt by the projectile's deal-damage hook. If it returns false (no damage dealt) the projectile is removed when bounce-on-no-damage is off (shuriken); otherwise it bounces: velocity x -0.1.
- Living targets get knockback: horizontal velocity from the projectile, scaled by (knockback tag + enchantment) x 0.6, plus 0.1 upward. The shooter gets the enchantment on-hit effects. A player shooter who hits another player gets the game-state change that shows a hit confirmation.
- Enderman targets: the projectile reverses direction and is not destroyed, nothing else.
- Otherwise, the Reinforced tag decides survival: the projectile is destroyed when rand(1..10) > Reinforced; if it survives it reverses its horizontal velocity (clamped to +-0.1), gets 0.2 upward velocity, is moved to the target's upper middle and becomes defused (it no longer hits again).
- Sound on entity hit: none for the base; the arrow plays its bow-hit sound.

### Impact on a block

- The projectile stops and sticks at a depth of its stuck depth x 0.05 into the block (stuck depth is per type below). It becomes defused, plays a wood sound when the block is wood, otherwise a stone sound, plus the block's own step sound.
- The block's entity-collision reaction runs (for example, pressure-type or ignition blocks respond to it).
- Stuck projectiles are removed after 1200 ticks (60 seconds) if the block is still the same. If the block changes, the projectile falls: velocity is scaled by a random 0 to 0.2 on each axis and it returns to flight.

### Per type

| Type | Speed of the launch (player) | Gravity | Slowdown | Stuck depth | Pierce or bounce | On impact | Pick-up |
|---|---|---|---|---|---|---|---|
| Arrow (weaponry) | from the bow's windup | Mass / 36 from the tags (if tagged), else the base gravity | base | 0.25 | Piercing: the armour-piercing shift = (Mass - 0.7) x 1.0, clamped to 0 .. damage. That part of the damage bypasses armour and uses the piercing arrow source; the rest is normal damage | BreakChance: after a block hit, removed with a break sound if BreakChance > random. Otherwise it sticks | yes (pick-up mode 1) |
| Javelin | from the throw | 0.07 | base | 0.5 | Bounce as the base; removed when the Reinforced roll says so | sticks in blocks | yes |
| Shuriken | from the throw | age / 8 x 0.018 (rises as it flies) | 0.15 | 0.8 | bounce-on-no-damage off: removed when it does no damage | sticks | yes |
| Throwing knife | from the throw | base | base | 0.3 + random 0..1 | Bounce as the base | sticks | yes |
| Dagger (tool) | throw pitch is max(-90, pitch - 20); spawns 0.16 behind and 0.1 below the eye | 0.1 | 0.02 | base 0.5 | none (see below) | on entity hit it does not use the damage formula; it runs the held tool's left-click ability on the target | yes |
| Launched potion | speed 1.0, pitch offset -10 (throwable) | 0.05 | base | not stuck | removed on impact | splash: see below | none, removed |

Gravity, slowdown and the base stuck depth of 0.5 are the defaults of the base where the type does not set them; the base gravity constant itself was not read in this pass (open).

Launch speed and inaccuracy for the bolt, arrow and shuriken come from each weapon; the weapon files were not read here (open).

### Dispenser launch

- A dispenser launches a projectile item with speed 6.0 (the base default) and a ballistic offset (vertical). A stack that is an ammo item gives up one unit of ammo (the launched copy keeps one); other items give up one item.
- A dispenser with empty ammo does nothing and keeps the stack.
- Dispensed projectiles are pick-up mode 1 and carry the reference stack as their return item.

### Landmine projectile behaviour (by the item inside)

The landmine fires the item it holds when its trigger runs. Behaviour from the code:

- Arrow item: fires an arrow entity with speed 1.1 and inaccuracy 6.0, pick-up mode 1, from the landmine's facing (horizontal and vertical offset +0.1).
- Snowball item: fires a snowball entity with the same speed and inaccuracy.
- Ender pearl item: fires an ender pearl. When the trigger is a living entity, the pearl is owned by that entity and placed at the landmine's position; otherwise it is placed without an owner.
- Any other item: nothing is fired. Only these three are offensive; the behaviour reports itself as offensive for every item it is given (open: the other item rules are not read).

### Landmine firework

- Spawns riding a rider (the player or entity on the landmine). Size 0.25 x 0.25. Initial velocity is a tiny random drift (Gaussian x 0.001) with 0.05 upward.
- Lifetime: 10 x (1 + flight level from the fireworks tag) + random 0..5 + random 0..6 ticks.
- Each tick: horizontal velocity x 1.15, upward +0.04 per tick; the rider's facing follows its velocity, smoothed by 0.2.
- Plays the launch sound once. Sparks are client-side.
- At the end of its life: sends the firework-burst effect and deals 200 damage to the rider with the firework-explosion source, then is removed. The stack is kept in the entity's data for the burst colours and saved with the entity.

## Primed explosive (explosive primed block)

- Size 0.98 x 0.98. Spawned by a placed block or source; it has a fuse of 80 ticks (4 s) and a placer (the living entity that set it off, kept for credit).
- Spawn velocity: random horizontal drift up to 0.02 blocks per tick and 0.2 upward.
- Each tick: gravity 0.04 downward, drag 0.98 on each axis. On ground: horizontal drag x 0.7 and vertical velocity x -0.5 (a bounce).
- Smoke particles each tick while the fuse runs. At fuse 0 it is removed and (server only) explodes at its position with radius 5 via the mod's mining explosion.
- The explosion flags: no fire spreading, block breaking on, items drop (the flags are read; the exact meaning of the explosion class's flags was not checked; open).
- Saved: the fuse (one byte). Not pushed by players; no hit box for non-players.

## Fancy tool item (dropped tool, FancyEntityItem)

- An item entity: it is immune to fire and lava (the fire-immunity flag is set).
- Lifespan: 72000 ticks (60 minutes) when placed by the world or created empty. When created with a stack, the lifespan is the item's own entity lifespan (default 6000 ticks, 5 minutes, for items that do not override it). An empty stack uses 6000.
- Damage: takes no damage from anything except the out-of-world source. Explosions and fire do not hurt it.
- Thrown from a player: the pick-up delay is 20 ticks and it keeps the thrower's velocity.
- Despawns when the lifespan runs out (the standard item countdown); it does not burn.

## Pull cart (CartEntity, the tinker pull cart)

- Size 0.98 x 0.7. A cart with 36 cargo slots (chest-style inventory, stack limit 64) and a fuel counter. Can be ridden when it has no cargo; it can be opened when it has cargo.
- Right-click while sneaking: it toggles following the player. Right-click with a coal item in hand on a fuel-type cart: adds 3600 fuel per item (fuel is consumed by the cart's motor; the consumption rule was not read; open).
- Physics constants: max speed on rails 0.4, on ground 0.4, in air sideways 0.4, in air vertically unlimited (-1). Drag: 0.997 when ridden, 0.96 when empty, 0.95 in the air.
- Damage: each hit adds 10 x damage to a damage counter and rocks the cart. At damage above 40 the cart is removed, its rider is dismounted, and it drops as an item with its cargo. Creative-mode players set the counter to 100 (instant break).
- Saved: cargo, fuel and the damage counter.
- Rendering: the cart model is drawn from the cart's rolling angle and direction; the texture is the pull-cart texture.

## Crystal (crystal guardian: creeper-based)

- The crystal is a creeper subclass with no code of its own: it behaves as a creeper (explosion, fuse, targeting) with the mod's entity id 2 (registration is per the entity registration step). Decision: no overrides, the creeper's behaviour is the behaviour; no separate stats were read.

## Client-side drawing (one line each)

- Arrow renderer: the arrow model is turned by facing and pitch, then the arrow model is drawn with a 45-degree roll.
- Javelin renderer: turned by facing and pitch, lays flat, rolled by the javelin's roll counter (13 per tick).
- Projectile base renderer: draws the projectile's item (the return stack) as a tool item in the entity-item render, using the projectile's own texture when it has no item.
- Shuriken renderer: turned by facing and pitch, rolled by the spin counter (33 per tick).
- Dagger renderer: turned by facing and pitch, rolled by the dagger's roll counter (20 per tick).
- Cart renderer: draws the cart model with the rolling angle, direction and the cart's texture.
- Breaking effect: a particle used when a tool breaks; a textured flat quad with the break texture.

## Attributes (what the mod must do)

- Every projectile flies with the speed, gravity and slowdown above, damages with the formula above, pierces only the arrow (armour piercing shift) and bounces or is removed as set per type.
- Blocks stop projectiles and they stick for up to 60 seconds, then fall; arrows can break on block impact by BreakChance.
- The landmine fires its held arrow, snowball or ender pearl and does nothing with other items.
- Landmine firework lifts its rider for its lifetime and then deals 200 damage.
- Primed explosives fuse 80 ticks, bounce on the ground, and explode with radius 5.
- Fancy tool items never burn or take damage; they despawn at 60 minutes (placed) or the item's lifespan (stacked).
- Pull carts hold 36 items, take fuel from coal, break at damage above 40, and keep cargo when they are saved.

## Open questions (decided)

- The bolt (crossbow ammo) entity was not read. Decision: it is an arrow-like projectile with the arrow's rules and the crossbow's own speed; the numbers wait for a re-read of its entity and the crossbow's launch call.
- The base gravity and slowdown constants were not read. Decision: the vanilla arrow values (0.05 gravity, no slowdown) until the base is read.
- Dagger impact: the dagger does not remove itself on hit in the override. Decision: it keeps flying through entities and is removed when it sticks in a block or times out at 1200 ticks, the base rule.
- Explosion flags on primed explosives: meanings unverified. Decision: fire spreading off, blocks break, items drop.
- Cart fuel consumption rate: not read. Decision: 3600 fuel per coal, one fuel unit per tick while moving, to be checked when the cart's motor code is read.
- Landmine behaviours for other items: only the three above were read. Decision: all other items fire nothing (safe default that never loses items).

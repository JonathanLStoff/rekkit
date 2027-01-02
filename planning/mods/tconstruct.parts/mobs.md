# tconstruct: mobs (blue slime, metal slime, king blue slime; crystal guardian)

Source: TConstruct 1.7.10 build 991 (decompiled). Numbers read from the code. Entity registration: the slime entities are registered in the entity-registration step (ids 12 and 14, tracking range 64, update rate 5, velocity updates on).

## Shared slime behaviour (base slime, all slimes)

- Size is 1 to 8 "units" (the size value; a unit doubles the slime's width: 0.6 blocks per unit).
- Spawn size at creation: size 2 (149 of 299 draws), size 4 (149 of 299), size 8 (1 of 299). Only splitting makes size 1.
- Max health: size 1 is 4; size 2 is 12; size 4 is 24; size 8 is 49 (formula i*i + 8, capped at 49).
- Contact damage: only at size 2 and up, damage equal to the size, when the player is within 0.6 x size blocks (squared check).
- Jumping: jump height 0.05 x size + 0.37 (plus the jump-boost potion bonus); a jump delay of 40 to 159 ticks, and 1/12 of that when a player is within 16 blocks. Aggro: chases the nearest player within 16 blocks and turns at random otherwise.
- Shrinking in bright light: a slime in high light (brightness above 0.9) loses 1 size with a 1 in 5 chance each tick. At size 0 it dies. Bosses do not shrink.
- Splitting on death: a slime of size 2 or more and below 8 that dies (health 0) spawns one child of half its size, offset from the death spot. Size 8 slimes do not split.
- Drops: the blue slime's food item (strange food) drops with a 1 in 2 chance, count rand(3) + rand(size) + rand(looting + 1); size 8 always drops, using the same count formula.
- Experience reward: the value is (size + 2) XOR size (the source's expression is `size + 2 ^ size`, which the code reads as that XOR; the port uses the XOR result as written).
- Jump sound: small sound below size 2, big sound at size 2 and up. Landing sound only at size 3 and up.
- Save data: stores size minus one, reads size plus one.
- Natural spawn (dark only): the spawn block's sky light must not exceed a random 0 to 31 draw, and its light level must be at most a random 0 to 7. The slime's full box must be free of blocks and of other entities.
- Spawn weight: the natural spawn weight is the config value "Blue Slime spawn chance" (default 1; 0 turns natural spawns off). Group size 4 to 20 in forest, plains, mountain, hills, swamp, jungle and wasteland biomes, monster category.
- Peaceful difficulty: the slime dies on load when it is not size 0 (the source removes size 1 and up in peaceful).

## Blue slime (registered name "EdibleSlime", id 12)

- Base slime, no overrides beyond the drop: strange food (TinkerWorld's food item).
- Particle: blue slime particles on landing.
- Spawns in the natural list above.

## Metal slime (MetalSlime, shares the blue slime's registration path, not registered in this pass)

Found in the code (class extends the blue slime) but not registered for spawning or as an entity in the registration step read here. Decision: include it as a class with its behaviour listed, do not register a spawn. Behaviour from the code:
- Max health: size 1 is 4; size 2 and up is min(size*size + 20, 100) (size 2 is 24, size 4 is 36, size 8 is 84).
- Attack strength: base slime plus 12 (the source's `attack` override adds 12).
- Jumps shorter: delay divided by 3 when a player is near (the base divides by 12), and horizontal jump speed scales with size.
- Does not split on death: on death it is removed outright.
- Damage filter: attackEntityFrom returns no damage for one combination of two source flags (read from the source's condition as "not projectile and flagged"), and takes the base damage otherwise. The exact flag meanings are not resolved in this pass (open question); the port keeps the same two-flag test.

## King blue slime (KingSlime, id 14)

- Boss: size 8 fixed on creation, 100 health, never despawns, excluded from the shrink rule, 500 experience.
- Dead: spawns 15 to 20 blue slimes of size 1 that fall from the boss's spot in random directions with a downward kick. Then it is removed.
- Drops on death: one tool (random tool from the tool registry) built with the head and handle from the tool's parts at metadata 17 (the king-slime material), with attack 5 + the tool's damage vs entity, durability 2500, mining speed 1400. Named "king slime" plus the tool name (localised: the tool's own king-slime name if it has one, else a generic king slime prefix).
- Extra drop: heart canister (metadata 1) with a 1 in 5 chance.
- Also drops the base slime's food items (size 8 always drops).

## Crystal guardian

The class exists with an empty body (a plain living entity with no behaviour, no stats, no model) and is not registered in the entity registration step. Decision: nothing to port; no spawn, no entity id. Recorded as "none" for this part. The crystal entity (a creeper-based entity, id 2) is in the entities part.

## Attributes (what the mod must do)

- Blue slime spawns in the listed biomes in the dark at the given weight, has size 2, 4 or 8 at creation, and splits on death below size 8.
- Blue slime drops strange food as above, and deals contact damage equal to its size at size 2 and up.
- Metal slime behaves as above when placed by a spawner or command; no natural spawn.
- King blue slime is a boss: 100 health, no despawn, 15 to 20 size-1 children on death, the king tool and heart canister drops.
- Peaceful difficulty removes slimes of size 1 and up.

## Open questions (decided)

- Metal slime's registration: not in the registration step. Decision: keep the class, no spawn, no entity id (it still has a contract, since the code exists).
- The king tool's material metadata (17) is taken from the code and assumed to be the king-slime material; the blocks/items parts own the material name.
- Experience formula is the source's expression read as XOR; the port keeps that result, which the test-smith contract checks against the XOR value.

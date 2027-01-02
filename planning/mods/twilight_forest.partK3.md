# Twilight Forust outline part K3: renderer registrations, creature texture table, open points

Scope: the client proxy registrations, the six renderers that part K2 left open, the open points of parts K2 and B3, and the death-charm check. Obfuscated field names are withheld on purpose; enchantment and item references are described by role. Texture sizes are read from the PNG headers inside the jar (assets/direwolf20/mods/TwilightForest.zip, folder twilightforest/). In-game path = "/twilightforest/<file>". "unverified" marks what was not confirmed.

## 1. Entity renderer registrations (client proxy)

The second value passed to each living-model renderer is read here as the shadow size (the renderer's last constructor argument; the parameter name itself is unverified). The proxy sets no separate render scale for any creature: the scale constants live in each model or renderer. "scale" below is therefore "not set in proxy".

| Entity | Renderer (base) | Model | Shadow | Texture (jar file) | Size px |
|---|---|---|---|---|---|
| Boar | living, plus extra layer model (0.5) | ModelTFBoar | 0.7 | wildboar.png | 64x32 |
| Bighorn | living with fur layer | ModelTFBighorn + ModelTFBighornFur | 0.7 | bighorn.png | 64x32 |
| Deer | living | ModelTFDeer | 0.7 | wilddeer.png | 64x32 |
| Redcap | biped | ModelTFRedcap | 0.625 | redcap.png | 64x32 |
| Redcap sapper | not registered in proxy | - | - | redcapsapper.png | 64x32 (texture set by entity) |
| Naga head | RenderTFNaga | ModelTFNaga | 0.625 | nagahead.png | 64x32 |
| Naga segment | RenderTFNaga | ModelTFNaga | 0.625 | nagasegment.png | 64x32 |
| Tiny firefly | RenderTFTinyFirefly | not set (renderer-owned) | renderer default, unverified | firefly-tiny.png | 64x32 |
| Mobile firefly | RenderTFTinyFirefly | same as tiny firefly | same | firefly-tiny.png | 64x32 |
| Skeleton druid | biped | ModelTFSkeletonDruid | 0.5 | skeletondruid.png | 64x32 |
| Wraith | RenderTFWraith (biped) | ModelTFWraith | 0.5 | ghost-crown.png (base); ghost.png (second pass) | 64x32 both |
| Hydra | RenderTFHydra | ModelTFHydra | 1.0 | hydra4.png | 512x256 |
| Lich | RenderTFLich | ModelTFLich | 1.0 | twilightlich64.png | 64x64 |
| Penguin | RenderTFBird | ModelTFPenguin | 1.0 | penguin.png | 64x32 |
| Lich minion | biped | ModelTFLichMinion | 1.0 | unverified (set in entity, not read) | - |
| Loyal zombie | biped | ModelTFLoyalZombie | 1.0 | /mob/zombie.png (vanilla path, not in jar) | - |
| Tiny bird | RenderTFBird | ModelTFTinyBird | 1.0 | tinybirdbrown.png (blue, red, gold variants also in jar) | 32x32 |
| Squirrel | small-mob base | ModelTFSquirrel | 1.0 | squirrel2.png | 32x32 |
| Bunny | small-mob base | ModelTFBunny | 1.0 | bunnydutch.png, bunnywhite.png, bunnybrown.png | 32x32 |
| Raven | RenderTFBird | ModelTFRaven | 1.0 | raven.png | 32x32 |
| Quest ram | RenderTFQuestRam | ModelTFQuestRam | 1.0 | questram.png (overlay: questram_lines.png) | 128x128 both |
| Kobold | biped | ModelTFKobold | 0.625 | kobold.png | 64x32 |
| Boggard | biped | ModelTFLoyalZombie (reused) | 0.625 | /mob/pigzombie.png (vanilla path) | - |
| Mosquito swarm | small-mob base | ModelTFMosquitoSwarm | 0.625 | mosquitoswarm.png | 32x32 |
| Death tome | small-mob base | ModelTFDeathTome | 0.625 | /item/book.png (vanilla path) | - |
| Minotaur | biped | ModelTFMinotaur | 0.625 | minotaur.png | 64x32 |
| Minoshroom | RenderTFMinoshroom | ModelTFMinoshroom | 0.625 | minoshroomtaur.png | 128x32 |
| Fire beetle | small-mob base | ModelTFFireBeetle | 0.625 | firebeetle.png | 64x32 |
| Slime beetle | RenderTFSlimeBeetle | ModelTFSlimeBeetle | 0.625 | slimebeetle.png | 64x64 |
| Pinch beetle | small-mob base | ModelTFPinchBeetle | 0.625 | pinchbeetle.png | 64x32 |
| Mist wolf | RenderTFMistWolf (two vanilla wolf models) | wolf models | 0.625 | mistwolf.png | 64x32 |
| Mini ghast | small-mob base | ModelTFGhast | 0.625 | towerghast.png (+ openeyes, fire states) | 64x32 each |
| Tower golem | RenderTFTowerGolem | ModelTFTowerGolem | 0.5 | towergolem.png | 128x128 |
| Tower termite | small-mob base | model from vanilla silverfish-like base (unverified) | 0.3 | towertermite.png | 64x32 |
| Tower ghast | RenderTFTowerGhast | ModelTFGhast | 0.625 | towerghast.png (+ openeyes, fire) | 64x32 |
| Tower boss | RenderTFTowerGhast with base 32.0 | ModelTFGhast | 0.625 | towerghast.png | 64x32 |
| Hydra head | RenderTFHydraHead | ModelTFHydraHead | 1.0 | hydra4.png | 512x256 |
| Hydra neck | small-mob base | ModelTFHydraNeck | 1.0 | hydra4.png | 512x256 |
| Hydra mortar | RenderTFHydraMortar | ModelTFHydraMortar | 0.5 | hydramortar.png | 32x32 |
| Moonworm shot | RenderTFMoonwormShot | ModelTFMoonworm | 0.5 | moonworm.png | 32x32 |
| Charm effect | RenderTFCharm (billboard) | none | - | items.png (icon sheet) | 16-pixel cells |

Not registered in the client proxy (texture only, set by the entity class, renderer unverified): Hedge spider (hedgespider.png 64x32), King spider (kingspider.png 64x32), Swarm spider (swarmspider.png 64x32), Maze slime (mazeslime.png 64x32), Tower broodling (towerbroodling.png 64x32), Nagas and others with no entry. Unverified whether another proxy or the spawner code registers them.

Unclear: the sheet sizes do not show animation frame counts; the glow pass of each creature is in its renderer and is not listed here.

### Creature table (snake_case id)

| id | model | texture (jar path) | px | scale | shadow |
|---|---|---|---|---|---|
| boar | ModelTFBoar | twilightforest/wildboar.png | 64x32 | not set in proxy | 0.7 |
| bighorn | ModelTFBighorn + Fur | twilightforest/bighorn.png | 64x32 | not set | 0.7 |
| deer | ModelTFDeer | twilightforest/wilddeer.png | 64x32 | not set | 0.7 |
| redcap | ModelTFRedcap | twilightforest/redcap.png | 64x32 | not set | 0.625 |
| naga | ModelTFNaga | twilightforest/nagahead.png | 64x32 | not set | 0.625 |
| naga_segment | ModelTFNaga | twilightforest/nagasegment.png | 64x32 | not set | 0.625 |
| tiny_firefly | renderer-owned | twilightforest/firefly-tiny.png | 64x32 | not set | unverified |
| mobile_firefly | renderer-owned | twilightforest/firefly-tiny.png | 64x32 | not set | unverified |
| skeleton_druid | ModelTFSkeletonDruid | twilightforest/skeletondruid.png | 64x32 | not set | 0.5 |
| wraith | ModelTFWraith | twilightforest/ghost-crown.png | 64x32 | not set | 0.5 |
| hydra | ModelTFHydra | twilightforest/hydra4.png | 512x256 | not set | 1.0 |
| lich | ModelTFLich | twilightforest/twilightlich64.png | 64x64 | not set | 1.0 |
| penguin | ModelTFPenguin | twilightforest/penguin.png | 64x32 | not set | 1.0 |
| lich_minion | ModelTFLichMinion | unverified | - | not set | 1.0 |
| loyal_zombie | ModelTFLoyalZombie | /mob/zombie.png (vanilla) | - | not set | 1.0 |
| tiny_bird | ModelTFTinyBird | twilightforest/tinybirdbrown.png (+ blue, red, gold) | 32x32 | not set | 1.0 |
| squirrel | ModelTFSquirrel | twilightforest/squirrel2.png | 32x32 | not set | 1.0 |
| bunny | ModelTFBunny | twilightforest/bunnydutch.png (+ white, brown) | 32x32 | not set | 1.0 |
| raven | ModelTFRaven | twilightforest/raven.png | 32x32 | not set | 1.0 |
| quest_ram | ModelTFQuestRam | twilightforest/questram.png | 128x128 | not set | 1.0 |
| kobold | ModelTFKobold | twilightforest/kobold.png | 64x32 | not set | 0.625 |
| boggard | ModelTFLoyalZombie | /mob/pigzombie.png (vanilla) | - | not set | 0.625 |
| mosquito_swarm | ModelTFMosquitoSwarm | twilightforest/mosquitoswarm.png | 32x32 | not set | 0.625 |
| death_tome | ModelTFDeathTome | /item/book.png (vanilla) | - | not set | 0.625 |
| minotaur | ModelTFMinotaur | twilightforest/minotaur.png | 64x32 | not set | 0.625 |
| minoshroom | ModelTFMinoshroom | twilightforest/minoshroomtaur.png | 128x32 | not set | 0.625 |
| fire_beetle | ModelTFFireBeetle | twilightforest/firebeetle.png | 64x32 | not set | 0.625 |
| slime_beetle | ModelTFSlimeBeetle | twilightforest/slimebeetle.png | 64x64 | not set | 0.625 |
| pinch_beetle | ModelTFPinchBeetle | twilightforest/pinchbeetle.png | 64x32 | not set | 0.625 |
| mist_wolf | two wolf models | twilightforest/mistwolf.png | 64x32 | not set | 0.625 |
| mini_ghast | ModelTFGhast | twilightforest/towerghast.png | 64x32 | not set | 0.625 |
| tower_golem | ModelTFTowerGolem | twilightforest/towergolem.png | 128x128 | not set | 0.5 |
| tower_termite | unverified base model | twilightforest/towertermite.png | 64x32 | not set | 0.3 |
| tower_ghast | ModelTFGhast | twilightforest/towerghast.png | 64x32 | not set | 0.625 |
| tower_boss | ModelTFGhast | twilightforest/towerghast.png | 64x32 | not set | 0.625, base 32.0 |
| hydra_head | ModelTFHydraHead | twilightforest/hydra4.png | 512x256 | not set | 1.0 |
| hydra_neck | ModelTFHydraNeck | twilightforest/hydra4.png | 512x256 | not set | 1.0 |
| hydra_mortar | ModelTFHydraMortar | twilightforest/hydramortar.png | 32x32 | not set | 0.5 |

The model scales used at draw time (from part K2 and K3): mortar 0.075, moonworm shot 0.075, tile-entity cicada, firefly and moonworm 0.0625, trophy 0.25 (with the head model at 0.0625 inflate).

Oddity: the ghost (ModelTFGhast) draws the same sheet for the mini ghast and the tower ghast; the mini ghast uses the body sheet, not a separate sheet.

## 2. Renderers that were not done

### RenderTFHydraHead
- Base: living renderer, shadow 1.0. Draws the head model through the normal living draw only when the head container says the head should render.
- Necks: for each of up to five neck slots (index 0 to 4), if that slot's neck should render, the neck's own model is drawn with the partial tick. The neck placement is therefore each neck entity's position (not in this model); the head only draws them. Hydra neck placement between body and head is still unverified (needs the hydra entity's segment positions).
- If there is no head container (not part of a hydra), the normal head draw runs.

### RenderTFHydraMortar
- Texture: hydramortar.png, 32x32. Shadow 0.5.
- Model: single 8x8x8 cube (part K2), drawn at 0.075.
- Fuse flash: when the fuse is under 10 ticks left, the whole model scales by 1 + 0.3*t^4, where t is the fuse progress from 0 (10 ticks left) to 1 (fuse out), clamped to 0..1.
- Blink: a second draw with alpha blend and lighting off runs when fuse/5 is even (integer division). Its colour is white with alpha (1 - (fuse - partial + 1)/100) * 0.8, which fades as the fuse burns down. Lighting and texturing are restored after.
- No rotation; the mortar sits on its entity position.

### TileEntityTFTrophyRenderer (hydra head trophy)
- Sheet: hydra4.png (512x256). Model: the hydra head model with yaw = rotation, pitch 0, inflate 0.0625.
- Placement: centre of the block (+0.5 on each axis), scale 0.25 for the block.
- Orientation from the block's metadata (low 3 bits): meta 1 = floor (onGround true, no rotation change beyond the stored yaw); meta 2 = wall, stored yaw kept, onGround false; meta 3 = wall, yaw 180; meta 4 = wall, yaw 270; meta 5 and others = wall, yaw 90.
- Stored yaw = stored rotation value (0..15) times 360/16 degrees (22.5 degrees per step).
- Then the frame flips Y and Z, rotates by the yaw, rotates 180 about Y, and offsets Z by 1.5 (and Y by 1 on floor, 0 on wall).
- Mouth: open 0 on the floor, 0.25 on a wall (passed to the head model's mouth open amount).
- No glow, no animation.

### TileEntityTFCicadaRenderer
- Sheet: cicada-model.png (64x32). Model: cicada model, drawn at 0.0625.
- Orientation from the block's facing (metadata 0..6): base X rotation 90; facing 5 sets X 0, facing 6 sets X 180. Z rotation: facing 3 -> 0, facing 4 -> 180, facing 1 -> -90, facing 2 -> 90, others 0. Then yaw = the tile entity's current yaw (animated by the tile entity, unverified).
- Model drawn with the Y and Z flipped (scale 1, -1, -1). No glow, no blend.

### TileEntityTFFireflyRenderer
- Same orientation logic as the cicada.
- Sheet: firefly-tiny.png (64x32). Model: firefly model drawn at 0.0625 in two passes: first the body normally (colour mask on, blend off), then a glow part with additive blend (source alpha, one), colour alpha = the tile entity's glow intensity, alpha test off, and the glow part drawn at 0.0625. Blend and alpha test restored after.
- The glow intensity is a tile-entity field (its update rule is unverified).

### TileEntityTFMoonwormRenderer
- Same orientation logic as the cicada.
- Sheet: moonworm.png (32x32). Model: moonworm model, flipped (scale 1, -1, -1), animated from the tile entity and the partial tick (the animation formula is in the model class, not read here: unverified), then drawn at 0.0625. No glow, no blend.

## 3. Open points of parts K2 and B3

- Minoshroom parts: part e (box 8x12x5 at pivot (0,-6,-9), UV (64,0)) has no animation line in the model's pose code, so it is drawn as a static part whose role (mane or neck piece) is unverified. Ears: part f is the left ear and part g the right ear (mirrored pivots). Flags: the two integer flags on the model are the hurt-side flags (one for each ear): when a flag is non-zero, the matching ear's X rotation becomes half its swing minus pi/10 times the flag; the flags are set by the entity (their setter not read: unverified). The third flag (sitting or trophy pose) on the model sets ear Y and Z by the head yaw and changes ear X to -pi/2 plus the head pitch.
- Minoshroom legs: leg 1 and leg 4 share one swing phase and legs 2 and 3 the opposite phase (both 1.4 times amount; formulas in part K2, now confirmed).
- Ghast texture size: the tentacle ghast model does not set a texture size in its constructor, so it uses the base model class default (not read; unverified). The real sheets are towerghast.png 64x32 (and openeyes, fire, same size) and the tower golem at 128x128. Use 64x32 for the ghast sheet.
- Quest ram wool colour table: the order array in the quest ram model is [0, 8, 7, 15, 14, 1, 4, 5, 13, 3, 9, 11, 10, 2, 6, 12] (confirmed, matches part K2). The per-colour tint values (16 entries) are not in the lines read: unverified.
- Hydra neck placement: the neck models are placed by their own entity positions (see RenderTFHydraHead above). The exact neck offsets between body and head are in the hydra entity's segment update (not read): unverified.

## 4. Charms on death (checked in the death handlers and the inventory code)

Evidence is from the hurt handler (entityHurts and willEntityDie) and the death handler (livingDies), and the respawn handler (onPlayerRespawn). The charm item class itself (ItemTFCharm) has only a constructor; it has no use or death code.

Charm of Life II and Charm of Life I: NOT used up.
- The hurt handler only asks the inventory whether the item is present (a has-item test) and never removes, shrinks or clears a stack. No other inventory call is made on this path.
- Order: Life II is checked first. Life I is checked only if Life II is absent.
- Trigger: willEntityDie. It takes the hurt amount, scales it by armour (25 minus the armour value, over 25, unless the damage type is unblockable) and by the Resistance potion (25 minus 5 times (level + 1), over 25), then compares it with the current health (ceiling of the amount >= health). Only a lethal hit triggers a charm.
- Life I: sets health to 8, gives Regeneration level 1 for 100 ticks. Damage cancelled (set to 0 and the event denied).
- Life II: sets health to the max, gives Regeneration level 4 for 600 ticks, Resistance level 1 for 600 ticks and Fire Resistance level 1 for 600 ticks. Damage cancelled.
- Two cosmetic effect entities are spawned, plus the "unfect" zombie sound. The item stays in the inventory, so the charm can save the player again.

Charm of Keeping III, II and I: NOT used up in the Java. Each one moves items into a kept record keyed by player name; none of them removes the charm from the record path, and none of them makes a second charm.
- Order (else-if chain): III if present; otherwise II if present; otherwise I if present. A lower charm is not checked when a higher one is present.
- III: moves the whole main inventory and the armour into the kept record, and puts a new stack of the III charm into the record as a marker for the respawn effect. The original charm was in the main inventory, so it is kept with everything else (evidence: the main-inventory loop moves every slot).
- II: moves the armour and the hotbar (slots 0 to 8) into the record, plus the new II marker. Slots 9 to 35 are not moved and drop or stay under normal death rules; a II charm in the hotbar is moved and kept, a II charm in slots 9 to 35 is not moved.
- I: moves the armour and the currently selected slot (if not empty) into the record, plus the new I marker. Other slots stay.
- Tower key special case: when a tower key is present anywhere in the main inventory, its slot is moved into the record regardless of the keeping charm (this is a separate branch and runs after the keeping branch).
- The death keep only runs when the world's keep-inventory rule is off.
- Respawn (onPlayerRespawn): restores the armour array and the main array from the record, then, if the marker is set, plays the charm effect (two effect entities and the unfect sound). The record is removed.
- Evidence the keeping charm is not spent: no removal or count change on its slot in any branch; the marker is a copy made with the constructor, not a move.

Unverified: whether the inventory has-item test also checks the armour slots (the life charm may be worn as armour; no charm is an armour item, so the question is open); the marker's internal storage (the record exposes it as a getter, not read).

## 5. Other open points of part B3

- The item named by field bW in the darktower key table and the rare entries of table 12 is an item-table entry (not the block table: the block with the same letter is the tripwire hook). Its name is not in the names table of the slice, so it is unverified. It has three enchant rows at levels 3, 2 and 3.
- Portal diamond: the tick handler (every player tick, nextTickSpacing not read: part B3's 20 ticks is unverified) finds dropped diamonds in water within range and creates the portal from its block. The item is not removed in that handler; the removal, if any, would happen in the portal creation code (not read: unverified).
- Ore magnet durability is CORRECTED: the magnet loses durability by the number of blocks moved that tick (the return value of the pull), not 1 per pull. Pull order: 9 rays (centre, then 8 offsets of 10 degrees, in this order: centre, +10 yaw, +10 yaw +10 pitch, +10 pitch, -10 yaw +10 pitch, -10 yaw, -10 yaw -10 pitch, -10 pitch, +10 yaw -10 pitch). Range 32 blocks. A ray moves a vein only if a replaceable block (air or other replaceable) is found before the ore on that ray; the first ray that moves anything ends the tick. The vein is the flood fill (max 24, from the B3 notes) and moves into the base slot; each vacated spot becomes stone. Use starts after more than 10 ticks of use.
- Peacock fan durability is CONFIRMED: sneaking use costs 1 durability per use (the block-fan count is ignored; the fan returns 1 each time). The block removal inside (one in three per harvestable block) does not cost durability.
- Peacock fan use rule is CORRECTED: the launch (x and z velocity times 3, y velocity set to 1.5, fall distance zero) runs on the client when the player does NOT already have Jump Boost. The server gives Jump Boost level 1 for 45 ticks each non-sneaking use. If the player already has Jump Boost, the client shows cloud particles and no launch. Sneaking with the fan also plays the breath sound.
- Enchantment names on tools and armour: NOT CONFIRMED. The enchantment table file is not in the decompiled tree (no match), so the enchant references cannot be mapped to numeric ids here. Usage by role (from the recipe and treasure code):
  - Fire-react (custom TF enchant, numeric id 136, max level 2, read from its class): each worn armour piece carrying it adds (6 + level^2)/2 to a total; on a mob hit, a random roll under 25 sets the attacker on fire for total/2 (time unit unverified). Fiery armour and Naga armour use it or a vanilla enchant (see recipe rows in part B3).
  - Every other enchant reference is a vanilla enchantment field; the role names above are not confirmed. The recipe and treasure code uses them at the levels listed in part B3 (tools: two enchants on most picks, three on the Mazebreaker pick at levels 4, 3, 2).
  - The letter-to-id order rule from the slice brief does not fit the usage: the same field that is used on swords would map to the tool-efficiency id under that rule. So the identities stay unverified until the enchantment class is in the tree.
- Tool and armour material numbers are in part B3 section 5 and confirmed by the item class field values (armour: 21, 20, 25, 10 base; tools: 2/512/6.5/2/25, 4/1024/9.0/4/10, 3/131/8.0/3/9).

## 6. Summary of corrections to parts K2 and B3

- Charm of Life: not used up (confirmed). Life I and II effects as listed in section 4.
- Keeping charms: each keeps its items and is not spent (confirmed by the code path); the death keep only runs with keep-inventory off.
- Ore magnet: durability per pulled block count (corrected from 1 per pull).
- Peacock fan: 1 durability per sneaking use (confirmed); launch condition corrected.
- Shadow sizes for the living-model renderers in the proxy are now read (K2 said unverified for the naga).
- Quest ram colour order confirmed; minoshroom ear and flag structure confirmed, flag setters unverified.

Unverified overall: the enchantment identities, the item bW name, the portal diamond removal, the tick spacing of the portal check, the hydra neck offsets, the quest ram tint table, the ghast model default texture size, the lich minion and wraith-ghost textures set in entity code, the trophy and moonworm animations.

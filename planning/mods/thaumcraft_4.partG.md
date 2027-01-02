# Thaumcraft 4 (4.2.3.5) behaviour spec, part G: golems

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5` (package `thaumcraft.common.entities.golems`, `common.entities.ai.*`, client GUI and renderers). Behaviour is written in our own words.

## 1. Golem materials (`EnumGolemType`)

Stats are in the order: health, armour, speed, fire resistance, upgrade slots, carry limit, regeneration delay (ticks), strength.

| Material | Health | Armour | Speed | Fire resist | Upgrade slots | Carry limit | Regen delay | Strength |
|---|---|---|---|---|---|---|---|---|
| Straw | 10 | 0 | 0.38 | no | 1 | 1 | 75 | 0 |
| Wood | 20 | 6 | 0.35 | no | 1 | 4 | 75 | 1 |
| Tallow | 20 | 9 | 0.33 | no | 2 | 8 | 75 | 2 |
| Clay | 25 | 9 | 0.33 | yes | 1 | 8 | 100 | 2 |
| Flesh | 15 | 6 | 0.35 | no | 2 | 4 | 40 | 1 |
| Stone | 30 | 12 | 0.32 | yes | 1 | 16 | 100 | 3 |
| Iron | 35 | 15 | 0.31 | yes | 1 | 32 | 125 | 4 |
| Thaumium | 40 | 15 | 0.32 | yes | 2 | 32 | 100 | 4 |

Ordinal order (used as the stored type code): straw 0, wood 1, tallow 2, clay 3, flesh 4, stone 5, iron 6, thaumium 7. Note: the table above is the ordinal order as the enum declares it; the "strength" column is the value the enum passes last. The code stores the ordinal in the mapping, so the stored type number equals the enum position.

Unverified: the exact meaning of "regen delay" (assumed ticks between regeneration steps; read in EntityGolemBase, see section 6 once written).

## 2. Item cores, upgrades (sections 3 and 4 to be completed)

### Golem cores (`ItemGolemCore`, metadata 0-11, plus 100 for the blank core)
- Stack size 64, enchanted-look flag on, durability 0, creative tab Thaumcraft.
- Icon per metadata: 0 fill, 1 empty, 2 gather, 3 harvest, 4 guard, 5 liquid, 6 essentia, 7 lumber, 8 use, 9 butcher, 10 sorting, 11 fish; 100 is the blank core (rarity common; all others uncommon).
- Has a GUI: cores 0, 1, 2, 4, 5, 8, 10.
- Can sort (sorting filter): cores 0, 1, 2, 8, 10.
- Has an inventory (chest storage): cores 0, 1, 2, 5, 8.

### Golem upgrades (`ItemGolemUpgrade`, metadata 0-5)
- Stack size 64, durability 0, creative tab Thaumcraft, rarity uncommon.
- Types by metadata: 0 air, 1 earth, 2 fire, 3 water, 4 order, 5 entropy. Tooltip text key per metadata gives a description line.
- Empty upgrade icon is used for metadata below 0.

## Oddities and bugs
- The golem-core "blank" is stored as metadata 100, not a separate item. Recommendation: keep one item with a blank variant.
- Unverified: the effect numbers for each elemental upgrade (air, earth, fire, water, order, entropy) are not yet read.

## 3. Golem entity (`EntityGolemBase`, lines 84-600 read)

Base attributes at construction: max health 20 (overwritten by type), attack damage 1 (overwritten), movement speed 0.6 (overwritten), follow range 32. Entity size 0.4 wide x 0.95 tall. Step height 1.0. Cannot be the target of the "ai attack" of normal mobs unless it is hostile by design (see core 4 and 9). Does not take the jump AI (`func_70692_ba` returns false, so no jump-on-spawn behaviour). Does not burn if its material is fire resistant. Door and path flags are only partly verified (see setup).

### Setup (`setup(side)`, `setupGolem`, `setupGolemInventory`)
- `setup(side)` stores the home facing, then sets up the golem and its inventory.
- Path option set to avoid water for straw, wood, tallow, clay and flesh golems; stone, iron and thaumium golems do not avoid water (their pathing flag is off). Other path flags set at construction are unverified.
- Inventory size: core 3, 4, 6 have no inventory slot (0 slots); core 5 (liquid) has 1 slot plus one per essentia... more precisely 1 + count of upgrade type 2 (fire); all other cores with inventory have 6 + 6 x count of fire upgrades. Existing items and colours are copied into the new inventory.
- Colours: one byte per inventory slot, default -1 (no colour). Colour string stored in a synced data watcher (id 22). Upgrade string stored in data watcher id 23, with 15 meaning empty.

### Health, damage and speed
- Max health = type health + 5 if decoration contains `H`.
- Attack damage = 2 + type strength + count of upgrade type 1 (earth) + 2 if decoration contains `M`.
- Speed (`func_70689_ay`) = type speed x (1.1 if decoration `B`; x0.88 if `P`) x (1 + 0.15 x count of upgrade type 0 (air)) x 1.1 if advanced; x2 in water for stone, iron or thaumium golems.
- Carry limit = type carry + min(16, max(4, carry)) x count of upgrade type 1 (earth).
- Fluid carry limit = floor(sqrt(carry limit)) x 1000 mB.

### Regeneration
- Every tick on the server: regen timer counts down; at 0 it resets to the type regen delay (x0.66 if decoration contains `F`) and heals 1 health if below max.
- Bootup: a golem with a core and bootup above 0 counts it down on the client and plays a camera-tick sound.

### Range and home
- Range = 16 + 4 x count of upgrade type 3 (water). Plus max(10%, 1) if decoration `G`. Plus max(20%, 2) if advanced.
- A golem is "in range" of a position if the squared distance from its home is less than range squared.
- Inactive: standing on a specific cosmetic solid block with metadata 10 makes it inactive (no speed, no AI).
- Paused flag stops movement and AI.
- Fire: if fire resistant, fire damage is ignored.
- Death: logs the kill to the server log, then normal death.
- Teleport: if more than 48 blocks (squared 2304) from home, or wet/in cramped space, it searches up to 1 block around its home for a free air spot and moves there.

### AI tasks by core (priority number; lower runs first)
Every task is added to the goal selector; targeting tasks go to the target selector. Core `-1` means no core (no tasks).

| Core | Name | Tasks (priority) |
|---|---|---|
| 0 | Fill | home replace (0), home place (1), home drop (2), fill take (3), fill goto (4) |
| 1 | Empty | home replace (0), empty place (1), empty drop (2), empty goto (3), home take (4) |
| 2 | Gather | home replace (0), home place (1), item pickup (2) |
| 3 | Harvest | harvest crops (2) |
| 4 | Guard | optional dart attack (2) if decoration `R`; attack on collide (3); target: hurt-by (1), nearest attackable (2) |
| 5 | Liquid | liquid empty (1), liquid gather (2), liquid goto (3) |
| 6 | Essentia | essentia empty (1), essentia gather (2), essentia goto (3) |
| 7 | Lumber | harvest logs (2) |
| 8 | Use | home replace (0), use item (0), home take (4) |
| 9 | Butcher | optional dart attack (2) if decoration `R`; attack on collide (3); target: nearest butcher (1) |
| 10 | Sorting | home replace (0), sorting place (1), sorting goto (3), home take sorting (4) |
| 11 | Fish | fish (2) |

For any core other than none: avoid creeper swell (0), open door (5), return home (6), watch closest player within 6 blocks (7), look idle (8).

Unverified: the exact range and timing numbers inside each AI task (read in section 5 once written).

### Saved data (NBT, written on save)
HomeX, HomeY, HomeZ (ints), HomeFacing, GolemType (byte ordinal), Core (byte), Decoration (string), toggles (byte), advanced (bool), colors (byte array), upgrades (byte array), fluid tank contents (core 5), essentia type tag and amount (core 6, amount as byte), ItemCarried (compound), Owner (string, empty if none).

### Saved data load and save notes
- Load restores home, facing, advanced, type, core, fluid (core 5), essentia (core 6), toggles, carried stack, decoration, owner, markers (dropped if the marker's dimension differs from the current world), upgrades (resized to type count plus advanced, padded with -1), inventory and colours. Health is copied to the synced health watcher (id 30) for the GUI.
- Death, fire and void damage: a fall into the void or suffocation teleports to home first; fire-resistant golems ignore fire damage. Synced health (watcher 30) updates on damage and heal.
- Owner is stored in watcher 17 (string). Owner lookup returns the player with that name, or nothing.

## 4. Golemancer's bell (`ItemGolemBell`) and decorations

### Bell
- Iron bell, stack size 1, no durability, no enchant glint, creative tab Thaumcraft. Icon "ironbell".
- Use on a block: it records a marker (x, y, z, dimension, clicked side) on the held bell's marker list. Clicking the same block and side again removes it.
- Colour markers: a golem with upgrade type 4 (order) can hold coloured markers. Each use cycles the colour of an existing marker from -1 (any) through 0 to 15 (one step per click, lost at 15). Sneaking (shift) instead of clicking keeps the marker at its current colour and does not advance it. Colour names come from the shared colour table; the notification text is "tc.markerchange" (with the colour name) or "tc.markerchangeany" for the any-colour marker.
- Each marker change plays the "random.orb" sound (volume 0.7, pitch 1.0 + up to 0.1 random).
- Clearing: a bell used without a target resets the marker list on the linked golem (sound as above).
- Linking a golem: using the bell on a golem (right-click on the entity) clears any previous link fields on the bell, then stores the golem's entity id, home x/y/z, home facing and its marker list on the bell stack. The golem itself is not removed or changed. Plays "random.orb" on the golem. In creative the bell is returned to the hand with its data.
- Left-click on a travelling trunk with the bell: if the trunk has the owner-only upgrade (3) and the attacker is not the owner, it is refused. Otherwise the trunk is removed and a trunk spawner item is dropped; sneaking may keep the trunk's upgrade on the drop (random chance).
- Unverified: exact marker count limit (not read; markers are a list with no cap in the code read).

### Decorations (`ItemGolemDecoration`, metadata 0-7, stack 64, uncommon, creative tab Thaumcraft)
Each decoration is stored on the golem as one letter. Name prefix "Decoration:".

| Meta | Name key | Letter | Effect on the golem |
|---|---|---|---|
| 0 | top hat | H | +5 max health |
| 1 | glasses | G | range + max(10%, 1) |
| 2 | bow tie | B | speed x1.1 |
| 3 | fez | F | regen delay x0.66 |
| 4 | dart gun | R | ranged dart attack (guard and butcher cores only) |
| 5 | visor | V | no effect found in the golem entity (unverified: may be a client-only icon) |
| 6 | armour plate | P | speed x0.88 |
| 7 | mace | M | +2 attack damage |

Unverified: the visor's effect is not in the entity read so far.

## Oddities and bugs
- The visor letter is set but no code reads it on the entity (unverified).
- The bell-held golem id is a world entity id; if the golem is gone the stored id is cleared only on the next use. Recommendation: store golem UUID instead.
- Speed uses a float multiplier chain; numbers differ slightly from Java float rounding. Recommendation: keep the same multiplier order.

## 5. Travelling trunk (`EntityTravelingTrunk`, read lines 1-260)

- Entity size 0.8 x 0.8. Fire immune. Max health 75. Attack damage 4. Never takes cactus damage. Upgrade 3 makes it ignore all other damage and regenerate every tick; otherwise it regenerates 1 health every 50 ticks.
- Inventory: 27 slots (`InventoryTrunk`). Saved data: Stay (bool), upgrade (byte), Owner (string), Inventory (list). Owner is the entity owner (`IEntityOwnable`).
- Upgrade numbers: 0 = fast hop (speed 0.04 horizontal vs 0.03, jump 8.0 vs 6.0), 2 = guard (when the owner is attacked by a living mob in sight, it targets that mob for 600 ticks, then returns), 3 = owner-only (see bell), 5 = pulls nearby items (ticks every tick).
- Follow: while not on stay, it walks to its owner when more than 5 blocks away. If more than 20 blocks away it teleports to a free 3x3 spot in a 5x5 ring around the owner (endermen portal sound, volume 0.5). It registers itself in a per-owner list of linked entities so other systems can find it.
- Combat (only when angry): it turns to its target and strikes when within 1.5 blocks with a 10 to 14 tick cooldown for 4 damage (blaze hit sound). Anger is 5 ticks after its target dies, and 600 for guard.
- Hop: when on ground and moving, it hops with a random delay of 5 to 14 ticks divided by 3, plays "random.chestclosed" at volume 0.1.
- Lid animation (client): opens to 0.5 when open, 0.2 closed; opening adds 0.035 per tick, closing removes 0.1 per tick.
- Damage source cactus is refused.

## 6. Golem GUI (`GuiGolem`, init and text read)
- Container is `ContainerGolem` over the golem's inventory; the GUI shows the golem's model on the left.
- Right text block (scale 0.5, x 80, y 22, width 110, colour 14540253): if a threat (advanced golems, one in four chance, 0 to 8) is set, text key "golemthreat.<n>.text"; otherwise the core's blurb key "golemblurb.<core>.text".
- Scroll counter text at x 323, y 140 (shows page / max page) when there are more slots than rows.
- Unverified: exact slot x/y and texture regions (the draw code at lines 96-275 and slot placement in ContainerGolem were not read).

## Oddities and bugs
- Trunk guard mode and the golem "threat" roll use the world random; recommendation: a seeded RNG per entity.
- Entity death-log line in the golem code logs every death at info level. Recommendation: drop the log in the port.

## Still unverified (for the orchestrator)
- All AI task numeric ranges and timers (sections 3 table lists the priorities but not the ranges).
- Upgrade effect numbers for fluid/essentia cores; the fluid and essentia AI.
- Golem GUI slot x/y and the draw code.
- Golem fetter and animation core recipes (another slice).
- The straw and wood golem model boxes (ModelGolem in the renderers) and the textures.

## 7. Combat AI numbers (read: dart attack, attack on collide, avoid creeper swell)
- Dart attack (guard and butcher cores with decoration R): starts only if the target is at least 3 blocks away (squared distance 9) and visible; walks toward target at its speed; when it can see the target and is within 0.8 x range it fires a dart (the entity's ranged attack) every maxRangedAttackTime ticks. After it stops, the cooldown is set to half the maximum.
- Attack on collide (golems cores 4 and 9): repaths to the target every 4 to 10 ticks (random); strikes when within a reach of (2 x target width)^2 + 1 blocks, once per attack speed interval (`getAttackSpeed`); uses the held item if any, otherwise plays the arm swing action.
- Avoid creeper swell (all cored golems): when a creeper within reach is about to explode (swell state 1), the golem runs to a spot up to 16 blocks away, sprinting at 1.125 x speed (far) or 1.25 x speed (near), chosen by a random position within 7 blocks of the creeper.
- Unverified: range and timing for fill, empty, home, sorting, liquid, essentia, lumber, harvest, fish, and use tasks (not read; the Java files are under `common/entities/ai/inventory`, `fluid`, `interact`, `misc`).

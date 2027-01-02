# OpenBlocks part: enchant

Group `enchant` (`planning/mods/openblocks.groups.md`): the enchantments explosive, last stand and flim flam; the player's luck; `/flimflam` and `/luck`; the 17 flim flam pranks and their registry. Java: `target/fleet/parts/openblocks/enchant.txt` (31 files, all read). Original: OpenBlocks 1.6 (1.7.10), `assets/decompiled/OpenBlocks-1.7.10-1.6`.

Not in this part: the lore text generator (`openblocks.rubbish.LoreGenerator`, used by the lore and rename pranks) is the group `gadgets` ticket `gadgets-lore`; the bow torch recipe `common/recipe/TorchBowRecipe.java` is in this part's list but is not an enchantment; it is never registered in the original, so it is not ported (conductor's answer); the `openblocks.api` flim flam interfaces are not ported (decision 2): the registry is internal to this group.

Numbers are from the Java unless marked "not checked". Vanilla 1.7.10 names are looked up in `openblocks.names.md`; codes not there are "not checked".

## Systems

### Explosive enchantment (EnchantmentExplosive, ExplosiveEnchantmentsHandler)
- Class `openblocks.enchantments.EnchantmentExplosive`; id 211 (`explosiveEnchantmentId`, above 0 enables it; the port has no numeric id). Registered in `Config.java:837-840`, its handler on the event bus.
- Type: armour (`EnumEnchantmentType.armor`, armour items only). Max level 3. Table weight 2 (the constructor's second argument, the same for all three enchantments). Minimum enchantability: level 1 15, level 2 25, level 3 100; maximum is the minimum + 10: 25, 35, 110.
- Books: the creative list only (`OpenBlocks.java:255`, `addAllBooks`); no crafting recipe. The enchanting table offers it on armour by weight and level.
- Levels (`ExplosiveEnchantmentsHandler.LEVELS`), columns: jump multiplier base, cap on the height bonus, jump blast power, armour blast power, destructive, gunpowder used:
  - level 1: 0.1, 5.0, 5.0, 1.0, no, 1
  - level 2: 0.75, 7.5, 10.0, 2.0, no, 2
  - level 3: 1.0, 10.0, 5.0, 4.0, yes only if `explosiveEnchantGrief` (default true), 4
- Fall (boots, slot 0 of the armour array; `onFall`): a player (sneaking not) who falls more than 4.0 blocks, with a gunpowder stack of at least the level's amount anywhere in the 36 main slots (the first such slot is used). Then: one durability off the boots (not in creative), gunpowder taken (the stack is removed at 0), a blast at the player's position with the jump blast power (server only, destructive per the table), and the fall is cancelled (no fall damage at any level). The boost is stored on that player for the next jump; no key is pressed or held (conductor's answer).
- Jump (`onJump`): the side that runs the jump applies multiplier m = base + min(sqrt(fall distance), cap) to the velocity: horizontal x 5m, vertical x m (the velocity the player already has: standing still, horizontal is 0). The stored boost is removed on the jump. Each side moves its own player.
- Attack (`onDamage`, server, `LivingAttackEvent`): only an `EntityPlayerMP` victim, and the damage type name is `arrow`, `player` or `mob`. The pieces tried are chestplate (index 2), helmet (3), leggings (1), in random order (shuffled each hit). The first piece with the enchantment and enough gunpowder: one durability off it, gunpowder taken, one blast at the victim with the armour blast power (1.0 / 2.0 / 4.0). At most one blast per hit. Boots are not in this list.
- Recursion guard: the blast's damage type is not in the list (`explosion`, `explosion.player` are not checked, but they are not `arrow`, `player` or `mob`), so a blast cannot trigger another blast.
- The blast does not hurt its wearer: line 49 hands them to the explosion as its source entity, which a vanilla blast leaves out. The port passes the wearer as the source too.

### Last Stand enchantment (EnchantmentLastStand, LastStandEnchantmentsHandler)
- Class `openblocks.enchantments.EnchantmentLastStand`; id 212 (`lastStandEnchantmentId`, above 0 enables it). Config.java:842-845.
- Type: armour. Max level 2. Table weight 2. Minimum enchantability: level 1 15, level 2 25; maximum 25, 35.
- Books: creative list only (`OpenBlocks.java:258`); no recipe.
- `ench` = the sum of its levels over the four armour pieces (0 to 8).
- Trigger (`onHurt`, a `PlayerDamageEvent` whose class is not checked here (the import is not in the read range), with the hit's `amount` as `dmg`): when `ench > 0` and `hp - dmg < 1` (hp = the player's health before the hit):
  - `xp required` = the formula below (evaluated with `ench`, `xp`, `hp`, `dmg`).
  - if the player's XP points (openmods `EnchantmentUtils.getPlayerXP`, points not levels) is at least `xp required` (the comparison uses the exact value): health set to 1.0, `(int) xp required` points taken away (truncated, so one point less than the comparison at 12.5 needs 13 points and takes 12), damage set to 0, the hit cancelled.
  - otherwise the hit goes through as normal (the player dies).
- Formula: fixed Rust in this version (groups file, decision 3; reading another formula text is a follow-up). It is the Java's default, `max(1, 50 * (1 - (hp - dmg)) / ench)`. As arithmetic: xp required = max(1, 50 x (1 - (hp - dmg)) / ench).
  - Examples: hp 5, dmg 6, ench 1: 50 x 2 / 1 = 100 points. Same with ench 2: 50. ench 8: 12.5 (needs 13 points, takes 12). hp 0.5, dmg 0.5 (hp - dmg = 0): 50 / ench, so 50 at ench 1, 25 at ench 2. The minimum is 1 point.
- The fixed formula is compared exactly; only the points taken are truncated (conductor's answer).
- Hazard: none from a formula text: no formula text is read in this version.

### Flim Flam enchantment (EnchantmentFlimFlam, FlimFlamEnchantmentsHandler)
- Class `openblocks.enchantments.EnchantmentFlimFlam`; id 213 (`flimFlamEnchantmentId`). Above 0 it also registers the handler and the prank registry (`Config.java:847-858`, `OpenBlocks.java:399`).
- Type: all items (`EnumEnchantmentType.all`). Max level 4. Table weight 2. Minimum enchantability 31 + 10 x level: 41, 51, 61, 71; maximum +10: 51, 61, 71, 81.
- Books: creative list (`OpenBlocks.java:262`) and four shapeless recipes (Config.java:851-857): one `minecraft:book` plus 1, 2, 4 or 8 emeralds gives an `enchanted_book` with the flim flam level 1, 2, 3 or 4.
- Its level counts on two things: the held item (the attacker's tool) and the four armour pieces (the victim's armour total).

### Player luck (FlimFlamEnchantmentsHandler.Luck)
- Every `EntityPlayer` gets the property at construction (`EntityConstructing`), key `OpenBlocks-Luck`. Fields: `luck` (int, 0), `cooldown` (int, 0), `forceNext` (bool, false).
- Saved: `luck` only, as an int under the key. `cooldown` and `forceNext` are not saved (they start at 0 and false). Death: the Java copies nothing, so luck starts at 0 after a death, as the original (conductor's answer). Copying the player's data is not checked.
- Changes (all on the server):
  - Hit by a player (`onDamage`, `LivingHurtEvent`, attacker is a different player): `diff = (victim's armour total flim flam levels) / 3 (integer) - (attacker's held item's level)`. diff > 0: the attacker gets diff rolls. diff < 0: the victim gets -diff rolls. diff 0: nothing. Each roll is d20 (1 to 20): a 20 sets `forceNext`; the roll is taken off `luck`. Afterwards `luck < -30` sets `forceNext`. Range of diff: armour total up to 16 (5 after /3), held item 0 to 4, so -4 to 5.
  - Prank: a prank that works takes its cost off: `luck -= cost`. All 17 costs are negative, so luck rises by |cost|.
  - `/luck` adds an amount (below).
- Check `canFlimFlam`, run for each `EntityPlayerMP` at the start of every server tick (`ServerTickHandler.onPlayerTick`, so 20 times a second):
  - `forceNext`: cleared, cooldown set to 300, true.
  - else when `luck <= 30` and `cooldown-- <= 0` (the cooldown goes down by 1 each tick while luck is at or below 30, and stays while luck is above 30): cooldown set to 300, then true with probability p = 1.5 x |atan(luck / 250)| / pi.
  - else false.
  - p: 0 at luck 0; 5.7% at -30 and at +30; 18.2% at -100; 37.5% at -250; 52.9% at -500; 63.3% at -1000; it never reaches 75%.
  - So while luck is at or below 30, a check happens about every 301 ticks (15 s), plus one after each forced roll.
- A true check runs `deliverKarma`: the registry's pranks that apply at this luck (luck at or below each prank's threshold, see the table in Pranks) and are not blacklisted are put in random order, weighted by weight (without repeats). The first prank whose action returns true is used: `luck -= cost`, and the player gets the chat line `openblocks.flim_flammed` unless the prank is silent. One prank per check. If none works, nothing happens and the cooldown is still spent.

### /flimflam command (CommandFlimFlam)
- Class `openblocks.rubbish.CommandFlimFlam`, registered always (`OpenBlocks.java:440`).
- Usage `/flimflam <player> [<effect>]`. Permission level 4. One or two arguments; anything else gives `openblocks.misc.command.invalid`.
- No effect: a uniformly random registered prank (the blacklist, `safeOnly` and the luck threshold are not applied; the weight is not used).
- Effect given: the registry key (`inventory-shuffle` etc.); unknown gives `openblocks.misc.command.no_flim_flam`.
- The prank's action runs on the target. True: `openblocks.misc.command.flim_flam_source` (player name and effect) to the sender, and `flim_flam_target` to the target when they are not the sender. False: error `openblocks.misc.command.flim_flam_failed`. No luck change and no cost.
- Tab completion: player names for the first argument, effect keys for the second (prefix match).
- Crash: with the enchantment off (empty registry) and no effect given, the Java takes a random entry from an empty list and dereferences it (`meta.name()`): a null error. The port answers with an error.

### /luck command (CommandLuck)
- Class `openblocks.rubbish.CommandLuck`, registered always (`OpenBlocks.java:441`).
- Usage `/luck <player> [<amount>]`. Permission level 4. Zero arguments or more than two: `openblocks.misc.command.invalid`.
- One argument: `openblocks.misc.command.luck_current` with the player's luck. A player without the property reads 0.
- Two arguments: `amount` parsed as a Java int (not an int: invalid), added to `luck`, then `openblocks.misc.command.luck_added` with the new value. Without the property the result is 0 and nothing changes.
- Overflow: the Java int wraps; the port clamps to the i32 range (conductor's answer).
- Tab completion: player names for the first argument.
- Unknown player: openmods `CommandUtils.getPlayer` error (text not checked).

### Pranks registry (FlimFlamRegistry, blacklist)
- Class `openblocks.enchantments.flimflams.FlimFlamRegistry`, single instance. Registration: `OpenBlocks.postInit` lines 399-416, only when the flim flam enchantment id is above 0 (so with the enchantment off the registry is empty).
- Each prank: name key, `cost`, `weight`, the luck range (`canApply`), safe, silent, and its action (`IFlimFlamAction`).
- Default range for a cost below 0: luck at or below the cost. `setRange` changes it (encase and skyblock).
- Blacklist, checked per prank (`isBlacklisted`):
  - `safeOnly` (`safeFlimFlams`, default false): an unsafe prank is blacklisted.
  - `flimFlamBlacklist` (`flimFlamList`, a string list, default empty, on-line): listed names are blacklisted; with `reverseBlacklist` (`flimFlamWhitelist`, default false) only listed names run. The list is read again when `flimFlamBlacklist` changes. Unknown names are logged and ignored.
  - Blacklisted = (safeOnly and not safe) or (listed XOR whitelist).
- Safe (9): inventory-shuffle, useless-tool, bane, epic-lore, living-rename, squid, sheep-dye, invisible-mobs, sound. Not safe (8): snowballs, teleport, mount, encase, creepers, disarm, effect, skyblock.
- Silent (1): sound.

Prank table (key, class, cost, weight, applies at luck at or below, safe, silent):

| key | class | cost | weight | applies at luck <= | safe | silent |
|---|---|---|---|---|---|---|
| sound | SoundFlimFlam | -5 | 150 | -5 | yes | yes |
| sheep-dye | SheepDyeFlimFlam | -5 | 50 | -5 | yes | no |
| epic-lore | LoreFlimFlam | -10 | 100 | -10 | yes | no |
| living-rename | RenameFlimFlam | -10 | 100 | -10 | yes | no |
| invisible-mobs | InvisibleMobsFlimFlam | -25 | 10 | -25 | yes | no |
| inventory-shuffle | InventoryShuffleFlimFlam | -50 | 100 | -50 | yes | no |
| snowballs | SnowballsFlimFlam | -50 | 50 | -50 | no | no |
| disarm | ItemDropFlimFlam | -50 | 50 | -50 | no | no |
| encase | EncaseFlimFlam | -50 | 50 | -300 | no | no |
| creepers | DummyCreepersFlimFlam | -60 | 50 | -60 | no | no |
| squid | SquidFilmFlam | -75 | 50 | -75 | yes | no |
| effect | EffectFlimFlam | -75 | 75 | -75 | no | no |
| teleport | TeleportFlimFlam | -100 | 30 | -100 | no | no |
| skyblock | SkyblockFlimFlam | -100 | 150 | -400 | no | no |
| useless-tool | UselessToolFlimFlam | -125 | 50 | -125 | yes | no |
| bane | BaneFlimFlam | -125 | 100 | -125 | yes | no |
| mount | MountFlimFlam | -150 | 25 | -150 | no | no |

### Prank: inventory-shuffle (InventoryShuffleFlimFlam)
- Returns false when the target has an open container that is not its own player container (no luck change, the next prank is tried).
- Otherwise shuffles the 36 main slots (hotbar 0 to 8, backpack 9 to 35) at random. Armour and the offhand are not touched. No item is made or lost.
- One shuffle per trigger. The client must get the new slots (inventory hooks).

### Prank: useless-tool (UselessToolFlimFlam)
- One of 36 items, uniformly: 16 tools (diamond, golden, iron, stone, wooden pickaxe, shovel and axe; shears) and 20 armour pieces (leather, chainmail, iron, golden, diamond: helmet, chestplate, leggings, boots). The Java's default (stick) is never reached.
- Enchanted with one enchantment from those possible for it at power 30 (Java `func_77505_b(30, stack)`, name not in names.md: not checked), at a random level from 1 to the enchantment's level (`nextInt(level) + 1`).
- Then its damage is set to its maximum (it is broken), and it is dropped as one item entity at the player's x, y, z.
- Returns false only when no enchantment is possible (not checked whether that can happen).
- One item per trigger.

### Prank: bane (BaneFlimFlam)
- The first main-inventory slot (0 to 35) whose stack has a max stack size of 1, does not wear out (`func_77956_u` false, 'can be enchanted') and is not enchanted (`func_77948_v` false) gets bane of arthropods (`field_77336_l`) level 5: filled buckets, saddles and potions too (BaneFlimFlam.java 12).
- Returns false when no stack qualifies. Armour is not in the main slots, so it is not chosen.

### Prank: epic-lore (LoreFlimFlam)
- Slots shuffled: the four armour pieces (armour array 0 to 3) and the held item (4). The first slot holding a stack gets a `SillyLore` list in its display tag, the text from `LoreGenerator.generateLore(player name, kind)` (group `gadgets`, ticket `gadgets-lore`).
- Kind from the item: armour (helmet, chestplate, leggings, boots), pickaxe, shears, axe, shovel (spade), block (an item block), bucket, else `gizmo`.
- Lines are wrapped at 30 characters (a word is added while the line is at most 30; a word longer than 30 is a line on its own). A rerun replaces the list.
- Returns false only when all five slots are empty. Line count is not bounded in the Java (the generator's length: not checked).
- Tooltip (`LoreFlimFlam.DisplayHandler`): when `sillyLoreDisplay` (`loreDisplay`) is above 0 and the stack has `SillyLore` but no real `Lore`: at 0 nothing is shown; at 1 (default) the hidden-lore line `openblocks.misc.hidden_lore` unless Alt is held (key codes 56 or 184); at 2 the lines always. Lines are green italic.

### Prank: living-rename (RenameFlimFlam)
- Living non-player mobs within 20 blocks on each side, shuffled; the first without a custom name gets `LoreGenerator.generateName()` cut to 64 characters (`StringUtils.abbreviate`).
- Returns true at the first rename; false when every near mob is named or none is near.
- Only the custom name is set (the Java does not set the name's visibility).

### Prank: squid (SquidFilmFlam)
- Returns false when the player is riding a living entity.
- Otherwise a squid is spawned at the player's x, feet y, z, given one name at random from six: "Fancy Hat", "Hello there!", "Look at my hat!", "My hat is amazing!", "Ceci n'est pas une pipe", "???", and it is made to ride the player (`squid.func_70078_a(target)`). Refused while the player has a living rider.
- One squid per trigger. Whether it is removed later is not checked.

### Prank: sheep-dye (SheepDyeFlimFlam)
- Sheep within 20 blocks on each side: one at random gets fleece colour = (its colour + random 0 to 14) mod 16 (conductor's answer; the Java does not wrap, the port does). Set with `entity_merge_nbt` (the sheep's `Color` byte).
- Returns false when no sheep is near.

### Prank: invisible-mobs (InvisibleMobsFlimFlam)
- Every non-player living mob within 20 blocks on each side: with probability 0.3 it gets invisibility for 12000 ticks (10 minutes) at amplifier 1.
- Returns true when any mob is near (even if none rolled the effect); false when none is near.

### Prank: sound (SoundFlimFlam)
- One sound uniformly from 12, sent to the player's connection only, at the player's x, y, z, volume 1.0, pitch 1.0. Always true. Silent: no chat line.
- The 12: `openblocks:annoying.mosquito`, `openblocks:annoying.alarmclock`, `openblocks:annoying.vibrate`, `openblocks:best.feature.ever.fart`, `game.tnt.primed`, `random.explode`, `random.break`, `mob.blaze.breathe`, `mob.endermen.stare`, `mob.ghast.charge`, `mob.zombiepig.zpigangry`, `mob.creeper.say`.
- It sounds only; it does no damage.

### Prank: snowballs (SnowballsFlimFlam)
- 200 snowballs, each at the player's x, feet y + 4, z; velocity x and z Gaussian x 0.05, y 1.0 (up). Always true.
- The cap is the 200 per trigger. Triggers are limited by the luck check (about every 15 s per player while luck is at or below 30). There is no server-wide cap (conductor's answer).

### Prank: teleport (TeleportFlimFlam)
- An ender pearl owned by the player (`EntityEnderPearl(world, target)`) at the player's x, feet y + 1, z; velocity x and z Gaussian (standard deviation 1.0), y 0.5. Always true.
- The player goes where the pearl lands: the landing (and any damage) is vanilla's, not checked here.
- One pearl per trigger.

### Prank: mount (MountFlimFlam)
- Creatures (`EntityCreature`: the mobs and animals, not creepers and not squids) within 40 blocks on each side: one at random; the player rides it. False when none is near.
- A player already riding is not checked by the Java (vanilla's mount rule).

### Prank: encase (EncaseFlimFlam)
- Only at luck at or below -300 (range), cost -50.
- Relative to the player's block x, z and y0 = floor(feet y) - 1 (the block under the feet): on y0, y0+1, y0+2 the 3 x 3 ring around the column (8 cells each), and the 9 cells of the roof at y0+3. The centre column is left open (the player's cells) except a torch at the head cell (x, y0+2, z), placed when it is air and a torch can stand there.
- Only air cells are changed, to dirt (`minecraft:dirt`), up to 33 dirt and 1 torch. Breaks nothing, drops nothing. Always true (even when nothing is placed).

### Prank: creepers (DummyCreepersFlimFlam)
- 15 creepers spawned with `summon` (`minecraft:creeper`, NBT `powered: 1b`, `ExplosionRadius: 0b`; no engine gap, conductor's answer). Each at x +-10, z +-10 from the player and 5 to 10 blocks above the feet. Always true.
- A radius-0 blast does nothing by the Java's numbers; the vanilla effect is not checked.
- 15 entities per trigger.

### Prank: disarm (ItemDropFlimFlam)
- Five rolls per trigger: the four armour slots (inventory 36 to 39) and the held hotbar item. Each non-empty one: 50% (nextFloat not above 0.5) one item leaves the stack and is thrown from the player.
- A single armour piece leaves its slot. Returns true when any item was thrown.
- One item per stack, never a duplicate.

### Prank: effect (EffectFlimFlam)
- Six effects shuffled, the first two used (distinct). Each: duration in ticks = min + random in its range, amplifier = min + random in its range (the Java passes the level as the amplifier). Always true.
- Blindness (id 15): amplifier 1, duration 300 to 1200 (15 to 60 s).
- Nausea (id 9): amplifier 1, duration 300 to 1200.
- Mining fatigue (id 4): amplifier 50 to 100, duration 300 to 1200.
- Jump boost (id 8): amplifier 30 to 50, duration 100 to 300 (5 to 15 s).
- Speed (id 1): amplifier 50 to 100, duration 100 to 300.
- Slowness (id 2): amplifier 4 to 7, duration 100 to 300.
- Effects added on top of what the player has (the vanilla stacking rule is not checked).

### Prank: skyblock (SkyblockFlimFlam)
- Only at luck at or below -400 (range), cost -100.
- Skipped (false) where the dimension has no sky (`field_76576_e`) or is hell-like (`field_76575_d`): the Nether and the End (conductor's answer).
- H = min(feet block y + 150, build top - 6), the build top from `level_height` (lowest y + height; 250 was the same distance from the old top of 256). Five ice blocks (`minecraft:ice`, `field_150432_aD`): (x, H-1, z), (x+1, H, z), (x-1, H, z), (x, H, z+1), (x, H, z-1). All five cells must be air, else false.
- The player is set to (x + 0.5, H + 1, z + 0.5). The centre cell (x, H, z) stays air, so the player falls one block onto the ice. A player above the cap (build top - 6) is moved down to build top - 5 (as 251 was above 250).
- Five blocks per trigger.

## Recipes

- Flim flam books (Config.java:851-857, shapeless): `minecraft:book` + `c:gems/emerald` x1 = enchanted book (flim flam 1); x2 = level 2; x4 = level 3; x8 = level 4. The emerald tag is `c:gems/emerald` (conductor's answer).
- Explosive and last stand: no recipe. Their books come from the creative list and the enchanting table only.
- The gunpowder cost of explosive is the vanilla item `minecraft:gunpowder`.

## Hazards

- Empty registry and `/flimflam` with no effect: null dereference in the Java (crash). Port: error message.
- Snowballs (200) and creepers (15) per trigger: a player's own delay limits them; there is no server-wide cap (conductor's answer). A forced check skips the delay, so at most one prank per player and tick check.
- Luck overflow with `/luck` wraps in the Java; the port clamps.
- Explosive's jump: no key is pressed or held, so none can stick (conductor's answer).
- The armour blast does not hurt the wearer: they are its source entity (line 49).
- Last Stand: an invalid formula text is not checked (the evaluator's behaviour).
- Skyblock: the cap follows the build top (`level_height`); the dimension flags are the Java's own (the Nether and the End).

## Hooks

Engine names found with `make hook-find` (after the list "Engine features already found"; the three wordings before a gap are noted):

- Explosions: `level_explode` (host, the whole blast) and `explosion_start` (hook, cancel) if an explosion is to be stopped.
- Fall: `entity_fall_distance` (read the fall), `entity_set_fall_distance`, `entity_reset_fall_distance`; the fall damage cancel: `living_incoming_damage` (cancel), `living_damage_pre` for the logic.
- Jump: `living_jump` and `living_jump_velocity` (both listen) for the boost; the server's velocity: `entity_set_velocity` (host); the client's own push: `push_player` (client), `move_local_player_by`.
- Armour hit: `living_incoming_damage` (cancel), `living_last_attacker` (the attacker), `living_hurt_and_break` (host) for durability, `armor_hurt` (hook) if the durability needs a cancel.
- Gunpowder and armour in inventory: `player_inventory_slots`, `player_update_inventory_slot`, `player_set_inventory_slot` (host).
- Health and XP (last stand): `living_set_health` (host), `player_experience`, `player_set_experience_points` (host).
- Luck store: `player_persistent_data` and `player_set_persistent_data` (host), saved with the player.
- Per-tick check: `server_tick` (hook, listen) for the player list, or `entity_tick_post` for kind `minecraft:player`.
- Commands: `register_commands`, `registered_player_command` (cancel), `command_info`.
- Prank hosts: `player_play_sound` (the sound), `level_spawn_entity` and `spawn_projectile_from_rotation` (snowballs, pearl), `projectile_set_owner` (the pearl's owner), `ender_pearl_teleport` (hook, the pearl's teleport), `entity_start_riding` and `entity_mount` (mount, squid), `living_add_effect` (effects), `summon` (creepers, with NBT), `entity_spawn_at_location` (the dropped tool, at the feet), `player_drop_stack` (disarm), `level_set_block` (encase, skyblock), `entity_teleport_to` (skyblock), `entity_set_custom_name` (rename), `living_potion_affected` (read).
- Tooltip (lore): `item_tooltip` (listen) or `tooltip` (item part) for the lore lines.
- Enchantments as items: `supports_enchantment` (which armour takes which enchantment), `item_has_enchantment_effect`, `player_enchant_item` and `prepare_item_enchant` (the table).
- No gap: the creeper's charge and the sheep's colour are set through NBT, with `summon` and `entity_merge_nbt` (conductor's answer; no follow-up).

## For base

For base's files (`en_us.json`, the creative tab, `asset-map.json`, the tag files); this part needs:

- Enchantments: display names of `openblocks.explosive`, `openblocks.laststand` and `openblocks.flimflam` (the three unlocalized names in the Java; the texts are in `assets/openblocks/lang/en_US.lang` in the jar, base copies them; not checked here).
- Text keys this part uses: `openblocks.flim_flammed`, `openblocks.misc.hidden_lore`, `openblocks.misc.command.invalid`, `openblocks.misc.command.no_flim_flam`, `openblocks.misc.command.flim_flam_source`, `openblocks.misc.command.flim_flam_target`, `openblocks.misc.command.flim_flam_failed`, `openblocks.misc.command.luck_current`, `openblocks.misc.command.luck_added`.
- Sounds in the jar's `sounds.json`: `openblocks:annoying.mosquito`, `openblocks:annoying.alarmclock`, `openblocks:annoying.vibrate`, `openblocks:best.feature.ever.fart`. The other eight of the sound prank are vanilla ids (`game.tnt.primed`, `random.explode`, `random.break`, `mob.blaze.breathe`, `mob.endermen.stare`, `mob.ghast.charge`, `mob.zombiepig.zpigangry`, `mob.creeper.say`).
- Creative list: the enchanted books of the three enchantments (`OpenBlocks.java:255-263`, `addAllBooks`; which levels: the library's rule, not checked here).
- Items: `minecraft:enchanted_book`, `minecraft:book`, `minecraft:gunpowder`, `minecraft:dirt`, `minecraft:torch`, `minecraft:ice`, `minecraft:snowball`, `minecraft:ender_pearl`, `minecraft:creeper` (entities) and the vanilla item ids the useless-tool prank drops (all vanilla, no mod item).
- Tags: `c:gems/emerald` for the flim flam book recipes.
- Config rows: the table in `openblocks.parts/base.md` (tomfoolery and features rows, enchant column) already lists the eleven keys of this group.
- No textures or models belong to this part.

## Conductor's answers (they win over the open questions above)

- `TorchBowRecipe` is never registered in the original (nothing refers to it): not ported.
- Bane: `func_77956_u` is "can be enchanted", `func_77948_v` "is enchanted". The prank takes the first main-inventory stack of maximum size 1 that can NOT be enchanted; filled buckets, saddles and potions are such.
- Charged creepers and dyed sheep: spawn or change with entity data, `entity_merge_nbt` or `summon` (`powered: 1b`, `ExplosionRadius: 0b`; a sheep's `Color` byte). No engine gap. The dye value is taken modulo 16.
- `func_77505_b` lists the enchantments an item can get at a power. Skyblock is skipped where the dimension has no sky (`field_76576_e`) or is hell-like (`field_76575_d`): the Nether and the End. The height is min(feet + 150, build top - 6); 250 was the same distance from the old top of 256.
- Caps: 200 snowballs and 15 creepers a trigger as in the original, no server-wide cap: a player's own delay (300 ticks between checks) limits them. `forceNext` skips the delay, so at most one prank per player and tick check.
- `/luck` clamps to the i32 range. `/flimflam` with no effects registered answers with an error line.
- The formula of Last Stand is fixed Rust in this version (groups file, decision on formulas); its default as listed, compared exactly and taken truncated.
- Luck is kept on death? The Java copies nothing, so luck starts at 0 after a death. As the original.
- Explosive's jump: the server or client sets the velocity of the jump itself; no key is pressed, so none can stick.
- `minecraft:emerald` is `c:gems/emerald`.

# OpenBlocks: what the port does otherwise than the original, on purpose or because of the engine

Known and accepted. A difference that is not here is a bug. Tickets are named where a change of the engine would end the difference.

## Decided by the user
- Wrench recipe `i i` / `iii` / ` i ` (the original's clashes with another recipe).
- The paint mixer's sliders mix the colour that is shown.
- The newest 2048 saved inventories are kept.

## General
- Settings that needed a restart are live: doCraneCollisionCheck, explosiveEnchantGrief, spongeStickUseCount, cursorMaxDistance, weAreSeriousPeople, lightUpWhenWorking, projector cone, brightness and grid, flimFlamEnchantmentId.
- Two settings of our own: `guide.maxHalfAxis` (64), `golden_eye.structures`.
- The machines save tank, sides and flags. The big button's time left is saved.
- 23 blocks turn and mirror with a structure block; directions kept in block data do not (flag and fan angle, cannon aim, projector rotation, canvas paint per side; `openblocks-directions-kept`). A turned guide's top points only up, north or west; mirrored, one direction is wrong.
- The formulas in the settings (trophy drop chance, Last Stand) are known only in their default form; any other text is read as the default.
- Creative tab: glass canvas and height map are hidden from the search too. The flag is listed once, as in the original.
- Key B stops the engine's emote wheel where it drops a brick.

## Transport, redstone, simple
- Rope ladder: mobs always pass it (`horizon-blocks-collision`).
- Sponge and stick: range capped at 16; a waterlogged block is dried and stays; wooden and golden axes break the sponge fast too.
- Target: reads its power in its own tick (may move one tick late); strength is a block state cleared after a load; one in an unloaded chunk is left alone.
- Village highlighter: 15 while in a village, sections in one colour. Its own signal does not power it. A wire beside it is followed for at most 64 wires, so a weak or very distant source can be missed; two highlighters side by side in a village power each other.

- What fan, target, bear trap, cannon, path, flag, big button and jaded ladder stand on or hang from is 1.7.10's rule; blocks made since follow the rule of the solid cube (a sea lantern or an observer carries nothing). One falls when the block that carries it changes, not at any neighbour's change.

## XP and machines
- XP orbs are drawn through a following display entity. The XP shower checks its redstone all the time and takes only liquid XP. The tank's light is a block state. `tanks.displayAllFluids` decides about filled tanks in the search only.
- Tanks that balance never hold more than fits: the few mB that do not divide go back to the tanks beside (the original's own tank is then a little over full).
- Tanks never hold more than fits: what the original puts in too much stays with the neighbours.
- A tank in the hand shows XP juice, water and lava with their pictures, any other fluid as a flat colour.
- A water bottle fills no tank (Forge for 1.7.10 counted it as a whole bucket; from memory).
- Vacuum hopper: XP that does not fit stays as an orb. XP bottler and hopper: only whole points; sides and checkboxes switch on press; pressing a tab does not throw the cursor's stack.
- Breaker: the slot that refuses everything is no container; the recipe takes a worn diamond pickaxe; several updates in a tick count once. The placer leaves a filled bucket full.
- Auto anvil: today's anvil prices; the counter rests until both slots are filled (always 42 ticks); the tool slot refuses a plain book; torches stand on it (`horizon-block-support`); `/loot insert` and `item replace` can put anything in the tool slot (`horizon-place-item`).
- Auto enchantment table: shelves, enchantments and chances are today's; Explosive III never appears; state is saved; level held to 1..30 on the server.
- Sprinkler: a reload keeps counter, tank, flags; bone meal shows the game's sparkle; as water it moistens farmland up to 4 blocks away, hardens lava, is not washed away; it does not grow sugar cane, count as being in water, fill an empty bucket, let sand fall in or spread water sideways; particle setting "decreased" drops every 3rd tick (original 5th); drop texture is ours.

## Gadgets, world, decorations
-- Info book: blocks on their pages are shaded; the original draws them without shades, which leaves a canvas a plain white spot. Items are drawn as in the original.
 Pointer: main hand only, stores the dimension as id.
- Sonic glasses: icons last about a second each; player and creeper heads are our drawings; the mapping sound to icon is ours. A sound that starts more than 64 blocks from the eyes gets no icon: the original had no limit, but today's game plays block sounds such as spawners and vaults wherever chunks are loaded (`openblocks-sonic-range-talk`).
- Sky block: the item has the colour of the fog, as `ItemSkyBlock#func_82790_a` asks. Unsure: 1.7.10 may have painted over it, so that players saw a grey block; a look at a real 1.7.10 game settles it (to undo: `tints` in `items/sky.json`).
- Donation station: the button is always disabled. `/ob_inventory` and `/luck` show the engine's usage texts.
- Cannon: shots at more than about 430 blocks fall short (speed limit).
- `/dev/null`: an item it takes in does not fly to the player.
- `/dev/null` refuses what was no block item in 1.7.10 and what came later of the same kinds (signs, banners, berries); bamboo and kelp are placed.
- Sky block: a field with thousands of holes can still show the world behind its far faces (3072 rectangles at most).
- Trophies are drawn with the game's own mob models; the enderman's pearl starts 0.9 above the floor; the mooshroom's grows nothing on lit stone.
- Flying item: onEntityItemUpdate and the expire event are left out.
- Info book: the folder button opens the mod's data folder (`horizon-clientfolder-has`); pages only for registered things; no changelog.
- Radio villager ("Music Merchant"): the jukebox is its job block, so unemployed villagers claim jukeboxes.

## Paint, imaginary, guide
- Loot (technicolor glasses, brush, stencil, sonic glasses, donation station): the original's chance per chest reckoned from the 1.7.10 tables (from memory), at most one of a kind in a chest.
- Paint mixer: selected text in the hex field is not drawn as selected.
- Canvas: at most 127 layers a side, unknown stencils skipped; a stencil layer has one light per side; `/setblock` without `destroy` drops no stencil. Extra paintable blocks of other mods left out. The mixer saves whether it works.
- Imaginary blocks: one rule on both sides, asked with the player's helmet; for up to 3 ticks a client may hold the wrong state; worn crayon glasses use the dye component (`horizon-iclientitemextensions-default`); `imaginary.numberOfUses` reaches only pick block (`openblocks-imaginary-numberofuses`).
- Guide: half axes capped by the setting. Where a creature or chest and stained glass or water lie on one line of sight, the boxes before the creature do not shine over it. Builder guide: at most 256 free cells a click; a stand-in player places the block at the end of the tick.

## Glider, luggage, sleeping bag
- Variometer: its three keys stand in the controls also with `hangglider.enableThermal` off, and do nothing then (the game lists its keys before it reads a mod's settings).
- Glider: who holds one that is not out within 1.5 blocks of a gliding player is drawn without it (`horizon-items-drawing`); the thermals' day is UTC; a respawned glider has a new identity.
- Luggage: a creative player with a full inventory leaves it where it stands; `/kill` removes it; built on the engine's wolf.
- Sleeping bag: the sleeper lies the way they look; Leave Bed shows; the night is skipped after about 100 ticks asleep; a dropped bag does not teleport its next wearer; the sleeper wakes when the ground under the bag is removed; it cannot replace a chest piece with Curse of Binding except in creative.

## Enchantments and pranks
- Explosive: the blast comes one tick after the hit; a creative player's hit makes none; the boost waits for the next jump; level 2 at power 28-32 (25-35), level 3 never by cost (`horizon-enchantment-costs`).
- Last Stand: armour or XP changed in the tick of a hit counts from the next.
- `/luck` stops at the largest number; with the enchantment off `/flimflam` answers "Invalid flim-flam name"; useless tools get today's enchantments; dead players get no pranks; newer mobs count as mounts except phantoms, glow squids and the like.

## Graves
- Deaths in the End and the Nether get graves near the bottom; height band -58..313; lava gives way to a grave (as in 1.7.10); equal stacks are not merged; a creative placer's copy includes the off hand; bats count towards the 5 guards; with `requiresGraveInInv` on and no grave carried the items drop as in vanilla (the original deletes them).
- Store files: times in UTC, off hand saved too; `/ob_inventory restore` moves what lay in a slot instead of overwriting it; a dead player is refused.

- With `show_death_messages` off the grave's text is simpler: a fall is always "from a high place", a bed's explosion an explosion, no team colours.

## Maps
- Maps whose file is damaged stay unreadable; new ones go on.
- Heights in 16 bits; numbers at most 128000, a missing record is made new; copying needs exactly the two items; if a pipe puts several maps into a projector one stays and the rest pop out.
- Cartographer: arrows pass through it; explosions hit it anywhere in its box; its owner in another dimension: it stays; coordinates in our own letter shapes.
- Projector: with ground below height 32 the cone is drawn before the world's water; a map nobody saw for about 10 s is freed and made again.

## Crane, golden eye, golden egg
- Crane: line clamped to 0.25..10.0 (Java 10.05); the collision check runs on the player's own client; a carried block that breaks drops its contents too; `/kill` of a magnet drops the block, a new magnet appears; carried blocks are always placed or dropped when the magnet ends; the carried block is shown by an unsaved `minecraft:block_display`.
- A command block is never lifted.
- What the magnet and the golden egg lift is 1.7.10's list; newer full cubes, pillars too, are lifted.
- A carried block with no free cell around it, let go in lava or fire, takes the place of the lava or fire (the original drops it to burn). A button or plate lifted while pressed comes up again. Double slabs, snow layers and candle cakes drop as all their parts.
- Golden eye: rests 20 ticks between learn and throw; a structure more than 16 chunks away can be passed over for a farther one; two eyes with a pearl craft nothing (the original swallows one); `/give` refuses damage 100.
- The golden egg's beams vanish behind stained glass, and so by the code should the crane's and cannon's lines and part of the projector's and cartographer's drawing (`openblocks-golden-eggs`): the engine has no stage between creatures and see-through blocks (`horizon-render-stage`).
- A trophy, flag, guide or imaginary block shows nothing for the moment until the server's data comes; a paint can's lid has the default colour, a full tank looks empty and a canvas plain that long (`openblocks-placed-paint`, `horizon-give-client`).
- Golden egg and Mini Me: a lifted block that falls out of the world returns to its place; protected land is not lifted; only the base skin layer is drawn; skins only from players in the player list; built on the engine's wolf.

## Switched-off blocks and items

- A block or item switched off (`blocks.<name>`, `items.<name>`) stays registered: what stands or is carried works on, `/give` and `/setblock` know it. The original does not register it, so it vanishes from the world.
- These switches are live: graves, trophies and the info book at once; recipes, loot and creative tabs at the next `/reload` or world open. The original reads them at the start.
- With `blocks.elevator` off rotating elevators still lift; the original's stop too.
- With the thing off, the paint mixer makes no can of milk, the drawing table no stencil, an empty map no height map.
- The creative tab keeps its flag icon with `blocks.flag` off; the original shows a sponge. `blocks.canvasglass` has no visible effect.
- A glass canvas set with a command, with nothing painted over, shows its own picture (the one of its item); in the original it shows the plain canvas. In play there is no such block: a glass canvas is always glass that was painted.
- `flimFlamEnchantmentId` of 0 or less also removes the recipes of its four books, as in the original.
- A recipe of another mod that names a switched-off item as one of several choices is removed as a whole.

## Unsure or tiny
- How blocks and the hang glider lie in the hand, and which side an icon shows, is reckoned from the original's code and from memory of Forge, not compared with a running 1.7.10. By the same reckoning the grave, target and other blocks with a drawing of their own would be held at another angle, and the drawing table and XP bottler would show their backs in a slot; ours show the front (`openblocks-other-blocks`). A mob trophy's slot may have shown the mob from behind.
- The crane's line starts 0.2 blocks lower for others while its wearer sneaks; the crane backpack is 0.3 pixels larger on each side; the magnet trails a walking player by a few ticks. Armour stands, zombies, skeletons and piglins show a worn crane, mannequins do not.
- `/luck` shows an extra optional `[more]` in its hint and answers with the player's name; an unknown player gets the game's own error line.
- A broken grave throws a full stack in several piles. The prank's ice bowl may form at height 314 instead of 250.
- Entities of mods are not moved by `/tp`. The golden eye works from the off hand too; `/kill` drops it. While the skin of a new name is looked up, a Mini Me has no owner for a moment.
- A sprinkler does not stand on another mod's block that has a full top but is no opaque cube.
- The luggage often waits on the far bank of a river until its owner is 10 blocks away; the original probably did too.

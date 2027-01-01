# Final tests

The last phase of a mod's code: after the code is marked complete, before any new art and before the rename. `make final-tests MOD=<id>` lists what is left, and `scripts/rename_mod.py` refuses a mod until nothing is.

**A mod passes with all 50 tests under "Every mod" and its own 5.** Its own 5 cover what no other mod does. A new mod gets its 5 here, under its id, before its code is called complete.

Results go in `planning/mods/<id>.final.json`, by test number (`1` to `50`, `u1` to `u5`):

```json
{
  "16": {"result": "pass", "scenario": "name of the contract scenario that proves it"},
  "1": {"result": "pass", "how": "what was done in the game, and what was seen"},
  "24": {"result": "n/a", "why": "the mod has no fluids"}
}
```

- Use a scenario wherever the harness can do it. `how` is for what it cannot do, such as two players or a real launcher.
- `n/a` needs a reason, and is never allowed for the mod's own 5.
- A failure is fixed in the code, then the test is run again. Never change the test to fit the code.
- Test 50 needs the new art, so it is checked after the art is drawn, before the mod is published.

## Every mod

1. Two players take from the same machine slot in the same tick: one gets the item, the other gets nothing.
2. A player disconnects with a screen open and an item on the cursor: the item is kept, once.
3. One player breaks a machine while another has its screen open: the screen closes and every item drops once.
4. The mod starts and plays on a dedicated server, with no client code loaded there.
5. A player whose mod version differs from the server's gets a clear message, not a crash or a wrong world.
6. The game is killed in the middle of a save: on the next start nothing is doubled, and no more is lost than the time since the last save.
7. A world saved with the last released version opens in this one: every block, item and setting is still there.
8. The mod is removed, the world is saved, and the mod is added back: the world opens both times.
9. The world closes in the middle of the mod's longest action: after reopening, the action goes on or ends cleanly.
10. A saved value is missing, negative or far too large: the block loads with a safe value and the game goes on.
11. A structure, pipe or cable crosses into an unloaded chunk: nothing is lost, doubled or loaded by force.
12. The far end of a link unloads while something is being sent: it waits or comes back.
13. Something the mod launched flies into unloaded chunks: it stops or is saved, and never loads chunks without end.
14. A machine at a chunk border loads before its neighbour: it connects once the neighbour is there.
15. Two things keep the same chunk loaded and one is removed: the chunk stays loaded until both are gone.
16. Shift-click, number keys, drag, double-click and drop in every slot of every screen: no item is lost, doubled or put in a slot that refuses it.
17. A machine is broken in the tick it finishes: either the input or the output drops, never both or neither.
18. A piston, an explosion and an Enderman each act on a full machine: its contents are kept, dropped once, or destroyed as the original does.
19. The output slot holds the same item with another name, damage or data: the two are never merged.
20. A recipe leaves something behind, such as a bucket, and there is no room: the machine waits, and nothing is lost.
21. A network is joined into a loop: energy and items do not grow, and the game keeps its speed.
22. A store is filled to its limit and past it: the number never wraps or goes negative.
23. Very small amounts are moved 1,000 times: the total at the end is the total at the start, less the losses the mod names.
24. Two different fluids reach one tank or pipe in the same tick: one is refused, and neither is lost or changed.
25. Two stores feed each other for 10 minutes: the total never grows.
26. Another mod adds the same recipe or tag: both mods load, and the log names the clash.
27. A mod it needs is missing, turned off or too old: the game says which one and still starts.
28. The mods load in the opposite order: the mod behaves the same.
29. Another mod's ore or ingot with the same tag is used in every recipe: the result is the mod's own, and the yield is the same.
30. Another mod uses the same key or changes the same game behaviour: both still work, or the key can be changed.
31. Every block is placed and used at the lowest and the highest build height.
32. Every machine with a range or a structure works at negative coordinates, across 0 as well.
33. The mod works 10 million blocks out and at the world border, and nothing crosses the border.
34. The mod's water, beds, explosions and daylight rules hold in the Nether and the End.
35. The mod is added to an old world: old chunks stay as they were, and new chunks get its ores and biomes.
36. A player dies with a screen open and wearing the mod's gear: everything drops once, or stays with `keepInventory`.
37. Adventure and spectator players click every block: they can change nothing that they should not.
38. A machine or tool gives an item to a player with a full inventory: it drops at their feet.
39. Every item is used from the off hand, and with a mod item in each hand: only one acts, and it is the right one.
40. A player changes dimension while flying, riding, or charging an item: no state is left behind.
41. 1,000 of its busiest machine run together: the game holds 20 ticks a second.
42. The mod runs for 4 hours: memory and the number of entities stop growing.
43. Sleeping, `/time set` and `/tick freeze` while machines run: nothing skips, runs twice or stays stuck.
44. A very large explosion hits a base full of its blocks: the game recovers, and nothing is doubled.
45. A redstone clock switches every block that reacts to redstone each tick for 5 minutes: nothing is doubled or stuck.
46. The exact file that players download is installed through the launcher into a clean game: it starts, and a new world works.
47. Every screen and tooltip fits at every GUI scale, in a small window and in a language with long words.
48. Its blocks, items and glass draw correctly with a resource pack and with shaders.
49. Every sound is heard in a game with sound on, at the right time, and stops when it should.
50. After the art: every new picture is laid beside the original's, and its outline is not the original's recoloured.

## advanced_rustchines

1. Let each machine spin up to full speed, cut its power, then restore it: speed falls and climbs again, and full speed is never kept for free.
2. Save and reload with a supplement half used up in the Rotary Macerator: the same number of uses is left.
3. Take the supplement out in the middle of a grind: no crash, and the result is the plain one.
4. Give the Singularity Compressor 1 item of a recipe that needs 8: it does not start and takes nothing.
5. With Equivalent Rust 2, grind iron ore and sell the refined iron dust for EMC: it is never worth more than the ore.

## applied_energistics

1. Put a 64th kind of item into a cell that holds 63 kinds: it is refused and stays with the player.
2. Point two storage buses at one chest and take its only item from two terminals: one item comes out.
3. Order an item that needs three levels of crafting, and take an ingredient out by hand halfway: the order waits, and nothing vanishes.
4. Cut the cable between two halves of a network while a terminal is open: each half shows only its own items.
5. Pull a cell out of the drive while a terminal still shows its items, and click one: nothing is handed out.

## blood_rust

1. Let the altar run dry in the middle of a craft: progress falls as it should, and the item stays on the altar.
2. Two players use orbs, one of them offline: each ritual and sigil draws only from its owner's network.
3. Break one rune stone of a running ritual: it stops at once and takes no more life essence.
4. Take a capacity rune off a full altar: its life essence is cut to the new limit and never goes negative.
5. Empty the owner's network while the alchemy table works: it stalls, and goes on once there is life essence again.

## buildrust

1. Mark out a quarry, let it dig to bedrock, and reload in the middle: it goes on at the same block and lays no second frame.
2. Overfill a pipe past its item limit: it bursts as set, and the items drop once.
3. Run a combustion engine with no coolant until it overheats: it explodes at its own range, and a cooled one beside it does not.
4. Save a house with the Architect Table and build it with the Builder while one material is missing: it waits for that block, then finishes the exact copy.
5. Use gates with pipe wires of all four colours in one pipe: each signal reaches only its own colour.

## ccrustsensors

1. Read a sensor from a Lua program while its target block is broken: the program gets "no target", not an error that stops the computer.
2. Call every sensor function on a sensor with no module card: each answers "no card in slot" or false.
3. Put a card with a channel above 10 into a sensor and a controller: it has a name and works.
4. Unload a remote sensor's chunk, then ask the controller for a new channel: the sleeping sensor keeps its own.
5. Blow up a sensor with cards inside: each card drops once.

## charging_rustbench

1. Charge 12 items at once with 16 overclockers: every item fills, and the energy taken is exactly the energy given.
2. Mix items of different tiers on a low bench: those above its tier are left alone and the rest charge.
3. Put a full battery in the source slot with no cable: it empties into the 12 items, and no energy is lost.
4. Add and remove transformer upgrades while a stronger cable is connected: it explodes only when over the limit at that moment.
5. Take a tool out in the tick it is charged: the charge is on the tool or in the bench, never in both.

## compact_solrust

1. Put glass, leaves, a slab and a solid block above an array: it makes power only where the sky rule allows.
2. Go through sunset, rain and thunder: output stops and starts at the same moment for all three arrays.
3. Connect each array to each cable tier: only a cable or machine too weak for its packet is destroyed.
4. Wear a solar hat with charged and empty gear: it charges what is worn in the right order, and only under open sky.
5. Place 64 low arrays and one high array side by side: both make the same power over 5 minutes.

## computercraft

1. Run `while true do end`: the program is stopped with its message, and the world never stutters.
2. Send a turtle over a chunk border and into unloaded chunks while it runs a program: there is still one turtle, and its items are all there.
3. Build an 8 by 6 monitor, break the middle one while a program writes to it: the rest split into valid screens, and the program gets an event.
4. Ask for files outside the computer's own folder with `..` and absolute paths: every try is refused.
5. Edit a file on a floppy disk, and pull it out during the write: the disk holds the old file or the new one, never half.

## dimensional_anchors

1. Place anchors up to the player's quota and one more: the last stays off and says why.
2. Log out the owner: the chunks stay loaded or not as the offline setting says, and the same after a restart.
3. Change the radius from the largest to the smallest: exactly the chunks that are left stay loaded.
4. Let the fuel run out with nobody near: the chunks unload, and adding fuel loads them again.
5. Place an anchor with a dispenser and with a command: it does nothing until a player turns it on.

## equivalent_rust_2

1. Go round every recipe and smelting loop, other mods' too: no loop ends with more EMC than it began with.
2. Learn an item with an enchantment, a name or contents, then make it: the copy is the plain item.
3. Put a Watch of Flowing Time beside collectors, relays and furnaces: they speed up, never lose or double EMC, and the game keeps its speed.
4. Fill a condenser to the top with a Klein Star and cheap blocks at once: EMC stops at the limit, and no item is eaten for nothing.
5. Fly with the Swiftwolf ring until its fuel ends in the air: flight stops, and no charge is left below zero.

## extra_rustpipes

1. Put three teleport pipes on one frequency and send 1,000 items: all arrive, shared out, and none goes back to where it came from.
2. Give two players the same private frequency number: neither gets the other's items.
3. Connect a power teleport pipe to a receiver with pipes on several sides: power out is never more than power in.
4. Set a distribution pipe to 1, 2 and 3 items for three sides: 60 items split 10, 20 and 30.
5. Switch a redstone pipe as an item passes through: the signal turns on once for each item, and off after the last.

## ferris_weaponry

1. Reload a musket halfway, change slot, and come back: loading goes on or restarts as it should, and never fires without a round.
2. Swing a flail and change slot, die, or go through a portal while the ball is out: the ball comes back or vanishes, and there is never a second one.
3. Two players use the same kind of halberd, one in stab mode: each keeps their own mode.
4. Light dynamite and hold it, throw it, and dispense it: it never explodes in the hand, and each stick explodes once.
5. Turn the musket off in the settings and fire every kind of ammunition from a dispenser: no crash.

## forustry

1. Breed the same two bees 1,000 times: each trait appears about as often as its genes say.
2. Let a queen die with the apiary full: exactly 1 princess and the right drones come out, or wait for room.
3. Break one alveary block while a queen works: the alveary stops, and the queen and her products are not lost.
4. Let bees pollinate a leaf and harvest it with a grafter: the sapling carries both parents' genes, also after a reload.
5. Fill each backpack by walking over items with two backpacks in the inventory: each item goes into one, and only the right kind.

## gravrust_gun

1. Pick up a full chest, carry it over a chunk border, and launch it: one chest lands, with every item in it.
2. Hold a block and die, log out, and change dimension: the block is put down once.
3. Launch a block at a place where it cannot stand: it drops as an item or moves aside, and is never lost.
4. Two players grab the same mob in the same tick: one holds it.
5. Launch a creeper at a wall and at a player: it explodes once, where it hits.

## ic2_nuclear_control

1. Point a thermal monitor at a reactor and cross its set heat slowly, up and down: the signal changes at the set number and does not flicker.
2. Break the reactor that a card points to: the panel says the target is gone and does not freeze on the last number.
3. Join extenders into a large panel, then break one in the middle: the picture fits the part still joined.
4. Send a stronger packet than an energy counter allows: it breaks at its own place, and the count before it was right.
5. Put a sensor card's target in an unloaded chunk or another dimension: the panel says out of range and does not load the chunk.

## inrustrialcraft_2

1. Run a reactor to meltdown: it heats, burns and explodes at the heat its plating sets, and cooling it in time stops all of it.
2. Send each voltage into each cable and machine: exactly the ones too weak burn or explode.
3. Run EU over the longest line of each cable: the loss is right at each length, and none arrives past the limit.
4. Cross crops for many generations: growth, gain and resistance stay inside their limits, and weeds spread only to bare sticks.
5. Run a mass fabricator with and without scrap until its output is full: the matter made is exact, and a full output uses no scrap.

## mrfs

1. Start a field through a house: it fills only air, and no wall, chest or bedrock is replaced.
2. Cut the projector's power with the largest field up: every field block goes, and none is left after a reload.
3. Walk into the field as the owner, a guest with a card, a guest whose card just ran out, and a stranger: each gets what their rights say.
4. Turn on two overlapping fields, with fusion and then with a jammer: they share the inside, or the right projector burns out.
5. Put a camouflage block in the projector: the whole field takes that look, and gives no such block when broken.

## mystcraft

1. Write an age with symbols that contradict each other: the age is made, can be entered, and its instability shows.
2. Enter the same age from two books and after a restart: it is the same place, not a new world.
3. Close or break a link portal as an entity goes through: it arrives once, or stays.
4. Let decay spread in an unstable age for an hour: it stays in that age and never reaches the Overworld.
5. Throw the linking book into the void or burn it inside an age: the player can still leave as the rules say, and the game does not crash.

## not_enough_items

1. Send give and set-slot messages as a player without the right: the server refuses each one.
2. Open the recipe view for every item of every mod in the pack: no crash, and no empty page.
3. Search while the item list is still loading: the game does not stall, and the result is complete once it is loaded.
4. Press the recipe fill button with some ingredients missing and a nearly full inventory: nothing is lost or doubled.
5. Use the magnet, the delete button and a saved inventory in survival without the right: none of them works.

## oxidized_chests

1. Upgrade a full chest through every tier without opening it: every item keeps its slot, and the facing stays.
2. Use an upgrade while another player has the chest open: it is refused, and the upgrade is not used up.
3. Blow up each tier, full: only obsidian stands, and the others drop their contents once.
4. Put hoppers on every side of the largest chest: they reach the first slot and the last.
5. Look at a crystal chest as its contents change: the shown items follow, for every player near it.

## oxidized_pressure_plates

1. Send a player, a mob, an item, an arrow and a cart over every plate: only the kind it names presses it.
2. Stand a player and a mob on one plate, then take the right one away: it lets go while the other still stands there.
3. Press every silent plate in a game with sound on: none of them clicks, and the plain ones do.
4. Look at a shrouded plate from every side: it cannot be seen, and can still be aimed at and broken.
5. Stand on a plate in sneaking, flying low, riding and spectator mode: only the ones that touch it press it.

## oxidized_shards

1. Kill a mob with a shard for it in several slots: only the first one in order gains a soul.
2. Take a shard over each tier's number by one kill and by many at once: the tier changes at exactly that number.
3. Run each tier of soul cage with nobody near, in light, and switched by redstone: each spawns only as its tier allows.
4. Let a cage fill its area: it stops at its mob limit, and starts again after some are killed.
5. Kill mobs that came out of a cage with the shard in hand: they give souls only if the rules say so.

## power_converters

1. Turn EU into MJ and back 1,000 times: each round loses a little, and never gains.
2. Put two engines' worth of machines beside one energy link: together they never take more than it holds.
3. Reload a half-full generator: its liquid and its EU are both still there.
4. Power the water strainer with redstone for an hour: its tank stops at 5,000.
5. Remove each power mod it joins, one at a time: the game starts, and the blocks for the others still work.

## rustbm

1. Launch a missile from each launcher tier at a target thousands of blocks away: one explosion, in the right place, also when nobody is near.
2. Shoot a missile down with an anti-ballistic missile and with a sentry: neither explodes at the target.
3. Set off red matter and the antimatter bomb beside bedrock, water and a chunk border: each stops by itself and leaves no endless entity.
4. Type a wrong code and another player's code into the launch and sentry screens: nothing launches, and no friend is shot.
5. Put a rocket launcher, radar and EMP in one place: the EMP switches off what is in range, and it all works again later.

## rustpower_2

1. Move a frame with machines, wires and running tubes on it: everything arrives once with its contents, and wires join again.
2. Push a frame against bedrock, and one over 1,000 blocks: it does not move, and nothing is torn off.
3. Run an endless loop on the 6502 computer: the world keeps its speed, and the computer can still be reset.
4. Put eight microblocks of different materials in one block and break one: only that one drops, and the rest stay solid.
5. Send 16 colours over one bundled cable through a full logic circuit: no colour leaks into another, and the timing is the same after a reload.

## rusty_nether_ores

1. Mine an ore beside others 1,000 times: a neighbour is set off about as often as the setting says.
2. Mine with Silk Touch, with a machine and with an explosion: each one sets off ores and anger exactly as its rule says.
3. Mine with zombified piglins at 31 and 33 blocks: only the near ones attack.
4. Set off one ore in a large vein: the chain ends by itself, and the game does not stall.
5. Hurt one hellfish near hidden ones: the near ones come out, and each breaks only its own block.

## rustybiomes_xl

1. Make the same seed twice: every biome, tree and plant is in the same place.
2. Fly across 5,000 blocks of new land: all 28 biomes appear, and no tree is cut off at a chunk border.
3. Walk, fall, ride and swim into quicksand: it slows and sinks each one, and a player can still get out.
4. Grow every sapling, the 2 by 2 ones too, under a low roof: a tree grows where it fits, and nothing above is replaced.
5. Place quarter logs at every corner and turn them with the log turner: the four join into one trunk.

## rustyrails

1. Join 10 carts into a train, and send it over chunk borders, switches and a reload: the links hold, and no cart is doubled.
2. Let a boiler run dry while hot, then pump water in: it explodes, and one that was left to cool does not.
3. Take a high-speed cart round a corner and onto plain track: it derails at that speed and not below it.
4. Put two trains on one signalled track: the signal turns red in time, also when one of them unloads.
5. Run the tunnel bore out of rails, ballast and fuel in turn: it stops, and goes on at the same place when filled.

## tconstruct

1. Build every tool from every mix of materials: durability, speed and damage are what the parts add up to.
2. Wear a tool down to 0: it breaks but stays, keeps its modifiers, and works again once repaired.
3. Break one wall of a full smeltery: the metal is kept or lost as the rules say, and never doubled when it is rebuilt.
4. Melt two metals that alloy while one of them is being poured: the totals in and out match.
5. Add a modifier when none are left, and one that clashes with another: both are refused, and the item is not used up.

## thaumrust_3

1. Drain an aura node to 0 with many wands at once: it never goes negative, and it slowly fills to its old level.
2. Spill flux into one node until events start: they stay near that node, and stop after it is cleaned.
3. Break a cell of the infernal furnace while it smelts: the structure falls back to its blocks, and a Blaze comes out once.
4. Send golems with every core into blocked paths and full chests: none gets stuck for good, and no item or XP is doubled.
5. Break, push and blow up another player's warded stone: it stays or comes back with the same owner.

## thaumrust_4

1. Solve a research note with every link, then leave in the middle: the points used and the note agree after a rejoin.
2. Take a pedestal item away during an infusion: instability acts, and the centre item is not lost without a cause.
3. Scan the same thing as item, block and entity: points are given once.
4. Gain warp up to each level: its effects start there, and go when the warp is removed.
5. Enter the Outer Lands by two portals and close one: the maze is the same, and the way back still works.

## thermal_rustpansion

1. Link tesseracts across two dimensions and unload one end: nothing is sent into nowhere, and it goes on when it loads.
2. Set all 6 sides of every machine to each colour, then turn the machine: the sides turn with it, and take and give only as set.
3. Make cobblestone, stone and obsidian in the Igneous Extruder: each uses exactly the water and lava it names.
4. Smelt ore with rich slag and sell the results back through every machine: no loop makes metal from nothing.
5. Set a private tesseract frequency as one player and use it as another: it is refused.

## tubestuff

1. Pull from the duplicator with a pipe, a hopper and by hand as a player without rights: only an operator can place or open it.
2. Ask the buffer for a slot number outside 0 to 17: it says "Slot number out of range" and keeps working.
3. Fill the Black Hole Chest with a very large number of items, and reload: the count is exact.
4. Let the automatic crafting table use a recipe that gives back its bucket and has a full output: it waits, and nothing is lost.
5. Put a jammer near a retrievulator that is pulling: it stops, and no item is left between the two.

## twilight_forust

1. Throw a diamond into pools of the wrong size, shape and border: only the right pool opens, and the diamond is used once.
2. Go through the portal 20 times and from two places close together: each trip comes back to where it began, with no extra portals.
3. Skip a boss and try the next area: its barrier holds, and falls once the boss is dead.
4. Die with each charm, and with several at once: the right one is used first, only that one, and the items come back once.
5. Take apart every item at the uncrafting table, then craft it again: no loop makes an item from nothing.

## wireless_redstone_cbe

1. Put 10 transmitters on one frequency and switch off all but one: receivers stay on until the last is off.
2. Use another player's private frequency by block, remote and message: every way is refused.
3. Jam a receiver through a wall and in the open: only the open one is jammed, and it comes back after its time.
4. Hold the remote and log out, change slot, drop it or die: the signal ends each time.
5. Put the same frequency in two dimensions: a signal in one does not reach the other.

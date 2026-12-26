"""Writes planning/mods/equivalent_rust_2.features.json: the outline of every block and item, with the
attributes a player must find each one doing (from planning/mods/equivalent_rust_2.parts/, the 1.4.6.5 facts).
Run with `python mods/equivalent_rust_2/gen_outline.py`; the contract files merge over this."""

import json

from gen_lib import MOD, ROOT, write

PARTS = ROOT / "planning" / "mods" / f"{MOD}.parts"
OUTLINE = ROOT / "planning" / "mods" / f"{MOD}.features.json"
CONTRACT = ROOT / "planning" / "mods" / f"{MOD}.contract"

COLOURS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
           "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]

# Each id: its attributes, "L<level>: ..." (2 item use, 3 block function, 4 interaction, 5 persistence, 6 automation).
ATTRS = {
    # Blocks.
    "energy_collector_mk1": [
        "L3: adds light+1 time units per tick (1 at light 0, 16 at light 15 or with no sky), 80 units per klein point or fuel step",
        "L3: right click opens an 11-slot GUI: slot 0 working item, slots 1-8 inputs, slot 9 output, slot 10 lock",
        "L3: its sun bar shows (light+1)*12/16 and its time number shows collector time/80",
        "L4: passes its energy to an adjacent power acceptor (condenser, relay), split evenly across the accepting sides",
        "L5: keeps its items, sun time and accumulated time across a chunk reload; breaking it loses the time",
    ],
    "energy_collector_mk2": [
        "L3: adds 3 times light+1 time units per tick",
        "L3: right click opens a 15-slot GUI: slot 0 working item, slots 1-12 inputs, slot 13 output, slot 14 lock",
        "L4: passes its energy to an adjacent power acceptor, as the mk1 collector does",
        "L5: keeps its items and collector time across a chunk reload",
    ],
    "energy_collector_mk3": [
        "L3: adds 10 times light+1 time units per tick",
        "L3: right click opens a 19-slot GUI: slot 0 working item, slots 1-16 inputs, slot 17 output, slot 18 lock",
        "L4: passes its energy to an adjacent power acceptor, as the mk1 collector does",
        "L5: keeps its items and collector time across a chunk reload",
    ],
    "dark_matter_furnace": [
        "L3: right click opens a 19-slot furnace: slot 0 fuel, slot 1 smelt input, slots 2-9 feed inputs, slot 10 output, slots 11-18 overflow",
        "L3: alchemical coal burns 1600 ticks, mobius fuel 6400, aeternalis fuel 25600 (burn values divided by 16)",
        "L3: smelts one item every 9 ticks with no pedestal or watch slowdown",
        "L4: an ore smelted in it gives a bonus output in half the smelts",
        "L6: from the top side it takes fuel into slot 0 only; the other sides move items in slots 1-18",
    ],
    "red_matter_furnace": [
        "L3: right click opens a 27-slot furnace: slot 0 fuel, slot 1 smelt input, slots 2-13 feed inputs, slot 14 output, slots 15-26 overflow",
        "L3: fuel burn values are divided by 48: alchemical coal burns 533 ticks, aeternalis fuel 8533",
        "L3: smelts one item every 3 ticks with no slowdown",
        "L4: an ore smelted in it always gives one extra output",
        "L6: from the bottom side it takes fuel into slot 0 only; the top side fills slots 1-13 and the other sides take slots 14-26",
    ],
    "dark_matter_block": [
        "L3: a block with no logic: it never ticks and draws the dark matter side texture on every face",
        "L3: its hardness is 1000000 and breaking it drops one of itself",
    ],
    "red_matter_block": [
        "L3: a block with no logic: it never ticks and draws the red matter side texture on every face",
        "L3: its hardness is 2000000 and breaking it drops one of itself",
    ],
    "antimatter_relay_mk1": [
        "L3: right click opens an 8-slot relay: slot 0 klein star drain, slots 1-6 fuel inputs, slot 7 klein star charge",
        "L3: destroys one fuel item every 20 ticks and stores its EMC, up to 100000 EMC",
        "L4: sends up to 64 energy units per tick to adjacent non-relay power acceptors, never to another relay",
        "L4: a klein star in slot 0 drains its points into the store, a klein star in slot 7 is charged from it",
        "L5: keeps its stored energy and items across a chunk reload",
    ],
    "antimatter_relay_mk2": [
        "L3: right click opens a 14-slot relay GUI: slot 0 klein star drain, slots 1-12 fuel inputs, slot 13 klein star charge",
        "L3: destroys one fuel item every 20 ticks and stores its EMC, up to 1000000 EMC",
        "L4: sends up to 192 energy units per tick to adjacent non-relay power acceptors, never to another relay",
        "L5: keeps its stored energy and items across a chunk reload",
    ],
    "antimatter_relay_mk3": [
        "L3: right click opens a 22-slot relay GUI: slot 0 klein star drain, slots 1-20 fuel inputs, slot 21 klein star charge",
        "L3: destroys one fuel item every 20 ticks and stores its EMC, up to 10000000 EMC",
        "L4: sends up to 640 energy units per tick to adjacent non-relay power acceptors, never to another relay",
        "L5: keeps its stored energy and items across a chunk reload",
    ],
    "nova_catalyst": [
        "L3: redstone power on an adjacent face lights its fuse, and the block is replaced by a primed nova",
        "L3: the primed nova explodes with size 8 when its fuse runs out",
        "L3: broken unlit, it drops one of itself",
    ],
    "nova_cataclysm": [
        "L3: an explosion that destroys it primes a cataclysm with no fuse, so it explodes at once",
        "L3: lit by a player break, it spawns a cataclysm primed entity",
        "L3: broken unlit, it drops one of itself",
    ],
    "alchemical_chest": [
        "L3: right click opens a 104-slot chest of 8 rows of 13",
        "L4: a repair charm in any slot repairs one damaged item in it by 1 durability every 21 ticks, except charged items",
        "L4: a Void Ring or Gem of Eternal Density in any slot turns on condensing into the chest",
        "L4: a Black Hole Band in any slot turns on the attraction of item entities and loot balls within 10 blocks",
        "L5: breaking it drops its stacks in splits of 10 to 30 items",
    ],
    "energy_condenser": [
        "L3: right click opens a 92-slot GUI: slot 0 target at the top left, slots 1-91 a 13 by 7 input grid",
        "L3: absorbs one input item per tick by its EMC into a buffer of up to 10000000 EMC",
        "L3: makes one target item for each target's EMC stored; the GUI shows the buffer as EMC",
        "L3: a damaged target is worth 0 EMC (the original drops the share of durability left), so nothing is made or taken in",
        "L4: accepts energy from an adjacent collector or relay side while it can condense, up to the buffer cap",
        "L5: keeps its stored EMC and items across a chunk reload",
    ],
    "transmutation_tablet": [
        "L3: right click opens the transmutation grid, the same GUI as the tablet item",
        "L5: the grid's knowledge and energy are saved per player in the world",
    ],
    "interdiction_torch": [
        "L3: each tick pushes mobs, arrows and fireballs within 6 blocks away from it, adding 0.22 along x and z",
        "L3: scans an 11 by 11 by 11 box around it, players are skipped",
        "L3: can be placed on a solid face at its x and z neighbours or on the block below",
        "L4: a torch of damage 0 in an alchemical chest sets its interdiction flag",
    ],
    "dark_matter_pedestal": [
        "L3: right click toggles the effect of the item on it, with a 20 tick cooldown (60 for the volcanite and evertide amulets)",
        "L3: sneak right click opens a 1-slot GUI",
        "L3: holds one pedestal item; any other item put in is dropped as an item",
        "L4: a redstone signal toggles the effect, except the Archangel's Smite, which only the player can toggle",
        "L5: breaking it drops its item",
    ],
    # Items.
    "philosophers_stone": [
        "L2: right click on stone gives cobblestone, on cobblestone gives stone; sneak gives grass or dirt from cobblestone",
        "L2: the area is a cube of side 2 x charge+1 (charge 4: 729 blocks), a 3 by 3 line of charge^2+1 deep, or a panel of side 2 x charge+1",
        "L2: the mode key cycles cube, line, panel; chat says 'Philosopher Stone transmuting in a cube.'",
        "L2: right click on an oak log or oak leaves changes the meta bits of that block only",
        "L2: each charge step, by the charge key, raises the charge level to 4; sneak with the charge key removes one",
        "L5: the charge level and transmute mode are kept on the stack",
    ],
    "destruction_catalyst": [
        "L2: right click on a block breaks a 3 wide area (charge+1)^2 deep in the face direction",
        "L2: breaks only blocks whose hardness is 0 to 10, unbreakable blocks are kept",
        "L2: each broken block costs one fuel point; with no fuel it refills from an item (alchemical coal adds 64)",
        "L2: a 5 tick cooldown separates uses",
        "L4: the drops of one use go into one loot ball thrown at the clicked block",
    ],
    "hyperkinetic_lens": [
        "L2: right click in air fires a hyperkinesis projectile of power = charge (0 to 3), with fuel cost 1, 2, 4 or 6",
        "L2: a projectile that hits a block with fuel explodes with strength 1 at charge 0 and 7 at charge 3",
        "L2: a player within 2 + power blocks of the hit point stops the projectile with no explosion",
        "L2: a projectile that hits a block with no fuel is removed without an explosion",
    ],
    "catalytic_lens": [
        "L2: right click on a block breaks a 3 wide area (charge+1)^2 deep, as the destruction catalyst does",
        "L2: right click in air sweeps from the player (ItemHyperCatalyst.java:313-321, destruct sound and doBreak2); right click on a block sweeps from the block",
        "L2: the release key fires a hyperkinesis projectile of power (charge+1)/2, cost 1 to 4 by charge (ItemHyperCatalyst.java:328-333)",
        "L2: its maximum charge is 7",
    ],
    "divining_rod": [
        "L2: right click on a block sends chat 'Divining suggests a value around N' with the average EMC of a 3 by 3 by 3 scan",
        "L2: the scan starts from the clicked block along the clicked face's axis, the other two axes are 3 wide",
        "L2: a scan takes 2 fuel points and starts a 60 tick cooldown",
    ],
    "divining_rod_mk2": [
        "L2: the toggle key switches between short (3x3x3) and mid (16x3x3) range, chat names the range",
        "L2: the chat also gives the best EMC found, a mid scan takes 4 fuel points, and the cooldown is 30 ticks",
    ],
    "divining_rod_mk3": [
        "L2: the toggle key cycles short (3x3x3), mid (16x3x3) and long (64x3x3) range",
        "L2: the chat gives the best, second and third EMC found, a long scan takes 8 fuel points, and the cooldown is 20 ticks",
    ],
    "low_covalence_dust": [
        "L4: the Talisman of Repair uses one low covalence dust to repair wooden, stone, leather and fishing rod items",
        "L2: stacks; right click does nothing",
    ],
    "medium_covalence_dust": [
        "L4: the Talisman of Repair uses one medium covalence dust to repair iron, gold, chainmail, flint and steel and shears",
        "L2: stacks; right click does nothing",
    ],
    "high_covalence_dust": [
        "L4: the Talisman of Repair uses one high covalence dust to repair diamond tools and diamond armour",
        "L2: stacks; right click does nothing",
    ],
    "iron_band": [
        "L2: right click, toggle and release do nothing; it is a plain stackable item",
    ],
    "dark_matter": [
        "L4: a Void Ring or Gem of Eternal Density that is off pushes dark matter into the inventory from its stored EMC",
        "L4: a Void Ring or Gem of Eternal Density turns stored EMC into dark matter when the target is below dark matter",
    ],
    "red_matter": [
        "L4: a Void Ring or Gem of Eternal Density that is off pushes red matter into the inventory from its stored EMC, before dark matter",
        "L4: an energy condenser refuses red matter as an input",
    ],
    "alchemical_coal": [
        "L2: adds 64 fuel points to a charged item that uses fuel",
        "L3: burns 1600 ticks in the dark matter furnace",
    ],
    "mobius_fuel": [
        "L2: adds 256 fuel points to a charged item that uses fuel",
        "L3: burns 6400 ticks in the dark matter furnace and 2133 in the red matter furnace",
    ],
    "aeternalis_fuel": [
        "L2: adds 1024 fuel points to a charged item that uses fuel",
        "L3: burns 25600 ticks in the dark matter furnace and 8533 in the red matter furnace",
    ],
    "klein_star_ein": [
        "L2: holds up to 50000 points; the extra key reports 'This Klein Star currently holds N EMC.'",
        "L2: its bar shows its points, empty at 1 point and full at 50000, and full at 0 points",
        "L2: the crafting of four klein stars of its level into a 2x2 grid gives points of their sum",
        "L4: a klein star in slot 0 of an antimatter relay drains its points into the store",
        "L6: an energy collector in slot 0 adds one point per 80 time units",
    ],
    "klein_star_zwei": [
        "L2: holds up to 200000 points; the extra key reports 'This Klein Star currently holds N EMC.'",
        "L2: its bar shows its points, empty at 1 point and full at 200000, and full at 0 points",
        "L2: the crafting of four level 1 klein stars into a 2x2 grid gives points of their sum",
        "L4: a klein star in slot 0 of an antimatter relay drains its points into the store",
        "L6: an energy collector in slot 0 adds one point per 80 time units",
    ],
    "klein_star_drei": [
        "L2: holds up to 800000 points; the extra key reports 'This Klein Star currently holds N EMC.'",
        "L2: its bar shows its points, empty at 1 point and full at 800000, and full at 0 points",
        "L2: the crafting of four level 2 klein stars into a 2x2 grid gives points of their sum",
        "L4: a klein star in slot 0 of an antimatter relay drains its points into the store",
        "L6: an energy collector in slot 0 adds one point per 80 time units",
    ],
    "klein_star_vier": [
        "L2: holds up to 3200000 points; the extra key reports 'This Klein Star currently holds N EMC.'",
        "L2: its bar shows its points, empty at 1 point and full at 3200000, and full at 0 points",
        "L2: the crafting of four level 3 klein stars into a 2x2 grid gives points of their sum",
        "L4: a klein star in slot 0 of an antimatter relay drains its points into the store",
        "L6: an energy collector in slot 0 adds one point per 80 time units",
    ],
    "klein_star_sphere": [
        "L2: holds up to 12800000 points; the extra key reports 'This Klein Star currently holds N EMC.'",
        "L2: its bar shows its points, empty at 1 point and full at 12800000, and full at 0 points",
        "L2: the crafting of four level 4 klein stars into a 2x2 grid gives points of their sum",
        "L4: a klein star in slot 0 of an antimatter relay drains its points into the store",
        "L6: an energy collector in slot 0 adds one point per 80 time units",
    ],
    "klein_star_omega": [
        "L2: holds up to 51200000 points; the extra key reports 'This Klein Star currently holds N EMC.'",
        "L2: its bar shows its points, empty at 1 point and full at 51200000, and full at 0 points",
        "L2: the crafting of four level 5 klein stars into a 2x2 grid gives points of their sum",
        "L4: a klein star in slot 0 of an antimatter relay drains its points into the store",
        "L6: an energy collector in slot 0 adds one point per 80 time units",
    ],
    "red_katar": [
        "L2: hits for 23 damage, and a sheep or mooshroom takes 1 damage and is sheared",
        "L2: right click on leaves, vines, cobweb, grass or dead bush at charge above 0 collects a cube of radius charge+2",
        "L2: right click on dirt or grass tills it, on wood it chops the tree area, as the red hoe and axe do",
        "L2: its toggle key does nothing, and its maximum charge is 4",
        "L2: release pays 16 fuel per charge level and hits mobs in its box for 23 + 2 x charge damage",
        "L2: the extra key toggles sword mode (chat 'Sword Slay-All mode.' or 'Sword Slay-Aggro mode.')",
    ],
    "red_morning_star": [
        "L2: hits for 21 damage",
        "L2: right click on ore at charge 1 or more vein mines the ore, free",
        "L2: right click on a rock block at charge 1 or more breaks the hammer area, 1 fuel per block",
        "L2: the extra key toggles hammer mode when no tool mode is set, otherwise it cycles the tool mode",
    ],
    "red_matter_pickaxe": [
        "L2: right click on ore at charge 1 or more vein mines the whole connected ore",
        "L2: release at charge 1 or more vein mines every ore in a 5 by 5 by 5 cube around the player",
        "L2: mining speed is 16 on every rock and metal block, 16 + 16 x charge when charged, 1200000 on the dark matter block, the pedestal and the red matter block, and the base speed elsewhere",
        "L2: hits for 11 damage, and bedrock is refused with 'Nice try. You can't break bedrock.'",
        "L2: the extra key cycles tool mode 0 to 3; modes 1 to 3 break extra blocks beside or ahead of a block mined by hand",
    ],
    "red_matter_shovel": [
        "L2: right click digs a (2 x charge+1) square around the clicked block, as the dark matter shovel does",
        "L2: right click on gravel vein mines connected gravel, 1 fuel per block",
        "L2: mining speed is 18 on dirt, grass, sand, gravel and clay, and 2 otherwise",
        "L2: hits for 10 damage",
    ],
    "red_matter_axe": [
        "L2: hits for 17 damage",
        "L2: mining speed is 18 + 2 x charge on wood",
        "L2: right click on a wood block at charge 1 or more breaks the tree area around it, 1 fuel per log",
        "L2: release does nothing",
    ],
    "red_matter_hoe": [
        "L2: hits for 13 damage",
        "L2: right click on dirt or grass tills it to farmland at charge 0",
        "L2: at charge c right click tills a square of radius c x c + 1",
    ],
    "red_matter_hammer": [
        "L2: hits for 19 damage",
        "L2: with hammer mode on, breaking a block also breaks the 8 blocks beside it in the plane facing the player, free",
        "L2: the extra key toggles hammer mode",
        "L2: release does nothing",
    ],
    "red_matter_shears": [
        "L2: hits a sheep or mooshroom for 1 damage; a sheep sheared at charge 0 drops 3 or 4 white wool",
        "L2: a mooshroom sheared at charge 0 becomes a cow and drops 5 red mushrooms",
        "L2: right click at charge above 0 collects leaves, vines, cobweb, grass and dead bush in a cube of radius charge+2",
        "L2: mining speed is 15 on vines, leaves and cobweb and 5 on white wool",
    ],
    "red_matter_sword": [
        "L2: hits for 14 damage",
        "L2: release pays 16 fuel per charge level and hits mobs in its box for 14 + 2 x charge damage",
        "L2: the extra key toggles sword mode (chat 'Sword Slay-All mode.' or 'Sword Slay-Aggro mode.')",
        "L2: left click on cobweb drops the cobweb item, and mining speed is 15 on cobweb",
    ],
    "dark_matter_pickaxe": [
        "L2: right click on ore at charge 1 or more vein mines the whole connected ore, free",
        "L2: release at charge 1 or more vein mines every ore in a 5 by 5 by 5 cube around the player",
        "L2: mining speed is 12 on every rock and metal block, 12 + 12 x charge when charged, 1200000 on the dark matter block and pedestal, and the base speed elsewhere",
        "L2: hits for 9 damage, and bedrock is refused with 'Nice try. You can't break bedrock.'",
        "L2: the extra key cycles tool mode 0 to 3; modes 1 to 3 break extra blocks beside or ahead of a block mined by hand",
    ],
    "dark_matter_shovel": [
        "L2: right click digs a (2 x charge+1) square around the clicked block at charge 1 or more",
        "L2: right click on gravel vein mines connected gravel, 1 fuel per block",
        "L2: mining speed is 14 on dirt, grass, sand, gravel, clay, soul sand and snow, and 1 otherwise",
        "L2: hits for 7 damage",
    ],
    "dark_matter_sword": [
        "L2: hits for 12 damage",
        "L2: release pays 16 fuel per charge level and hits mobs in its box for 12 + 2 x charge damage",
        "L2: left click on cobweb drops the cobweb item, and mining speed is 15 on cobweb",
    ],
    "dark_matter_axe": [
        "L2: right click on a wood block at charge 1 or more breaks the wood and leaves in its tree area, 1 fuel per log and free leaves",
        "L2: release breaks wood in the same area around the player",
        "L2: mining speed is 14 + 2 x charge on wood",
        "L2: hits for 1 damage",
    ],
    "dark_matter_hoe": [
        "L2: right click on dirt or grass at charge 0 tills it to farmland",
        "L2: at charge c right click tills a square of side 2 x (c x c + 1) + 1, 1 fuel per tilled block",
        "L2: pulls up a dandelion, poppy, mushroom, short grass or dead bush above a tilled block; crops stay",
        "L2: hits for 9 damage",
    ],
    "dark_matter_shears": [
        "L2: right click at charge above 0 collects leaves, vines, cobweb, grass and dead bush in a cube of radius charge+2",
        "L2: a sheep sheared at charge 0 drops 3 or 4 white wool",
        "L2: a mooshroom sheared at charge 0 becomes a cow and drops 5 red mushrooms",
        "L2: hits a sheep or mooshroom for 1 damage; mining speed is 15 on vines, leaves and cobweb and 5 on wool",
    ],
    "dark_matter_hammer": [
        "L2: with hammer mode on, breaking a block also breaks the 8 blocks beside it in the plane facing the player, free",
        "L2: the extra key toggles hammer mode",
        "L2: hits for 15 damage",
        "L2: release does nothing",
    ],
    "talisman_of_repair": [
        "L2: while carried, repairs every item in the inventory by its table cost, one repair per item per tick",
        "L4: each repair uses one covalence dust of the type the item needs; with no dust it does nothing",
    ],
    "watch_of_flowing_time": [
        "L2: the extra key advances the watch cycle; cycle 1 advances world time by 2 x charge per tick, cycle 2 rewinds it",
        "L2: mobs within 10 blocks have x and z motion divided by 2, 6, 12, 257 or 626 at charge 0 to 4",
        "L2: its maximum charge is 4 and the toggle key switches its fuel timer",
    ],
    "zero_ring": [
        "L2: right click in air or release turns air over a solid block into snow, water into ice and a lava source into obsidian in a (2 x charge+3) square, 4 high",
        "L2: while active, mobs within 5 blocks moving along x or z have that motion multiplied by 0.2",
        "L2: while active, it freezes blocks in a 9 by 9 by 9 area by chance, 1 in 20 for snow and 1 in 3 for ice or obsidian",
    ],
    "ring_of_ignition": [
        "L2: right click in air or release makes a fire wall 3 deep, 4 high and (6 x charge+1) wide in front; charge 0 makes none",
        "L2: left click fires a pyrokinesis projectile",
        "L2: while active, each mob within 5 blocks has a 1 in 30 chance per tick to take 5 fire damage and burn for 60 ticks",
        "L4: passive removes fire in the 9 cells one below the feet",
        "L2: gives fire immunity while it is in the hotbar",
    ],
    "swiftwolfs_rending_gale": [
        "L2: right click in air fires a wind essence projectile",
        "L2: the extra key toggles the push of mobs within 6 blocks away, applied while it is on",
        "L2: passive cancels fall distance, so the wearer takes no fall damage",
    ],
    "archangels_smite": [
        "L2: right click in air fires one grim arrow, left click fires up to 10, each taking 14 Klein points, else an arrow, else 14 dirt, sand or cobblestone",
        "L2: release toggles the active bit, and while active it fires one arrow per tick with a 100 tick free timer",
        "L2: the arrows home in on the nearest living entity within 16 blocks",
    ],
    "black_hole_band": [
        "L2: right click in air removes the water or lava block it hits, or the block above it",
        "L2: while on, item entities and loot balls within 10 blocks are pulled toward the player, faster within 6 blocks",
        "L2: its toggle sets its damage to 1 when on and 0 when off, with the heal and break sounds",
    ],
    "harvest_goddess_band": [
        "L2: right click on farmland plants wheat in an 11 by 11 area, one seed per cell",
        "L2: right click on sand plants cactus in an 11 by 11 area",
        "L2: left click with bone meal grows crops in a 7 by 7 by 7 cube, 4 bone meal per click",
        "L2: passive grows wheat 1 in 600 per tick and turns dirt to grass 1 in 800 per tick, in an 11 by 11 by 11 cube",
    ],
    "evertide_amulet": [
        "L2: right click on air or snow at charge 0 places one flowing water block and empties the charge",
        "L2: right click at charge 1 to 4 turns air and snow into flowing water in a shape: 3 by 3 when looking down, a column when looking up, a line of charge+1 otherwise",
        "L2: air right click places a flowing water block at the hit face without using charge",
    ],
    "volcanite_amulet": [
        "L2: right click on air at charge 0 places one lava block and costs 1 fuel unit (64 Klein points, 1 redstone or 2 charcoal)",
        "L2: the extra key removes all water in a cube of radius 1 + charge around the player, free",
        "L2: gives fire immunity while it is in the hotbar",
    ],
    "body_stone": [
        "L2: right click or release gives 1 food point for 4 fuel while food is below 19",
        "L2: while active and food is below 19, it gives one food point every 10 ticks for 4 fuel",
    ],
    "soul_stone": [
        "L2: right click or release heals 2 health points for 4 fuel while health is below 20",
        "L2: while active and health is below 20, it heals 1 health point every 10 ticks for 4 fuel",
    ],
    "life_stone": [
        "L2: right click or release gives 1 food point and 2 health points, 4 fuel each",
        "L2: while active, every 10 ticks it gives food and health when they are below their caps, 4 fuel each",
    ],
    "mind_stone": [
        "L2: right click takes one level of the player's XP into its progress, the store is emptied as far as one level",
        "L2: while active, it takes about one XP point per tick from the player into its store",
        "L5: its stored XP is kept in its NBT",
    ],
    "ring_of_arcana": [
        "L2: the extra key cycles ice, fire, wind and earth modes",
        "L2: fire mode right click fires a pyrokinesis projectile, and release makes a fire wall 61 wide",
        "L2: wind mode release strikes lightning on a mob within 5 blocks, once per 20 ticks",
        "L2: earth mode release fertilizes crops in a 31 by 31 by 31 cube, as the harvest goddess band does",
        "L2: it never takes fall damage, in any mode",
        "L2: gives fire immunity while it is in the hotbar",
    ],
    "gem_of_eternal_density": [
        "L4: while off, it pushes red matter, dark matter, diamond, gold, iron and cobblestone out of its stored EMC",
        "L4: while on, it takes one item per tick from the inventory and stores its EMC",
        "L5: its stored EMC is kept as an NBT int",
    ],
    "void_ring": [
        "L2: release teleports the player to the block hit up to 150 blocks away, when the target and the block above it are air",
        "L2: right click in air removes the water or lava block it hits, or the block above it",
        "L4: while on, it pulls item entities and loot balls within 10 blocks and condenses like the gem",
        "L4: while off, it pushes EMC out as red matter and dark matter like the gem",
    ],
    "transmutation_tablet_item": [
        "L2: right click in air or on a block opens the transmutation grid",
        "L4: an item with EMC placed in an input slot is learned by the player, and is then shown as an output",
        "L2: an output is shown only when the grid's energy, latent plus current, covers its EMC",
        "L5: the grid's latent energy, learned items and lock are saved per player",
    ],
    "loot_ball": [
        "L4: a Black Hole Band pulls loot balls within 10 blocks toward the player",
        "L4: an alchemy bag in the attraction state takes loot balls within 0.55 blocks into its contents",
    ],
    "alchemical_tome": [
        "L4: placed in the transmutation grid, every item counts as learned",
        "L4: it is the one zero-EMC item the grid's consume slot accepts",
    ],
    "mercurial_eye": [
        "L2: the extra key opens its 2-slot GUI: slot 0 a Klein star, slot 1 the target block",
        "L2: right click on a block with a Klein star in slot 0 and a target in slot 1 transmutes it, paying the EMC difference in Klein points",
        "L2: a payment the star cannot cover is refused",
    ],
    "abyss_helmet": [
        "L2: worn, reduces other helmet damage by 20%, up to 250 points, and it takes no durability damage",
        "L2: the charge key toggles offensive mode while it is worn (chat 'RM Infernal Offensive Mode Active.')",
    ],
    "infernal_armor": [
        "L2: worn on the chest, reduces damage by 30%, up to 375 points",
        "L2: with offensive mode on, the extra key explodes at the wearer with strength 4.0",
        "L2: worn, gives fire immunity",
        "L2: the charge key toggles offensive mode while it is worn",
    ],
    "gravity_greaves": [
        "L2: worn on the legs, reduces damage by 30%, up to 375 points",
        "L2: with offensive mode on, sneaking drops the wearer by 0.97 and pushes living entities within 7 blocks outward",
        "L2: the charge key toggles offensive mode while it is worn",
    ],
    "hurricane_boots": [
        "L2: worn, stops the first 15 points of a fall (md.i, slot 0) before other armour counts",
        "L2: worn, reduces other boot damage by 20%, up to 250 points",
        "L2: with movement on, each jump adds 0.1 to the wearer's vertical motion",
        "L2: the toggle key flips movement mode with a 20 tick cooldown (chat 'RM Infernal Movement Enhancement Active.')",
    ],
    "red_matter_helmet": [
        "L2: worn, reduces other helmet damage by 20%, up to 150 points, and it takes no durability damage",
    ],
    "red_matter_armor": [
        "L2: worn on the chest, reduces damage by 30%, up to 225 points",
        "L2: it takes no durability damage",
    ],
    "red_matter_greaves": [
        "L2: worn on the legs, reduces damage by 30%, up to 225 points",
        "L2: it takes no durability damage",
    ],
    "red_matter_boots": [
        "L2: worn, stops the first 10 points of a fall (md.i, slot 0) before other armour counts",
        "L2: worn, reduces boot damage by 20%, up to 150 points",
        "L2: it takes no durability damage",
    ],
    "dark_matter_helmet": [
        "L2: worn, reduces other helmet damage by 20%, up to 100 points, and it takes no durability damage",
    ],
    "dark_matter_armor": [
        "L2: worn on the chest, reduces damage by 30%, up to 150 points",
        "L2: it takes no durability damage",
    ],
    "dark_matter_greaves": [
        "L2: worn on the legs, reduces damage by 30%, up to 150 points",
        "L2: it takes no durability damage",
    ],
    "dark_matter_boots": [
        "L2: worn, stops the first 5 points of a fall (md.i, slot 0) before other armour counts",
        "L2: worn, reduces boot damage by 20%, up to 100 points",
        "L2: it takes no durability damage",
    ],
}

# Ids that a map file does not hold: low, medium and high covalence dust, and the 16 alchemy bags.
COVALENCE = {"low_covalence_dust": ("Low Covalence Dust", 0), "medium_covalence_dust": ("Medium Covalence Dust", 1),
             "high_covalence_dust": ("High Covalence Dust", 2)}
BAG_ATTRS = [
    "L2: right click or the extra key opens its 104-slot bag GUI for its colour",
    "L4: a repair charm in the bag repairs its items by 1 durability every 21 ticks, except charged items",
    "L4: a Black Hole Band or Void Ring in the bag makes it the bag that pulls loot balls and item entities within 10 blocks",
]

FEATURES = [
    {"id": "emc_values", "name": "EMC values and the EMC table", "java": "EEMaps.getEMC, EEMaps.isFuel"},
    {"id": "energy_collectors", "name": "Energy collector sun and fuel network", "java": "TileCollector, TileCollector2, TileCollector3"},
    {"id": "relays_condenser", "name": "Antimatter relays and energy condenser", "java": "TileRelay, TileRelay2, TileRelay3, TileCondenser"},
    {"id": "transmutation", "name": "Transmutation grid and learning", "java": "TransTabletData, ContainerTransmutation, SlotConsume"},
    {"id": "block_transmutation", "name": "Philosopher's Stone block transmutation", "java": "ItemPhilosopherStone#doTransmute"},
    {"id": "essence_mobs", "name": "Philosopher's Essence mob transmutation", "java": "EntityPhilosopherEssence#transmuteMob"},
    {"id": "charge_keys", "name": "Charge, toggle and key actions", "java": "ItemEECharged, EEBase"},
    {"id": "fuel", "name": "Fuel chain (ConsumeReagent)", "java": "EEBase#ConsumeReagent"},
    {"id": "klein_points", "name": "Klein star points", "java": "ItemKleinStar, EEBase#addKleinStarPoints"},
    {"id": "pedestal_effects", "name": "Dark matter pedestal effects", "java": "TilePedestal"},
    {"id": "nova_explosion", "name": "Nova explosion", "java": "ExplosionNova, EntityNovaPrimed"},
    {"id": "projectiles", "name": "Essence, lens and ring projectiles", "java": "EntityWaterEssence, EntityLavaEssence, EntityWindEssence, EntityPyrokinesis, EntityGrimArrow, EntityHyperkinesis"},
    {"id": "repair", "name": "Covalence repair (Talisman of Repair)", "java": "ItemRepairCharm"},
    {"id": "armour_protection", "name": "Gem and matter armour protection", "java": "ItemDarkArmor, ItemRedArmor, ItemRedArmorPlus"},
    {"id": "tools_mining", "name": "Dark and red matter mining modes", "java": "ItemDarkTool, ItemRedTool, EEBase"},
    {"id": "divining", "name": "Divining rod scan", "java": "ItemDiviningRod#doDivining"},
    {"id": "alchemy_bag_data", "name": "Alchemy bag data and per-tick work", "java": "AlchemyBagData"},
]

EXTRA_ITEMS = {
    "divining_rod_mk2": ("Divining Rod MK2", "ItemDiviningRod damage 1"),
    "divining_rod_mk3": ("Divining Rod MK3", "ItemDiviningRod damage 2"),
}


def load(name, key):
    return json.loads((PARTS / name).read_text(encoding="utf-8"))[key]


def build():
    blocks, items = [], []
    for e in load("map_blocks.features.json", "blocks"):
        blocks.append({"id": e["id"], "name": e["name"], "java": e["java"], "attributes": ATTRS[e["id"]]})
    for e in load("map_items.features.json", "items"):
        i = e["id"]
        if i.startswith("alchemy_bag_") or i == "covalence_dust":
            continue
        items.append({"id": i, "name": e["name"], "java": e["java"], "attributes": ATTRS[i]})
    for i, (name, java) in COVALENCE.items():
        items.append({"id": i, "name": name, "java": f"ItemCovalenceDust meta {COVALENCE[i][1]}", "attributes": ATTRS[i]})
    for n, colour in enumerate(COLOURS):
        items.append({"id": f"{colour}_alchemical_bag", "name": f"{colour.replace('_', ' ').title()} Alchemical Bag",
                      "java": f"ItemAlchemyBag damage {n}", "attributes": BAG_ATTRS})
    for i, (name, java) in EXTRA_ITEMS.items():
        items.append({"id": i, "name": name, "java": java, "attributes": ATTRS[i]})
    return blocks, items


def main():
    blocks, items = build()
    ids = [e["id"] for e in blocks + items]
    contract = sorted(p.stem for p in CONTRACT.glob("*.json"))
    assert len(ids) == len(set(ids)), "an id is listed twice"
    assert sorted(ids) == contract, f"outline and contract differ: {sorted(set(contract) ^ set(ids))}"
    for e in blocks + items:
        assert 1 <= len(e["attributes"]) <= 6, f"{e['id']}: {len(e['attributes'])} attributes"
        for a in e["attributes"]:
            assert a[:2] in ("L2", "L3", "L4", "L5", "L6") and a[2] == ":", f"{e['id']}: bad level {a[:12]}"
    write(OUTLINE, {"mod": MOD, "version": "1.4.6.5", "blocks": blocks, "items": items, "features": FEATURES})
    print(f"blocks {len(blocks)} items {len(items)} attributes {sum(len(e['attributes']) for e in blocks + items)}")


if __name__ == "__main__":
    main()

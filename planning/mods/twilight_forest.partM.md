# Twilight Forust part M: decisions of the lead (these win over every other part)

1. Charms are used up. One Charm of Life or Charm of Keeping is taken from the inventory each time it saves the player; the charm floating around the player afterwards is only an effect. Parts B3 and K3 say otherwise and are wrong here. Keeping III protects everything, II armour and hotbar, I armour and the held item. A tower key is only looked for, never taken, and is kept on death.
2. The portal: a diamond thrown into a 2x2 pool of water ringed by grass, with flowers or other plants on the ring. The diamond is used up by the lightning that opens it.
3. Biome special grounds, sky, structures and creatures belong to the mod's own dimension; nothing of the mod generates in the Overworld.
4. The unused stronghold, hill maze and nether burst are left out.
5. Recipe with a gold block, a diamond block and an iron block plus a maze map gives the ore map.
6. Mosquitoes cause hunger; kobolds drop wheat and gold nuggets.
7. Boss parts are linked entities that pass damage to the boss; players see one boss.
8. Boss bypass by teleporters stays possible, as in the original (planning/classic-bug-policy.md).
9. Bugs fixed: uncrafting grid slot offset, large rainbow oak sharing one height, minor feature layer marker, dark forest ground check, ore meter counting its centre chunk 49 times, map cloning count, steeleaf armour uses steeleaf's own numbers.
10. Enchantments on crafted tools: taken from the later MIT and LGPL releases' known behaviour when the source gives only letters: ironwood pickaxe Efficiency I, sword Knockback I, axe Fortune I, shovel Unbreaking I, armour Protection I; steeleaf pickaxe Fortune II, sword Looting II, axe Efficiency II, shovel Efficiency II, armour by piece; naga armour Fire Protection and Protection. Each is to be checked against part B3's levels, whose numbers win.

## Added after the values pass

- Ghast trap and carminite reactor (tower device states 10 to 13): unfinished in the original (its own names say work in progress), no behaviour, no recipe, no place in a structure. Left out of the port: no ids, no art, no tests.
- Naga: maximum health by difficulty is 120 easy, 200 normal, 250 hard. One segment stands for a tenth of the maximum; the body has health / that tenth, plus 2, segments while alive, 12 at most. Segments have no health of their own: damage to a segment goes to the head.
- Hostile wolf health is 10. Part N wins over the merged registry for every value it does not mark unverified.

## Final block ids of the port (wins over section 3 of the merged registry)

Variants that change by themselves are states of one block, not separate ids. English names come from the original's name list.
- Wood sets `twilight_oak`, `canopy`, `mangrove`, `darkwood`: `<wood>_log` (axis). Leaves: `twilight_oak_leaves`, `canopy_leaves`, `mangrove_leaves`, `rainbow_oak_leaves`, `darkwood_leaves` (the registry's "thorn_hedge" row is wrong: hedge value 1 is Darkwood Leaves: a leaf-like full block that drops a darkwood sapling 1 in 40, no thorns).
- Magic woods `timewood`, `transwood`, `minewood`, `sortingwood`: `<wood>_log` (axis) and `<wood>_leaves`; hearts `timewood_clock`, `heart_of_transformation`, `minewood_core`, `sortingwood_engine`, each with `active` (true, false): right click switches it.
- Saplings: `twilight_oak_sapling`, `canopy_sapling`, `mangrove_sapling`, `darkwood_sapling`, `robust_twilight_oak_sapling` (the hollow tree), `timewood_sapling`, `transwood_sapling`, `minewood_sapling`, `sortingwood_sapling`, `rainbow_oak_sapling`.
- Plants: `fiddlehead`, `mushgloom`, `torchberry_plant`, `root_strands`; plus moss patch, mayapple, clover patch, forest grass and forest dead bush only if part O finds that world generation places them. Plant values with no name and no generator are left out.
- `hedge`, `roots`, `liveroot_block`, `mazestone`, `mazestone_brick`, `chiseled_mazestone`, `decorative_mazestone_brick`, `cracked_mazestone_brick`, `mossy_mazestone_brick`, `mazestone_mosaic`, `mazestone_border`.
- `towerwood_planks`, `encased_towerwood`, `cracked_towerwood`, `mossy_towerwood`, `infested_towerwood`.
- `reappearing_block` (`active`, `vanished`), `vanishing_block` (`active`), `locked_vanishing_block` (`locked`), `tower_builder` (`state`: idle, active, timeout), `built_tower_block` (`active`), `anti_builder`, `anti_built_block`.
- `fire_jet` (`state`: idle, popping, flame), `smoking_block`; `nagastone` (`shape`: the original's 12 body joins), `nagastone_head` (horizontal `facing`).
- `naga_spawner`, `lich_spawner`, `hydra_spawner`, `hydra_trophy` (floor and wall in one block: `face`, `facing`), `uncrafting_table`, `firefly_jar`, `firefly`, `cicada`, `moonworm` (`facing`, six ways), `twilight_portal`.
- The antenna is left out (never registered under a name in the original's list).

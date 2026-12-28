### Registrations in 1.2.1
`mod_NetherOres#load`, `NetherOresCore#init`, `OreHandler#registerOre`. One block with 8 ores (damage 0 to 7), its item, 8 names, 8 ore dictionary names (`oreNether<Name>`), the Nether generator, 6 settings (block id, ExplosionPower 2, ExplosionChances 3, the furnace and macerator switches), one network channel. No entities, block entities, GUIs, keys or commands. All of it is in 2.3.2B1 in a newer form, which wins:
- **Recipes**: furnace 1 to 1 (coal, diamond, gold ore, iron ore; lapis 8, redstone 6; copper and tin 1 of the first ore registered) and macerator 2 to 8. Replaced by section 5's.
- **Pickaxe levels**: 1 (stone) for coal, iron, copper and tin, 2 (iron) for the rest. 2.3.2B1 asks 2 for all.
- **Packet** on channel `mod_NetherOres` (three ints: x, y, z): the client plays the fuse sound there. The port's `level_play_sound` reaches the clients itself: no packet.

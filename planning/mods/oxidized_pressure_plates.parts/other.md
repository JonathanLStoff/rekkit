### 1.2.0.3, the older version
`e` is the mod class, `c` its one block, `a` (path of a texture folder the archive does not have), `b` (version text) and `d` (log) helpers with nothing a player sees. Registered: 1 block, 1 recipe, 1 setting. All of it is in 3.0.0.18.

- `c`: vanilla's pressure plate class with the obsidian texture and the players-only trigger; hardness 12.5, resistance 2000 (1200 in today's units), stone sounds, vanilla's own name key `pressurePlate`.
- `e#a(FMLPostInitializationEvent)`: 2 obsidian side by side make 1 plate.
- `e#a(File)`: the block id, default 1555. Ids are gone from the game: not ported.

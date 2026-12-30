### Extrabiomes biome API

The mod registers no biome of its own. `extrabiomes.api` (`BiomeManager`, `Biomes`, `GetBiomeIDEvent`) is another mod's interface, bundled so that Thaumcraft compiles and runs without ExtrabiomesXL.

`CommonProxy#registerBiomes` uses it: after the vanilla biomes it asks `Biomes.getBiome("<name>")` for each ExtrabiomesXL biome and, when present, gives it an aura level, an aspect and its tree flags, as it does the vanilla ones. `BiomeManager`'s weighted tree and grass methods belong to that API; no use of them was looked for.

The port needs none of the three classes. A biome of another mod gets its aura data from the table in "Biome aura data", by tag, and unknown biomes the default (200, air).

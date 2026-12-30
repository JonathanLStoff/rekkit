### What generates
`NetherOresWorldGenHandler#generateNether`. In the Nether, per chunk: all 32 ores in registry order, each with its veins (counts and sizes in section 2.6), then 9 hellfish veins of 12. Each vein starts at a random x and z of the chunk and y 1 to 126. Ores replace netherrack and hellfish netherrack, nothing else (`BlockHellfish#isReplaceableOreGen`); other netherrack-like blocks such as basalt stay.

An ore generates only if its material is installed (Q7). In the port that is one of these mods:

| Ores | Generate with |
|---|---|
| Coal, Diamond, Gold, Iron, Lapis, Redstone, Copper, Emerald | always |
| Tin, Silver | thermal_rustpansion, inrustrialcraft_2 or rustpower_2 |
| Lead, Platinum, Nickel, Mithril | thermal_rustpansion |
| Uranium, Iridium | inrustrialcraft_2 |
| Nikolite, Ruby, Peridot, Sapphire, Tungsten | rustpower_2 |
| Steel | railcraft |
| Sulfur, Saltpeter | railcraft or thermal_rustpansion |
| Osmium, Titanium, Adamantium, Rutile, Amber, Tennantite, Salt, Magnesium | never: no ported mod has the material |

### Vein shape
`WorldGenNetherOres#func_76484_a`: Minecraft 1.7.10's ore vein, plus two rules for small ones. Size 1 grows to 2 when the first end is higher than the second; then size 2 grows to 3 when the angle is above a quarter turn, which is half the time.

**`minecraft:ore` is not the same.** The original draws size + 1 balls along the vein (`var20 <= var6`); today's feature draws size. Blocks per vein, from a simulation of 20,000 veins each:

| Size | Original | `minecraft:ore` |
|---|---|---|
| 2 | 0.23 | 0 |
| 3 | 0.46 | 0.45 |
| 4 | 2.41 | 2.00 |
| 5 | 3.63 | 3.14 |
| 6 | 4.41 | 4.08 |
| 8 | 5.80 | 5.70 |
| 12 | 11.96 | 11.60 |
| 16 | 20.08 | 19.59 |

So `minecraft:ore` would never place emerald, uranium, iridium or titanium. The port has its own vein code.

### World generation on Horizon
- `Registrar::register_feature_type` (`horizon/crates/horizon-mod-vocab/src/parts/features.rs`; trait `FeatureType` in `src/world/feature_type.rs`; guide `horizon/docs/modding/src/how-to/world/feature-types.md`). It is native only, which our hooks are.
- Two types with no config, `rusty_nether_ores:ore_veins` and `rusty_nether_ores:hellfish_veins`, each doing a whole chunk from the origin's x and z (it ignores the origin's y). The original's + 8 offset is dropped: today's chunk origin already accounts for it.
- Data: a `worldgen/feature` and a `worldgen/placed_feature` (empty `placement`) for each, and one `neoforge/biome_modifier` (`neoforge:add_features`, `#minecraft:is_nether`, step `top_layer_modification`, ores first).
- Which mods are installed: `RegistrationContext::mods().get(id)` in `register`, kept in the feature type. Biome modifiers do not read `neoforge:conditions`.
- Draw only from `FeatureContext::random`, and write only where `ensure_can_write` allows.

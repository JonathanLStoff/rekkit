# Power map: which energies mods share

The checked list is `planning/power-map.json`: the kinds, every mod's energies and what each planned mod must use. `python scripts/power_map.py` compares it with the code, and `python scripts/power_map.py --write` records a mod's new energies.

## The energies

| Energy | Shared code | Joins | Rate |
| --- | --- | --- | --- |
| MJ (Minecraft Joules) | `rekkit_hooks::power` | RF, shared energy | 1 MJ = 10 RF |
| RF (Redstone Flux) | `rekkit_hooks::rf` | MJ, shared energy | 1 RF = 1 unit |
| Shared energy (Horizon's `ENERGY`) | through `power` and `rf` | MJ, RF | 1 unit = 1 RF = 1 joule in Horizon's Mekanism |
| EU (Energy Units) | `rekkit_hooks::eu` | only through Power Converters | 2.5 EU = 1 MJ |
| ICBM and Voltz joules | `rekkit_hooks::eu` | EU | 40 J = 1 EU |
| EMC | `rekkit_hooks::energies` | nothing | |
| Blutricity | `rekkit_hooks::energies` | nothing | |
| Life essence (LP) | `rekkit_hooks::energies` | nothing | |

Mekanism for 26.4.1 counts its joules one for one with the shared energy. Its 2.5 joules for 1 RF was the rate of older versions. ICBM's joules are a different, older unit.

EU stays apart from MJ and RF on purpose: the original packs needed Power Converters between them.

## Who shares what

- **MJ, RF and shared energy (one network):** BuildRust, Extra RustPipes, Forustry, RustyRails, Thermal Rustpansion, Power Converters, Applied Energistics, RustPower 2's engine, MFFS. Horizon's Mekanism, Mekanism Generators and Extreme Reactors join through shared energy.
- **EU:** InrustrialCraft 2, Advanced Rustchines, Charging RustBench, Compact SolRust, TubeStuff, RustBM, Forustry, RustyRails, Applied Energistics, Power Converters, MFFS.
- **One mod each:** EMC in Equivalent Rust 2, blutricity in RustPower 2, life essence in Blood Rust.

## Rules for a new mod

1. Look the mod up under `planned` in `planning/power-map.json` and use those energies.
2. Offer energy with `rekkit_hooks::rf::offer` for a block that takes or gives RF, or `rekkit_hooks::power::offer` for one that only takes MJ. Both also answer shared energy, so Mekanism works without more code.
3. Find a neighbour with `rf::receiver`, `power::receiver` or `eu::tile`. Never look a neighbour's energy up directly: that skips the conversions.
4. Take every rate from `rekkit_core::energy`. Never write a rate in a mod.
5. An energy that no kind above covers goes in `rekkit_hooks::energies` and in the JSON, never in the mod.

`scripts/power_map.py` fails on a mod's own energy link, its own rate, a raw offer or a raw neighbour lookup, and runs with every mod's checks.

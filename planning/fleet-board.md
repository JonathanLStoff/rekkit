# Fleet board

Generated from `issues/` by `make board`: do not edit. Change progress with `issuectl` (the conductor) and regenerate.
One mod at a time, in this order (`issuectl dag` gives the next). Steps are the mod's stories; `▶ 12/42` is a
story in progress with 12 of its 42 features or bugs closed.

State: `queued` · `active` · `blocked` · `done`. Steps: `·` todo · `▶` in progress · `✓` done · `✗` blocked · `—` deferred.

| # | Mod | Path | Wave | Tier | Deps | State | 1 Spec | 2 Scaffold | 3 Code | 4 Check | 5 Extract assets | 6 New assets | 7 Recheck | 8 Harness | 9 Package | 10 Human | 11 Own art | Notes | Issue |
|---:|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | computercraft | `mods/computercraft` | 1 | Hard | rekkit_core | done | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | spec exists; gap check. Lua VM | absolutely-strange-point |
| 2 | buildrust | `mods/buildrust` | 1 | Hard | rekkit_core | done | ✓ | ✓ | ✓ 50/50 | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | spec exists; gap check | absurdly-gabby-corn |
| 3 | applied_energistics | `mods/applied_energistics` | 1 | Hard | rekkit_core | done | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | rk-3w3 | applied-energistics |
| 4 | forestry | `mods/forestry` | 1 | Hard | rekkit_core | active | · | · | · | · | · | · | · | · | · | · | — | spec exists; gap check | downright-abject-wax |
| 5 | equivalent_rust_2 | `mods/equivalent_rust_2` | 1 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-11a | equivalent-exchange-2 |
| 6 | inrustrialcraft_2 | `mods/inrustrialcraft_2` | 1 | Hard | rekkit_core | blocked | ✓ | ✓ | ✓ | · | ✓ | · | · | · | · | · | — | rk-x3e | industrialcraft-2 |
| 7 | rustyrails | `mods/rustyrails` | 1 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-28f | profoundly-pastoral-force |
| 8 | rustpower_2 | `mods/rustpower_2` | 1 | Hard | rekkit_core | done | ✓ 4/4 | ✓ 2/2 | ✓ 503/503 | ✓ 12/12 | ✓ 225/225 | ✓ 89/89 | ✓ | ✓ 337/337 | ✓ | ✓ | ✓ | domain (`src/lib.rs`) + unit tests (`tests/mod_tests.rs`) written; content subagents authoring 42 blocks, 29 items, 15 recipes | redpower-2-3 |
<<<<<<< HEAD
| 9 | rekkit_core | `crates/rekkit_core` | core | Hard | — | growing: 19 for blood_magic, buildrust, equivalent_rust_2, icbm, inrustrialcraft_2, rustpower_2 | · | · | · | · | · | · | · | · | · | · | · | shared library complete (`crates/rekkit_core` v0.1.0) | rekkit-core-3 |
| 10 | enderstorage | `mods/enderstorage` | 1 | Std | rekkit_core | done | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | rk-0av | seriously-plastic-glass |
| 11 | thermal_rustpansion | `mods/thermal_rustpansion` | 1 | Std | rekkit_core | active | · | · | · | · | · | · | · | · | · | · | — | rk-6xj | thermal-expansion |
| 12 | blood_magic | `mods/blood_magic` | 3 | Big | rekkit_core | active | ✓ | ▶ 19/23 | · 58/453 | · 1/1 | · 4/248 | · | · | · 0/304 | · | · | — | ## Description | blood-magic |
| 13 | thaumcraft_4 | `mods/thaumcraft_4` | 1 | XL | rekkit_core | active | · | · | · | · | · | · | · | · | · | · | — | ## Description | thaumcraft-4 |
| 14 | mrfs | `mods/mffs` | 2 | Hard | inrustrialcraft_2 | active | ✓ | ✓ | · | · | · | · | · | · | · | · | — | rk-avs | acceptably-demonic-door |
| 15 | ccsensors | `mods/ccsensors` | 2 | Std | computercraft | active | · | · 20/20 | · 22/67 | · | · 3/35 | · | · | · 0/34 | · | · | — |  | acceptably-dirty-gold |
| 16 | extra_rustpipes | `mods/extra_rustpipes` | 2 | Std | buildrust | active | · | · | · | · | · | · | · | · | · | · | — | rk-6hk | additional-pipes |
| 17 | advanced_rustchines | `mods/advanced_rustchines` | 2 | Std | inrustrialcraft_2 | active | ✓ | · 2/2 | · 5/14 | · | · 1/5 | · | · | · 0/7 | · | · | — | rk-1hg | advanced-machines |
| 18 | balkons_weaponmod | `mods/balkons_weaponmod` | 2 | Std | rekkit_core | active | · | · 27/27 | · 18/91 | · | · 5/53 | · | · | · 0/48 | · | · | — | rk-vwt | balkons-weaponmod |
| 19 | charging_rustbench | `mods/charging_rustbench` | 2 | Std | inrustrialcraft_2 | active | ✓ | · 2/2 | · 3/10 | · | · 1/4 | · | · | · 0/6 | · | · | — | rk-6t2 | charging-bench |
| 20 | compact_solars | `mods/compact_solars` | 2 | Std | inrustrialcraft_2 | active | ✓ | ✓ 2/2 | ✓ 5/5 | ✓ | ✓ 1/1 | ✓ | ✓ | ✓ | ✓ | · | — | rk-5vi | compact-solars |
| 21 | dimensional_anchors | `mods/dimensional_anchors` | 2 | Std | rekkit_core | active | ✓ | · | · | · | · | · | · | · | · | · | — | rk-p5e | dimensional-anchors |
| 22 | ic2_nuclear_control | `mods/ic2_nuclear_control` | 2 | Std | inrustrialcraft_2 | active | · | · | · | · | · | · | · | · | · | · | — | rk-xwg | ic2-nuclear-control |
| 23 | iron_chests | `mods/iron_chests` | 2 | Std | rekkit_core | active | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | · | — | rk-dvv | iron-chests |
| 24 | rusty_nether_ores | `mods/rusty_nether_ores` | 2 | Std | rekkit_core | active | ✓ | ✓ 18/18 | ✓ 53/53 | ✓ | ✓ 34/34 | ✓ | ✓ | ✓ 74/74 | ✓ | · | — | rk-aol | nether-ores |
| 25 | power_converters | `mods/power_converters` | 2 | Std | buildrust,inrustrialcraft_2,rustpower_2 | active | ✓ | ✓ | ✓ | · | ✓ | ✓ | · | · | · | · | — | rk-86f | power-converters |
| 26 | tubestuff | `mods/tubestuff` | 2 | Std | rustpower_2 | active | ✓ | ✓ | ✓ | · | ✓ | ✓ | · | · | · | · | — |  | quite-dead-walk |
| 27 | wireless_redstone_cbe | `mods/wireless_redstone_cbe` | 2 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-9s3 | wireless-redstone-cbe |
| 28 | icbm | `mods/icbm` | 3 | Hard | rekkit_core | active | ✓ | · 5/12 | · 20/262 | · | · 0/112 | · | · | · 0/157 | · | · | — | ## Description | achingly-humdrum-wall |
| 29 | ae2_stuff | `mods/ae2_stuff` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | ae2-stuff |
| 30 | assembly_line | `mods/assembly_line` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | assembly-line |
| 31 | atomic_science | `mods/atomic_science` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | atomic-science |
| 32 | basic_components | `mods/basic_components` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | basic-components |
| 33 | carpenters_blocks | `mods/carpenters_blocks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | carpenters-blocks |
| 34 | compact_storage | `mods/compact_storage` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | compact-storage |
| 35 | electric_expansion | `mods/electric_expansion` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | electric-expansion |
| 36 | autopackager | `mods/autopackager` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | excessively-snobbish-cows |
| 37 | extra_tic | `mods/extra_tic` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | extra-tic |
| 38 | fluid_mechanics | `mods/fluid_mechanics` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | fluid-mechanics |
| 39 | forbidden_magic | `mods/forbidden_magic` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | forbidden-magic |
| 40 | iguana_tinker_tweaks | `mods/iguana_tinker_tweaks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | iguana-tinker-tweaks |
| 41 | magic_bees | `mods/magic_bees` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | magic-bees |
| 42 | minefactory_reloaded | `mods/minefactory_reloaded` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | minefactory-reloaded |
| 43 | jabba | `mods/jabba` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | needlessly-educated-design |
| 44 | tconstruct | `mods/tconstruct` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | peculiarly-free-hands |
| 45 | endertech | `mods/endertech` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | perfectly-alert-fifth |
| 46 | recall_stones | `mods/recall_stones` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | recall-stones |
| 47 | redstone_arsenal | `mods/redstone_arsenal` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | redstone-arsenal |
| 48 | refined_relocation | `mods/refined_relocation` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | refined-relocation |
| 49 | rf_windmill | `mods/rf_windmill` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | rf-windmill |
| 50 | simply_jetpacks | `mods/simply_jetpacks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | simply-jetpacks |
| 51 | solar_flux | `mods/solar_flux` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | solar-flux |
| 52 | special_ai | `mods/special_ai` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | special-ai |
| 53 | bagginses | `mods/bagginses` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | starkly-gaping-truck |
| 54 | storage_drawers | `mods/storage_drawers` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | storage-drawers |
| 55 | automagy | `mods/automagy` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | terribly-abusive-verse |
| 56 | thaumic_energistics | `mods/thaumic_energistics` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thaumic-energistics |
| 57 | thaumic_horizons | `mods/thaumic_horizons` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thaumic-horizons |
| 58 | thaumic_tinkerer | `mods/thaumic_tinkerer` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thaumic-tinkerer |
| 59 | thermal_casting | `mods/thermal_casting` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thermal-casting |
| 60 | thermal_dynamics | `mods/thermal_dynamics` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thermal-dynamics |
| 61 | thermal_foundation | `mods/thermal_foundation` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thermal-foundation |
| 62 | travellers_gear | `mods/travellers_gear` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | travellers-gear |
| 63 | botania | `mods/botania` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | unusually-addicted-bite |
| 64 | gendustry | `mods/gendustry` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | very-talented-copy |
| 65 | witching_gadgets | `mods/witching_gadgets` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | witching-gadgets |
| 66 | factorization | `mods/factorization` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-m41 | absolutely-wanting-sail |
| 67 | agrarian_skies_2_triage | `planning/agrarianskies2_triage.md` | 4 | — | forestry | queued | · | · | · | · | · | · | · | · | · | · | · | rk-ivw | agrarian-skies-2 |
| 68 | charge_pads | `mods/charge_pads` | 3 | Std | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-be1 | charge-pads |
| 69 | xycraft | `mods/xycraft` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-doz | downright-obtainable-carpenter |
| 70 | equivalent_exchange_3 | `mods/equivalent_exchange_3` | 3 | Std | rekkit_core | deferred | · | · | · | · | · | · | · | · | · | · | · | rk-ryo | equivalent-exchange-3 |
| 71 | chickenchunks | `mods/chickenchunks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · |  | essentially-bawdy-note |
| 72 | omnitools | `mods/omnitools` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · |  | essentially-faded-organization |
| 73 | extra_bees | `mods/extra_bees` | 3 | Std | forestry | queued | · | · | · | · | · | · | · | · | · | · | · | rk-eh9 | extra-bees |
| 74 | extrabiomes_xl | `mods/extrabiomes_xl` | 3 | Std | rekkit_core | active | · | · | · | · | · | · | · | · | · | · | — | rk-0ud | extrabiomes-xl |
| 75 | gravitation_suite | `mods/gravitation_suite` | 3 | Std | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-azt | gravitation-suite |
| 76 | gravrust_gun | `mods/gravrust_gun` | 3 | Std | rekkit_core | active | ✓ | ✓ 20/20 | ✓ 52/52 | ✓ 1/1 | ✓ 7/7 | ✓ | ✓ | ✓ 2/2 | ✓ | · | — | rk-8po | gravity-gun |
| 77 | misc_peripherals | `mods/misc_peripherals` | 3 | Std | computercraft | queued | · | · | · | · | · | · | · | · | · | · | · | rk-k4p | misc-peripherals |
| 78 | modular_powersuits | `mods/modular_powersuits` | 3 | Hard | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-1rc | modular-powersuits |
| 79 | oxidized_pressure_plates | `mods/oxidized_pressure_plates` | 3 | Std | rekkit_core | active | ✓ | ✓ 4/4 | ✓ 17/17 | ✓ | ✓ 9/9 | ✓ | ✓ | ✓ 16/16 | ✓ | · | — | rk-dy0 | obsidian-pressure-plates |
| 80 | portal_gun | `mods/portal_gun` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-0hi | portal-gun |
| 81 | mystcraft | `mods/mystcraft` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-x8u | pretty-right-country |
| 82 | oxidized_shards | `mods/oxidized_shards` | 3 | Std | rekkit_core | deferred | ✓ | ✓ 17/17 | ✓ 59/59 | ✓ 9/9 | ✓ 12/12 | ✓ | ✓ 4/4 | ✓ 24/24 | ✓ 2/2 | · | — | rk-3d4 | soul-shards |
| 83 | steves_carts_2 | `mods/steves_carts_2` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-aip | steves-carts-2 |
| 84 | thaumcraft_3 | `mods/thaumcraft_3` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-hic | thaumcraft-3 |
| 85 | thaumic_bees | `mods/thaumic_bees` | 3 | Std | forestry | queued | · | · | · | · | · | · | · | · | · | · | · | rk-4be | thaumic-bees |
| 86 | twilight_forust | `mods/twilight_forest` | 3 | Hard | rekkit_core | active | · | · | · | · | · | · | · | · | · | · | — | rk-dha | twilight-forest |
| 87 | xenos_reliquary | `mods/xenos_reliquary` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-c59 | xenos-reliquary |
=======
| 9 | rekkit_core | `crates/rekkit_core` | core | Hard | — | growing: 35 for balkons_weaponmod, blood_magic, buildrust, equivalent_rust_2, icbm, inrustrialcraft_2, oxidized_shards, rustpower_2, thaumrust_3 | · | · | · | · | · | · | · | · | · | · | · | shared library complete (`crates/rekkit_core` v0.1.0) | rekkit-core-3 |
| 10 | enderstorage | `mods/enderstorage` | 1 | Std | rekkit_core | done | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | rk-0av | seriously-plastic-glass |
| 11 | thermal_rustpansion | `mods/thermal_rustpansion` | 1 | Std | rekkit_core | active | · | · | · | · | · | · | · | · | · | · | — | rk-6xj | thermal-expansion |
| 12 | blood_magic | `mods/blood_magic` | 3 | Big | rekkit_core | active | ✓ | ▶ 19/23 | · 58/453 | · 1/1 | · 4/248 | · | · | · 0/304 | · | · | — | ## Description | blood-magic |
| 13 | mffs | `mods/mffs` | 2 | Hard | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-avs | acceptably-demonic-door |
| 14 | ccsensors | `mods/ccsensors` | 2 | Std | computercraft | active | · | · 20/20 | · 22/67 | · | · 3/35 | · | · | · 0/34 | · | · | — |  | acceptably-dirty-gold |
| 15 | extra_rustpipes | `mods/extra_rustpipes` | 2 | Std | buildrust | active | · | · | · | · | · | · | · | · | · | · | — | rk-6hk | additional-pipes |
| 16 | advanced_rustchines | `mods/advanced_rustchines` | 2 | Std | inrustrialcraft_2 | active | ✓ | · 2/2 | · 5/14 | · | · 1/5 | · | · | · 0/7 | · | · | — | rk-1hg | advanced-machines |
| 17 | balkons_weaponmod | `mods/balkons_weaponmod` | 2 | Std | rekkit_core | active | · | · 27/27 | · 6/91 | · | · 3/53 | · | · | · 0/48 | · | · | — | rk-vwt | balkons-weaponmod |
| 18 | charging_rustbench | `mods/charging_rustbench` | 2 | Std | inrustrialcraft_2 | active | ✓ | · 2/2 | · 3/10 | · | · 1/4 | · | · | · 0/6 | · | · | — | rk-6t2 | charging-bench |
| 19 | compact_solars | `mods/compact_solars` | 2 | Std | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-5vi | compact-solars |
| 20 | dimensional_anchors | `mods/dimensional_anchors` | 2 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-p5e | dimensional-anchors |
| 21 | ic2_nuclear_control | `mods/ic2_nuclear_control` | 2 | Std | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-xwg | ic2-nuclear-control |
| 22 | iron_chests | `mods/iron_chests` | 2 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-dvv | iron-chests |
| 23 | rusty_nether_ores | `mods/rusty_nether_ores` | 2 | Std | rekkit_core | active | ✓ | ✓ 18/18 | ✓ 53/53 | ✓ | ✓ 34/34 | ✓ | ✓ | ✓ 74/74 | ✓ | · | — | rk-aol | nether-ores |
| 24 | power_converters | `mods/power_converters` | 2 | Std | buildrust,inrustrialcraft_2,rustpower_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-86f | power-converters |
| 25 | tubestuff | `mods/tubestuff` | 2 | Std | rustpower_2 | queued | · | · | · | · | · | · | · | · | · | · | · |  | quite-dead-walk |
| 26 | wireless_redstone_cbe | `mods/wireless_redstone_cbe` | 2 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-9s3 | wireless-redstone-cbe |
| 27 | icbm | `mods/icbm` | 3 | Hard | rekkit_core | active | ✓ | · 5/12 | · 20/262 | · | · 0/112 | · | · | · 0/157 | · | · | — | ## Description | achingly-humdrum-wall |
| 28 | ae2_stuff | `mods/ae2_stuff` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | ae2-stuff |
| 29 | assembly_line | `mods/assembly_line` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | assembly-line |
| 30 | atomic_science | `mods/atomic_science` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | atomic-science |
| 31 | basic_components | `mods/basic_components` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | basic-components |
| 32 | carpenters_blocks | `mods/carpenters_blocks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | carpenters-blocks |
| 33 | compact_storage | `mods/compact_storage` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | compact-storage |
| 34 | electric_expansion | `mods/electric_expansion` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | electric-expansion |
| 35 | autopackager | `mods/autopackager` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | excessively-snobbish-cows |
| 36 | extra_tic | `mods/extra_tic` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | extra-tic |
| 37 | fluid_mechanics | `mods/fluid_mechanics` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | fluid-mechanics |
| 38 | forbidden_magic | `mods/forbidden_magic` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | forbidden-magic |
| 39 | iguana_tinker_tweaks | `mods/iguana_tinker_tweaks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | iguana-tinker-tweaks |
| 40 | magic_bees | `mods/magic_bees` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | magic-bees |
| 41 | minefactory_reloaded | `mods/minefactory_reloaded` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | minefactory-reloaded |
| 42 | jabba | `mods/jabba` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | needlessly-educated-design |
| 43 | tconstruct | `mods/tconstruct` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | peculiarly-free-hands |
| 44 | endertech | `mods/endertech` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | perfectly-alert-fifth |
| 45 | recall_stones | `mods/recall_stones` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | recall-stones |
| 46 | redstone_arsenal | `mods/redstone_arsenal` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | redstone-arsenal |
| 47 | refined_relocation | `mods/refined_relocation` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | refined-relocation |
| 48 | rf_windmill | `mods/rf_windmill` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | rf-windmill |
| 49 | simply_jetpacks | `mods/simply_jetpacks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | simply-jetpacks |
| 50 | solar_flux | `mods/solar_flux` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | solar-flux |
| 51 | special_ai | `mods/special_ai` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | special-ai |
| 52 | bagginses | `mods/bagginses` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | starkly-gaping-truck |
| 53 | storage_drawers | `mods/storage_drawers` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | storage-drawers |
| 54 | automagy | `mods/automagy` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | terribly-abusive-verse |
| 55 | thaumic_energistics | `mods/thaumic_energistics` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thaumic-energistics |
| 56 | thaumic_horizons | `mods/thaumic_horizons` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thaumic-horizons |
| 57 | thaumic_tinkerer | `mods/thaumic_tinkerer` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thaumic-tinkerer |
| 58 | thermal_casting | `mods/thermal_casting` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thermal-casting |
| 59 | thermal_dynamics | `mods/thermal_dynamics` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thermal-dynamics |
| 60 | thermal_foundation | `mods/thermal_foundation` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | thermal-foundation |
| 61 | travellers_gear | `mods/travellers_gear` | 3 | Small | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | travellers-gear |
| 62 | botania | `mods/botania` | 3 | Big | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | unusually-addicted-bite |
| 63 | gendustry | `mods/gendustry` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | very-talented-copy |
| 64 | witching_gadgets | `mods/witching_gadgets` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | ## Description | witching-gadgets |
| 65 | factorization | `mods/factorization` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-m41 | absolutely-wanting-sail |
| 66 | agrarian_skies_2_triage | `planning/agrarianskies2_triage.md` | 4 | — | forestry | queued | · | · | · | · | · | · | · | · | · | · | · | rk-ivw | agrarian-skies-2 |
| 67 | charge_pads | `mods/charge_pads` | 3 | Std | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-be1 | charge-pads |
| 68 | xycraft | `mods/xycraft` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-doz | downright-obtainable-carpenter |
| 69 | equivalent_exchange_3 | `mods/equivalent_exchange_3` | 3 | Std | rekkit_core | deferred | · | · | · | · | · | · | · | · | · | · | · | rk-ryo | equivalent-exchange-3 |
| 70 | chickenchunks | `mods/chickenchunks` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · |  | essentially-bawdy-note |
| 71 | omnitools | `mods/omnitools` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · |  | essentially-faded-organization |
| 72 | extra_bees | `mods/extra_bees` | 3 | Std | forestry | queued | · | · | · | · | · | · | · | · | · | · | · | rk-eh9 | extra-bees |
| 73 | extrabiomes_xl | `mods/extrabiomes_xl` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-0ud | extrabiomes-xl |
| 74 | gravitation_suite | `mods/gravitation_suite` | 3 | Std | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-azt | gravitation-suite |
| 75 | gravrust_gun | `mods/gravrust_gun` | 3 | Std | rekkit_core | active | ✓ | ✓ 20/20 | ✓ 52/52 | ✓ 1/1 | ✓ 7/7 | ✓ | ✓ | ✓ 2/2 | ✓ | · | — | rk-8po | gravity-gun |
| 76 | misc_peripherals | `mods/misc_peripherals` | 3 | Std | computercraft | queued | · | · | · | · | · | · | · | · | · | · | · | rk-k4p | misc-peripherals |
| 77 | modular_powersuits | `mods/modular_powersuits` | 3 | Hard | inrustrialcraft_2 | queued | · | · | · | · | · | · | · | · | · | · | · | rk-1rc | modular-powersuits |
| 78 | oxidized_pressure_plates | `mods/oxidized_pressure_plates` | 3 | Std | rekkit_core | active | ✓ | ✓ 4/4 | ✓ 17/17 | ✓ | ✓ 9/9 | ✓ | ✓ | ✓ 16/16 | ✓ | · | — | rk-dy0 | obsidian-pressure-plates |
| 79 | portal_gun | `mods/portal_gun` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-0hi | portal-gun |
| 80 | mystcraft | `mods/mystcraft` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-x8u | pretty-right-country |
| 81 | oxidized_shards | `mods/oxidized_shards` | 3 | Std | rekkit_core | deferred | ✓ | ✓ 17/17 | ✓ 59/59 | ✓ 9/9 | ✓ 12/12 | ✓ | ✓ 4/4 | ✓ 24/24 | ✓ 2/2 | · | — | rk-3d4 | soul-shards |
| 82 | steves_carts_2 | `mods/steves_carts_2` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-aip | steves-carts-2 |
| 83 | thaumrust_3 | `mods/thaumrust_3` | 3 | Hard | rekkit_core | deferred | ✓ 1/1 | ✓ 135/135 | ✓ 466/509 | ✓ | ✓ 210/210 | ✓ | ✓ | ✓ 0/290 | ✓ | · | — | rk-hic | thaumcraft-3 |
| 84 | thaumic_bees | `mods/thaumic_bees` | 3 | Std | forestry | queued | · | · | · | · | · | · | · | · | · | · | · | rk-4be | thaumic-bees |
| 85 | twilight_forest | `mods/twilight_forest` | 3 | Hard | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-dha | twilight-forest |
| 86 | xenos_reliquary | `mods/xenos_reliquary` | 3 | Std | rekkit_core | queued | · | · | · | · | · | · | · | · | · | · | · | rk-c59 | xenos-reliquary |
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819

# Forestry: sources, module outline and spec split

Sources (step 1 to 3). Decompiled Java: `assets/decompiled/forestry_1.7.10-4.2.16.64` (Agrarian Skies 2, Forestry 4.2.16.64, Minecraft 1.7.10, 1359 files, 9.0 MB, primary) and `assets/decompiled/forestry` (Direwolf20 1.4.7 pack, Forestry 2.0.0.11, 916 files, 6.2 MB). Tekkit Classic 1.2.5 has no Forestry jar. Extracted assets: `assets/extracted/forestry/agrarian` (716 files, 2.9 MB) and `assets/extracted/forestry/direwolf20` (298 files, 1.8 MB).

Counts below are from `java_outline.py outline --classes` (class headers and file line ranges). Block, item, tile and GUI columns match class headers (`extends`), so they are approximate; the spec registry is the real count. Lines are file ranges (blank lines included).

## Module table

| Module (package) | Agrarian 4.2.16.64: classes | lines | block / item / tile / GUI | Direwolf20 2.0.0.11: classes | lines | block / item / tile / GUI |
|---|---|---|---|---|---|---|
| core (`core`, the root) | 281 | 17796 | 6 / 5 / 2 / 2 | 157 | 11318 | 9 / 0 / 4 / 1 |
| apiculture | 194 | 11518 | 8 / 16 / 14 / 20 | 116 | 10111 | 1 / 10 / 7 / 17 |
| arboriculture | 135 | 8871 | 25 / 8 / 11 / 2 | 76 | 4761 | 9 / 6 / 2 / 3 |
| factory | 114 | 6742 | 3 / 1 / 12 / 20 | 68 | 7184 | 0 / 0 / 0 / 19 |
| plugins (BuildCraft, IC2, etc.) | 40 | 5746 | 0 / 0 / 0 / 0 | 20 | 4438 | 0 / 0 / 0 / 0 |
| farming | 82 | 4894 | 8 / 1 / 5 / 2 | 57 | 4879 | 3 / 0 / 6 / 3 |
| mail | 63 | 3782 | 2 / 5 / 3 / 15 | 54 | 3360 | 0 / 4 / 0 / 11 |
| core/gui | 68 | 3445 | 0 / 2 / 6 / 22 | 32 | 1901 | 0 / 0 / 0 / 7 |
| lepidopterology | 42 | 3032 | 2 / 4 / 1 / 2 | none | none | none |
| energy | 35 | 1897 | 3 / 0 / 7 / 9 | 31 | 2235 | 2 / 0 / 0 / 10 |
| core/tiles | 30 | 1876 | 0 / 0 / 7 / 0 | (in core) | | |
| core/render | 23 | 1323 | 8 / 0 / 5 / 0 | 22 | 1018 | 5 / 0 / 0 / 0 |
| core/items | 29 | 1284 | 3 / 23 / 0 / 1 | 19 | 847 | 0 / 11 / 0 / 0 |
| storage (backpacks) | 20 | 854 | 0 / 5 / 0 / 5 | 13 | 753 | 0 / 2 / 0 / 3 |
| core/blocks | 16 | 760 | 9 / 0 / 0 / 0 | (in core) | | |
| food | 16 | 683 | 0 / 6 / 0 / 3 | 15 | 1024 | 0 / 2 / 0 / 3 |
| core/circuits | 15 | 596 | 0 / 1 / 0 / 2 | 16 | 944 | 0 / 3 / 0 / 2 |
| cultivation | none | none | none | 92 | 4625 | 4 / 0 / 2 / 16 |
| pipes | none | none | none | 11 | 800 | 0 / 0 / 0 / 2 |
| buildcraft (plugin) | none | none | none | 70 | 1998 | 21 / 0 / 0 / 0 |
| ic2 (plugin) | none | none | none | 16 | 524 | 0 / 0 / 0 / 0 |
| api (all sub-packages) | 432 | 14632 | | 244 | 11731 | |
| cofh, shade, invtweaks (bundled libs) | 21 | 540 | | 0 | 0 | |
| **Total** | **1470** | **78871** | | **1015** | **64380** | |

Notes:
- Direwolf20 has no lepidopterology; it has cultivation (crops) and the buildcraft, ic2 and pipes plugins. Agrarian has all the modules the conductor listed (core, factory, farming, apiculture, arboriculture, lepidopterology, storage, mail, energy, food) plus plugins.
- The `api` package is the public API the modules use. Read it on demand (`api/genetics` 41 classes, `api/apiculture` 36, `api/arboriculture` 30, `api/core` 24).
- `plugins` (5746 lines) and the `cofh` and `invtweaks` copies are the other mods' code, not Forestry's own machines. Decide whether they are in scope before writing tickets for them.

## Spec: what planning/mods/forestry.md has (188 lines)

Headings: 1 Overview & Version Target; 2 Apiculture (2.1 caste and life cycle, 2.2 chromosomes and Mendelian inheritance, 2.3 housing and alveary multiblock); 3 Arboriculture (7 lines); 4 Automated agriculture and farming (4.1 farm multiblocks); 5 Industrial machinery and biofuel (5.1 biofuel pipeline, 5.2 processing and energy machines); 6 Logistics: specialized backpacks (12 lines); 7 World generation (14 lines); 8 Complete registry (blocks, items); 9 Rekkit implementation notes.

Missing or too thin against the jar:
- **Lepidopterology** (3032 lines, Agrarian only): no section.
- **Mail** (3782 lines, 15 GUIs): no section.
- **Food** (683 lines): no section.
- **Plugins** (buildcraft, ic2, pipes): no section and no decision on scope.
- **core GUI, render, tiles, circuits, items** (about 7000 lines in Agrarian): no section for the shared GUI base, the block renderers, the circuit and upgrade items or the tile base classes.
- **Storage / backpacks** (854 lines, 20 classes): section 6 is 12 lines; no backpack tiers, slots, filters or GUI.
- **Energy engines** (1897 lines): only section 5.2 touches them; no per-engine rates.
- **Genetics API** (`api/genetics`, 627 lines): section 2.2 covers chromosomes only; no species, alleles or mutation tables.
- **Cultivation** (Direwolf20 only, 4625 lines): no section (only needed if Direwolf20 is a target).
- **Fluids, power and multiblock** are used throughout but have no systems section each (the spec does not say which rekkit_core types they use).

## Tasks for small workers

Shared parts first (no module depends on a module, only on these). Each task is at most 3 source classes or one part. Keys are for `make fleet-tickets`.

Phase A, shared:

| Key | Task | Java | Uses (rekkit_core / rekkit_hooks, names) | After |
|---|---|---|---|---|
| fo-a1-genetics | Genome model: species, alleles, chromosomes, mutation, Mendelian rules | `api/genetics` (41 classes), `api/apiculture/EnumBeeChromosome` | none (mod-local domain) | none |
| fo-a2-multiblock | Multiblock shape and validation for alveary and farms | `api/multiblock` (18), `core/multiblock` usage | `multiblock::MultiblockShape`, `validate_at` | none |
| fo-a3-rf | RF energy buffer and handler for machines | `cofh/api/energy` (EnergyStorage, ItemEnergyContainer, TileEnergyHandler) | `energy::RfBuffer`, `EnergyUnit`, `convert_energy`; hooks `rf::RfStore`, `RfReceiver` | none |
| fo-a4-fluid | Fluid tanks for factory and farming | fluid calls in `factory` (fermenter, squeezer, still) | `fluid::FluidStack`, `FluidTank`; hooks `machine::tank`, `set_tanks`, `page::fluid_sprite` | none |
| fo-a5-inventory | Machine inventory and side config | `core/items`, `factory` slot and side code | `inventory::ItemStack`, `Inventory`, `side::SideConfig`; hooks `machine::load`, `store` | none |
| fo-a6-gui-base | Shared GUI base, slot layout and widgets | `core/gui` (68 classes: pick the base, 3 classes; then widgets, 3 classes) | hooks `page`, `component_text`; `hooks::NativeScreen` | fo-a5-inventory |
| fo-a7-render | Block renderers and tile base | `core/render` (23), `core/tiles` (30, the base only: 3 classes) | hooks `model_box::block_box`, `lay` | fo-a2-multiblock |
| fo-a8-backpack-core | Backpack items, tiers and NBT | `storage` (BackpackMode, the item, the NBT: 3 classes) | `inventory::Inventory`; hooks `bridge::custom_data`, `game::Stack` | fo-a5-inventory |
| fo-a9-backpack-gui | Backpack GUI, slots, filters, sorting | `storage` (the GUI and filter: 3 classes), `core/gui` backpack part | `side`; hooks `page` | fo-a6-gui-base, fo-a8-backpack-core |

Phase B, modules (one part each; a part that is bigger than 3 classes is split into the subtasks shown):

| Key | Task | Java | After |
|---|---|---|---|
| fo-b1-alveary | Alveary multiblock, its tile and GUI | `apiculture` alveary classes (3) | fo-a2, fo-a1, fo-a5, fo-a6 |
| fo-b2-apiary | Apiary and bee housing tiles and GUI | `apiculture` apiary (3) | fo-a1, fo-a3, fo-a5, fo-a6 |
| fo-b3-bees | Bee items, life cycle, BeeManager, drops | `apiculture` bee items (3) | fo-a1, fo-b2 |
| fo-b4-bee-species | Species list, bee modifiers, default listeners | `api/apiculture` EnumBeeType, DefaultBee* (3) | fo-a1, fo-b3 |
| fo-b5-tree-blocks | Tree blocks, growth, leaves, fruit | `arboriculture` (3 of the 25) | fo-a7 |
| fo-b6-tree-items | Saplings, grafter, fruit items | `arboriculture` items and tile (3) | fo-b5 |
| fo-b7-farm-multiblock | Farm multiblock controller and plan | `farming` multiblock (3) | fo-a2, fo-a6 |
| fo-b8-farm-crops | Crop providers and farm logic | `farming` / `cultivation`? (3) | fo-b7 |
| fo-b9-fermenter | Fermenter and biofuel fluids | `factory` fermenter (3) | fo-a4, fo-a5, fo-a6 |
| fo-b10-squeezer | Squeezer, moistener, still | `factory` (3) | fo-a4, fo-a5 |
| fo-b11-carpenter | Carpenter, mill, recipe-driven machines | `factory` (3) | fo-a5 |
| fo-b12-engines | Burn and stirling engines, power rates | `energy` (3) | fo-a3, fo-a4 |
| fo-b13-butterflies | Lepidopterology species, genes, cocoon | `lepidopterology` (3) | fo-a1 |
| fo-b14-butterfly-tiles | Butterfly tile and GUI | `lepidopterology` tile and GUI (3) | fo-b13, fo-a6 |
| fo-b15-mail-post | Postal core, letter and stamp items | `mail` (3) | fo-a5 |
| fo-b16-mailbox-gui | Mailbox GUI and trade | `mail` GUI (3) | fo-b15, fo-a6 |
| fo-b17-food | Food items and effects | `food` (3) | none |
| fo-b18-worldgen | Tree and resource world generation | `core` worldgen (locate with `java_outline GREP=WorldGen`, 3) | fo-b5, fo-b1 |
| fo-b19-scope | Decide plugins (buildcraft, ic2, pipes) in or out of the port; write the decision | `plugins`, `pipes` (outline only) | none |

Phase C: `fo-c1-registry`, merge the parts' registry rows into section 6 and 7 of `planning/mods/forestry.md`, then `make fleet-tickets MOD=forestry CHECK=1`. Runs after every key above.

## Check before writing tickets

- Each key above is a rough split. The part writer confirms the class list with `java_outline` before writing.
- `make fleet-tickets` rejects a ticket with more than 6 files or 8 spec headings. Keep each part's files to the ones it writes.
- Nothing here is in the spec yet. Cultivation and the plugins are not in scope unless the conductor says so.

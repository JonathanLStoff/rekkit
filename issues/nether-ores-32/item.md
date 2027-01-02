---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-5
labels:
- key:blocks2-textures
- mod:rusty_nether_ores
- role:asset-smith
- step:5
- ticket
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: The 32 ore textures

Copy the 32 ore textures of the Agrarian Skies 2 jar (assets/netherores/textures/blocks/<Name>.png, 16x16) to textures/block/nether_<name>_ore.png through copies in asset-map.json. tile.netherores.hellfish.png is not used by the original's code: leave it out. The licence is open (Q1): local use only, nothing is released. Done: 32 textures there, each the same pixels as its original.

Size: ~40k tokens.
Read first: spec 4. Complete registry
Files: mods/rusty_nether_ores/asset-map.json, mods/rusty_nether_ores/content/assets/rusty_nether_ores/textures/block

## Comments

### 2026-12-27T23:03:44Z · @asset-smith

[asset-smith] done: 32 ore textures copied from the 2.3.2B1 jar with asset-map.json; hellfish_netherrack has no copied texture (vanilla_ok).
Files: mods/rusty_nether_ores/asset-map.json, mods/rusty_nether_ores/content/assets/rusty_nether_ores/textures/block/
TEXTURES: 32 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none. 32/32 identical to the jar's originals, compared directly. contract-check OWNER=asset-smith passes, but its texture comparison could not cover the blocks because they are not in the port yet. check-mods COMPLETE=1 FAILS: 33 'missing -> content-author' lines (all 33 blocks), none for asset-smith. hellfish_netherrack still needs its model to reference minecraft:block/netherrack (content-author). Licence open (Q1): local use only.

### 2026-12-27T23:11:47Z · @asset-smith

[asset-smith] done: 32 ore textures copied from the 2.3.2B1 jar; asset-map.json now uses source_archives; the full contract check passes with the blocks and models in place.
Files: mods/rusty_nether_ores/asset-map.json, mods/rusty_nether_ores/content/assets/rusty_nether_ores/textures/block/
TEXTURES: 32 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none. After changing source_jar to source_archives, `make contract-check MOD=rusty_nether_ores` (all owners) says 'rusty_nether_ores matches its contract.' with nothing left over. 32/32 textures were also byte-identical to the jar in a direct comparison. The hellfish_netherrack model uses minecraft:block/netherrack; no texture copied. nether_magnesium_ore and nether_silver_ore are identical because the original's Magnesium.png and Silver.png are the same file. check-mods COMPLETE=1 was not re-run after this fix; its earlier failure was the 33 blocks then missing. Licence open (Q1): local use only.

### 2026-12-27T23:11:47Z · @conductor

Report filed, status not changed to done: issuectl close nether-ores-32: Error: validation: issue nether-ores-32 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-27T23:03:44Z · @conductor

32 ore textures copied from the 2.3.2B1 jar with asset-map.json; hellfish_netherrack has no copied texture (vanilla_ok).

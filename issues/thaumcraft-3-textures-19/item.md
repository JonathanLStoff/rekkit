---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-5
labels:
- key:o2-tex-aura
- mod:thaumrust_3
- role:asset-smith
- step:5
- ticket
blocked_by: ['@thaumcraft-3-textures-14', '@thaumcraft-3-textures-15']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Textures: aura nodes

Map aura_1, aura_2, aura_3, pure, vortex, chaos and aura_lock from thaumcraft/resources for the node drawing, unchanged. Done: the assets build and the seven files exist. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~40k tokens.
Read first: spec Aura node sync and drawing
Files: mods/thaumrust_3/asset-map.json

## Comments

### 2026-12-28T06:20:16Z · @asset-smith

[asset-smith] done: The seven aura node textures are copied unchanged from thaumcraft/resources to textures/particle and recorded in asset-map.json.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_1.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_2.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_3.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/pure.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/vortex.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/chaos.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/aura_lock.png
TEXTURES: 0 block, 0 item, 0 gui, 7 particle (each 256x256, byte-identical to the original). SOUNDS: 0. UNMAPPED: none for this ticket. GENERATED: none. The ticket named no output folder and nothing in the mod references these files yet; I chose textures/particle, beside the existing wisp.png and sparkles, so the node drawing should use thaumrust_3:particle/<name>. textures/block/vortex.png (arcane bore head) is a separate, existing copy of the same sheet and was left alone. contract-check OWNER=asset-smith passes. check-mods COMPLETE=1 validates the content but still exits 1 with 49 missing assets, none of them these seven. The ones I saw are already ticketed, so no follow_up is filed: crucible, infernal_furnace and empty_space textures (thaumcraft-3-textures-21), warded_jar_all (thaumcraft-3-warded-18), candle drip #particle entries (thaumcraft-3-models), essentia_phial and wisp_essence creative tab entries (thaumcraft-3-essentia).

## Resolution

### 2026-12-28T06:20:16Z · @conductor

The seven aura node textures are copied unchanged from thaumcraft/resources to textures/particle and recorded in asset-map.json.

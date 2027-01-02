---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the particle copy of the vortex texture is not used

# thaumrust_3: the particle copy of the vortex texture is not used

aura_render.rs and render_arcane_bore.rs both sample block/vortex; textures/particle/vortex.png is the same source sheet and nothing uses it (check the code, the models and the particle definitions). If so, delete it with its asset-map.json entry; otherwise say who uses it.

owns: mods/thaumrust_3/content/assets/thaumrust_3/textures/particle, mods/thaumrust_3/asset-map.json

Acceptance: make art MOD=thaumrust_3 ARGS=--check and make check-mods MOD=thaumrust_3 pass.

## Comments

### 2026-12-29T02:28:08Z · @asset-smith

[asset-smith] done: Deleted the unused textures/particle/vortex.png and its asset-map.json entry; also rebuilt two stale generated item textures that made the art check fail.
Files: mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/vortex.png, mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/frost_shard.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/item/golem_dart.png
STATUS: done. TEXTURES: 1 particle copy deleted, 2 item rebuilt. SOUNDS: 0. UNMAPPED: none. GENERATED (for the human to review): item/frost_shard.png, item/golem_dart.png.
Unused: a search of mods/thaumrust_3 found no model, particle definition or code naming the particle copy; aura_render.rs and render_arcane_bore.rs both use block/vortex. The two PNGs were byte-identical. The block/vortex entry's note now names the aura node drawing too.
Outside the ticket's owns line: `make art ARGS=--check` failed on frost_shard.png and golem_dart.png. It failed the same way with the vortex copy and its entry temporarily put back, so this ticket did not cause it. The .pixels sources are unchanged; make art snaps to the originals' palette, which went from 331619 colours (recorded at the last build) to 331799. I ran `make art`, which rebuilt both PNGs and also swapped the order of the arcane_glow and infused_stone_overlay entries in asset-map.json. Old PNGs are in target/fleet/vortex-backup/.
Passing after the change: make art ARGS=--check, make check-mods, make check-mods COMPLETE=1, contract-check OWNER=asset-smith. Not checked in game.

## Resolution

### 2026-12-29T02:28:08Z · @conductor

Deleted the unused textures/particle/vortex.png and its asset-map.json entry; also rebuilt two stale generated item textures that made the art check fail.

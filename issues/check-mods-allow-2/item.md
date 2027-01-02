---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# check-mods: allow assets/minecraft/atlases/*.json in a mod

scripts/pack_mod.py refuses it as outside the owned namespaces, but Horizon's content-mods.md:1278 allows atlases under minecraft. Then add content/assets/minecraft/atlases/blocks.json with {"sources": [{"type": "minecraft:single", "resource": "minecraft:particle/flame"}, {"type": "minecraft:single", "resource": "minecraft:particle/lava"}]}: wand_draw.rs:666 needs both for the Wand of Fire.

## Resolution

### 2026-12-28T19:27:12Z · @conductor

scripts/pack_mod.py accepts atlas files.

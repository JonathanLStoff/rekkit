---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-5
labels:
- key:content-compression-binding
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-magnetism', '@blood-magic-bound-2', '@blood-magic-bound', '@blood-magic-contracts-11', '@blood-magic-contracts-12', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Block compression and binding recipes

Compression: 4 glowstone dust to 1 glowstone block (leftover 64), 4 snowballs to 1 snow block (leftover 8), and the advanced 2x2 and 3x3 storage-block recipes, cobblestone threshold 64. Binding: diamond pickaxe, axe, shovel and sword to bound pickaxe, axe, shovel and blade; apprentice blood orb to energy blaster. The one entry with unresolved field names (field_151174_bG to field_151168_bH) is reported, not guessed. The Thaumcraft entries are CONDITIONAL and stay out without Thaumcraft. Done: contract-check clean for each output; the level 1 scenario passes.

Size: ~100k tokens.
Covers: sigil_of_compression, bound_pickaxe, bound_axe, bound_shovel, bound_blade, bound_helmet, bound_plate, bound_leggings, bound_boots
Read first: spec Block compression (CompressionRegistry, initCompressionHandlers), Binding (BindingRegistry, `initBindingRecipes`)
Java: CompressionRegistry, BindingRegistry
Files: mods/blood_magic/content/data/compression.json, mods/blood_magic/content/data/binding.json

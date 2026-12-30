---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: the fifteen spell enhancement blocks need occludes false and turning ends too

Outside this ticket. Their blockstates have one fixed variant, spell_enhancement_base.json has the same mirrored side and flipped top UVs and no display transforms. The hook already sets input/output when the block JSON declares them. Generator to reuse: target/fleet/scratch/blood-magic-spell-3/gen.py (add ModelSpellEnhancementBlock).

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
- role:content-author
- ticket
blocked_by: ['@tc3-goo-sparkles']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the formed infusion altar glows inside

# thaumrust_3: the formed infusion altar glows inside

`BlockInfusionWorkbenchRenderer:23-33` draws an animated purple layer (`ss_world.png` tile 18, colour 0xC000C0, brightness 180) behind the altar's frame; the frame's sprites have transparent holes for it. The four models `models/block/infusion_altar{,_2,_3,_4}.json` have only the outer cube. Add the layer as `models/block/arcane_levitator.json` does with `arcane_glow` (same sprite, animation, tint and light), inset as in the Java, on the faces the Java draws. Also give the altar's contract notes the glow in a follow_up.

Acceptance: `make check-mods MOD=thaumrust_3 COMPLETE=1`, `make contract-check MOD=thaumrust_3` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/content/assets/thaumrust_3

## Comments

### 2026-12-28T21:48:02Z · @content-author

[content-author] done: The four formed infusion altar models have the animated purple glow (arcane_glow, 0xC000C0, block light 11) behind the frame's holes; all checks pass, not yet looked at in game.
Files: mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar_2.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar_3.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/infusion_altar_4.json
COUNTS: 4 block models changed; no blocks, items, recipes, loot tables or lang keys added. CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make contract-check (all owners) pass; make agent-gate pass; content-gen kept the models. MISSING: none. Glow: a cube at 0.32..15.68 (Java 0.02..0.98), six faces with cullface (renderAllSides, allsides=false), plus six inward-facing planes on the block's boundary (renderAllSidesInverted). Java draws an inward plane only where the neighbour is opaque; a model cannot say that, so all six are always there. They are behind the opaque glow and show only through the thin gap at its edges. shade is false because the Java sets one flat colour; arcane_levitator.json leaves shading on, and its Java was not checked for this. Not verified in game: no client was run. Scratch script target/altar_glow.py can be deleted.

## Resolution

### 2026-12-28T21:48:02Z · @conductor

The four formed infusion altar models have the animated purple glow (arcane_glow, 0xC000C0, block light 11) behind the frame's holes; all checks pass, not yet looked at in game.

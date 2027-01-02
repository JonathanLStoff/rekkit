---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-1-spec
labels:
- key:other_a-contracts-sky-b
- mod:mystcraft
- role:test-smith
- step:1
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: Sky and lightning renders

Write the second, independent contract of each pair for the same features, from the part spec alone and without copying the -a ticket. Behaviours: render_lightning_bolt (Advanced lightning bolt render, colored by gradient): L3: draws the bolt segments with a glow pass | L4: uses the bolt's gradient color when one is set; render_rainbow (Sky rainbow render): L3: draws 50 hue strips as an arc, scaled by the sky angle and rain | L4: shown only in ages with the rainbow symbol; render_star_fissure (Star fissure render: two-face glowing rift): L3: draws the top and bottom faces with per-frame random quads. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: render_lightning_bolt, render_rainbow, render_star_fissure
Read first: spec Client
Files: planning/mods/mystcraft.contract_b/render_lightning_bolt.json, planning/mods/mystcraft.contract_b/render_rainbow.json, planning/mods/mystcraft.contract_b/render_star_fissure.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.

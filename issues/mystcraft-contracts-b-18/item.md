---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-1-spec
labels:
- key:other_a-contracts-effects-decay-b
- mod:mystcraft
- role:test-smith
- step:1
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: Decay symbols: basic scatter and black sink

Write the second, independent contract of each pair for the same features, from the part spec alone and without copying the -a ticket. Behaviours: effect_decay_basic (Decay symbol: scatters decay blocks on chunk populate): L3: on chunk populate, places decay blocks scaled by the instability score | L4: placement stays between the configured minimum and maximum height; effect_decay_black (Black decay symbol: sinks decay into the first solid block): L3: on chunk populate, drops from a random height through air and fluids into the first solid block | L4: does nothing below the minimum height. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: effect_decay_basic, effect_decay_black
Read first: spec Environmental effects
Files: planning/mods/mystcraft.contract_b/effect_decay_basic.json, planning/mods/mystcraft.contract_b/effect_decay_black.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:blasts_big-render-light-beam
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-contracts-missiles', '@icbm-contracts-missiles-2', '@icbm-blast-core']
---

# rustbm: Light beam render and blast render glue

Draw the light beam column in the kind's colour, blend SRC_ALPHA ONE, no lighting. Done: contract-check clean for light_beam; its level 3 scenario passes.

Size: ~100k tokens.
Covers: light_beam
Read first: spec blasts_big: light beam entity (EGuang) and RGuangBang
Java: RGuangBang#a, EGuang#j_
Files: mods/icbm/hooks/src/glue/light_beam.rs

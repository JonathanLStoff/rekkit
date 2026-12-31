---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# spec: luggage_mob 'Sitting flag set to true' is wrong: func_70903_f(true) is setTamed

planning/mods/openblocks.names.md line 71 gives func_70903_f = setTamed, func_70904_g = setSitting. EntityLuggage ctor line 50 (func_70903_f(true)) tames the mob; the spec's open question 1 (sitting blocks the follow task) does not apply. Fix the spec lines for luggage_mob (ctor) and close open question 1.

## Resolution

### 2026-12-30T02:35:08Z · @conductor

Corrected in acbe0fca: tamed, not sitting; the open question has its answer.

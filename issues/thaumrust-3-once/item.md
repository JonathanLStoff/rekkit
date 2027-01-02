---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels:
- step:8
---

# thaumrust_3: once, a Potency 3 zap took 10 health instead of 6 (not reproduced in 70 tries)

Seen once: full run Y (build 241c96ae1f61-faa0a8538623, game 4, 2026-12-29), scenario "wand_of_lightning Potency 3 hits for 6 instead of 3 [b]": the iron golem had 90 health after a 0.2 s hold where 94 is right (3 + potency 3). The trace (tmp/qa/trace_Y4.jsonl, lines 57422-57433) shows normal timing (6 ticks of hold) and no other entity.

Not explained. 4 is the damage of the wand's own blow (LIGHTNING_HIT_DAMAGE, attack_wands.rs:20; the original's ItemWandLightning:157), but no left click is in the trace. 70 repeats of the same steps on the same build all gave 94 (target/mound/rep1.txt, rep2.txt), under the load of four games.

If it comes back: log the damage type of each hit the golem takes.

## Comments

### 2026-12-30T01:04:28Z · @conductor

A second unexplained loss: run V1, iron_golem_guardian (chunk reload) scenario: the NoAI cow three blocks from the creeper had 9 of 10 health after 500 ticks at noon. The golem's own hits cannot be 1 (guard.rs:258, darts.rs:606). 8 repeats: always 10. Both were NoAI mobs standing on stone in a loaded test area.

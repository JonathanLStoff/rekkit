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

# thaumrust_3: review the golem darts (darts.rs) against the Java

Owner parity-critic. Left over from tc3-review-golemjobs: hooks/src/glue/entities/golems/darts.rs (940 lines) against AIDartAttack, EntityDart and the dart parts of EntityGolemWarrior and EntityGolemIronGuardian. The spec's numbers: 30 ticks apart, range 12, damage 0.4 x the melee strength, speed 1.6, spread 7.0 (3.5 with the perception core), sound golemironshoot, five smoke particles at launch.

## Resolution

### 2026-12-28T21:37:14Z · @conductor

In tc3-golem-faces / tc3-review-golemlook; the straw golem's tests were corrected and pass.

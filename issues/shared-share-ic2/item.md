---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: advanced-machines-1
---

# shared: share the IC2 wrench and machine blast

mods/inrustrialcraft_2/hooks/src/glue/wrench.rs: is_wrench(id: &str) -> bool, wear(game: &mut Game, id: &str, points: i32) -> bool and the private Wrenched part (closed list BLOCKS); glue/blast.rs: Charge, MACHINE, explode(game: &mut Game, center: [f64; 3], charge: &Charge).

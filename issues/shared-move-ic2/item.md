---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: advanced-machines-1
---

# shared: move the IC2 machine recipe lists to a shared crate

advanced_rustchines runs on the same lists. From mods/inrustrialcraft_2/src/machine/recipes.rs + recipes.json: struct Recipe { input, input_count, output, output_count } and fn find(kind: Kind, item: &str, count: u32, tagged: &dyn Fn(&str) -> bool) -> Option<&'static Recipe>.

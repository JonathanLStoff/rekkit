---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels:
- core
- for:thaumrust_3
---

# rekkit_core: XorShift64 has two unit() methods, so the crate does not compile

crates/rekkit_core/src/lib.rs has pub fn unit -> f32 at line 2020 and pub fn unit -> f64 at line 2043 (E0592 plus type errors in gaussian at 2047-2049). The file has no uncommitted changes; its latest commit is the merge 553ce0f9c, the likely source. It stops every crate that depends on rekkit_core from building, and blocks tc3-thermal-renamed. thaumrust_3 needs the f32 one (aura/exchange.rs 101 and 119, research/notes.rs 236 and 292, worldgen/tree_shape.rs 241-242). Suggested fix: keep unit as f32, rename the f64 one (for example unit_f64) and use it in gaussian. A search of mods/**/src found no .unit() or .gaussian() calls outside thaumrust_3; callers elsewhere, such as crates/, were not searched.

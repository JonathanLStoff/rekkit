---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: lib.rs living_death must call glue::demon_placer::died, and glue/mod.rs must make demon_placer pub(crate)

Without it no crystal is ever dropped by a demon. Add `fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow { glue::demon_placer::died(host, event); Flow::Continue }` in lib.rs (the hook is top-level, [ours] living_death in mod-api.md) and change `mod demon_placer;` to `pub(crate) mod demon_placer;`. Then remove the #[allow(dead_code)] on died.

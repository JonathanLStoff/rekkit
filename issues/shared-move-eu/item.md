---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: advanced-machines-1
---

# shared: move the EU buffer and its glue to rekkit_core / rekkit_hooks

mods/inrustrialcraft_2/src/energy/buffer.rs: Buffer { new(energy: i32, capacity: i32, max_in: i32), demand(&self) -> i32, inject(&mut self, packet: i32) -> Injected }; mods/inrustrialcraft_2/hooks/src/glue/eu.rs: load(&Compound) -> Buffer, store(&mut Compound, &Buffer), everywhere, joins(&mut dyn Registrar, &BlockEntityTypeKey, Takes).

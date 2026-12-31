---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels:
- core
- for:icbm
---

# rekkit_core: a numeric 0..=9999 frequency key for RustBM (short frequency, clamped >= 0 by the GUI)

RustBM frequencies are a short number, not a dye triad; a shared key type would stop the local alias in mods/icbm/src/frequency.rs.

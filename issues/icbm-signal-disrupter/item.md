---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:contraption-disrupter-logic
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2', '@icbm-content-proximity', '@icbm-base-joule']
---

# rustbm: Signal disrupter: frequency, drain, and its screen

Pure Rust in src/frequency.rs: frequency as 0..9999, stored in the stack's frequency key; the 1 J per tick drain on the server, when joules is above 1; 80000 J capacity at 25 V through rekkit_core::energy::EuStorage. Glue in hooks/src/glue/frequency.rs: the frequency screen (id 5) with its text field (4 characters, clamp to >= 0, send the change). Done: contract-check is clean for signal_disrupter; its level 1 to 5 scenarios pass. Shared file: src/frequency.rs may be used by other RustBM slices; check before editing.

Size: ~120k tokens.
Covers: signal_disrupter, frequency_key
Read first: spec Contraption: Signal disrupter, Contraption: Signal disrupter screen
Java: ItHuoLuanQi, GFrequency
Files: mods/icbm/src/frequency.rs, mods/icbm/hooks/src/glue/frequency.rs

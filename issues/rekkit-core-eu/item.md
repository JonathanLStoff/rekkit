---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: rekkit-core-3
labels:
- core
- for:advanced_rustchines
closed: 2026-12-29
closed_by: conductor
---

# rekkit_core::eu::Buffer::inject should use saturating or 64-bit room

capacity + over - energy overflows an i32 when energy is near i32::MIN. advanced_rustchines avoids it by clamping energy to capacity - i32::MAX in Rates::apply; not blocking.

## Comments

### 2026-12-29T23:09:52Z · @conductor

Landed: Buffer::inject computes its room with saturating_add/saturating_sub (crates/rekkit_core/src/eu/mod.rs). clippy clean; not played. advanced_rustchines' local clamp in Rates::apply can stay.

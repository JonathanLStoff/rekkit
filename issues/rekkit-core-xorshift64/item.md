---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: rekkit-core-3
labels:
- core
- for:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# rekkit_core: XorShift64 needs a bounded integer and a 0-to-1 float

util::XorShift64 only has next_u64, one_in and chance_percent. Ports of nextInt(n) and nextFloat() need both; thaumrust_3 now has a private `below` in worldgen/hilltop.rs and `below` and `unit` in research/notes.rs.

## Resolution

### 2026-12-28T03:59:49Z · @conductor

Done by tc3-core-additions: XorShift64::below and unit; ItemStack::tag and component (rekkit_core 0.1.6, only additions).

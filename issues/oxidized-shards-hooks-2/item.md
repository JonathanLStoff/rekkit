---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-4
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards hooks: end each wave with Cage::end_wave and check the entity cap

hooks/src/cage.rs run_wave takes the Wave by value and drops it, so a full crowd still counts its tick and no cap applies. Pass &mut Wave, call wave.check_cap with the count of living cage-made mobs for which in_cap_range holds, then cage.end_wave(&wave) after the run. TESoulCage#g 85-87 also returns before count++ when the mob does not exist; run_wave's missing-kind return counts it.

## Resolution

### 2026-12-28T19:43:34Z · @conductor

Part of oxidized-shards-fix-cage-hooks, details noted there.

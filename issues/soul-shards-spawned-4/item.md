---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: spawned_mobs.rs is not rustfmt-formatted and fails agent-gate

agent-gate stops at `fmt --check` on mods/soul_shards/hooks/src/spawned_mobs.rs:85 (is_cage_made). The glyphs ticket said settings.rs was the only file the gate refuses, and does not cover this one. Fix: `rustfmt --edition 2024 mods/soul_shards/hooks/src/spawned_mobs.rs`.

## Comments

### 2026-12-28T17:21:19Z · @conductor

Covered by soul-shards-format (now) and soul-shards-take-2 (step 4).

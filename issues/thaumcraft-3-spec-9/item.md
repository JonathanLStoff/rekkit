---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: the Wand of Frost's shard flies at 1.5 x (1 + Potency / 2), not 1 + Potency / 2

ItemWandFrost passes 1 + potency / 2 to EntityFrostShard(world, living, par3), whose last line (EntityFrostShard.java:78) launches at par3 * 1.5. The spec's 'Frost shard projectile' section leaves the 1.5 out; followed as written, a plain shard would do 1 damage instead of 2.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).

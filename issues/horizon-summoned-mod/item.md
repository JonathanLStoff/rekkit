---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: a summoned mod thrown type's own saved keys do not appear to reach the mod

The scenario 'frost shard hurts for its speed times its damage' summons with damage:3.0d. I found no hook that hands a mod the summon's NBT, and entity_nbt.rs says of one loader that unknown keys are ignored; I did not confirm it for thrown types. The shard keeps its damage in an attachment (horizon:attachments), so a plain damage key leaves it at 1 and the 5 and 18 health checks would fail.

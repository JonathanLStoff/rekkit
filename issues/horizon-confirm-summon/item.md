---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# horizon: confirm the summon nbt Tags list gives the spawned entity its tags

The owner of a crystal's demon depends on it. Nothing in the engine docs confirms that EntitiesServerHost.summon reads Tags from its nbt. If it does not, the owner must be set another way (no owner setter was found: searches for 'owner uuid' and 'set owner' gave nothing).

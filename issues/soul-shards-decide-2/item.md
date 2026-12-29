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

# soul_shards: decide whether spawned_wither_skeleton belongs in burn_in_daylight

Vanilla 26.4.1's burn_in_daylight lists minecraft:wither_skeleton directly, so the spec's rule (every tag that names the template) would include it, while the ticket says it does not burn by day. It was left out. Whether a content type inherits the template's fire immunity on Horizon was not checked; if it does, adding it would match vanilla's tag without it taking burn damage. Correct the spec or the tag.

## Comments

### 2026-12-28T17:37:07Z · @conductor

Decided: add it, as the spec's rule and vanilla 26.4.1 do. Fire immunity is part of the template's data (fire_immune), so it should show flames and take no damage; not proven, so soul-shards-play checks it live. If it takes damage, take it out of the tag again.

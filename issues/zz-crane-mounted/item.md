---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# zz_crane: "a mounted block moved below y -500 is removed without a drop" may prove nothing

It summons with "horizon:attachments":{"openblocks:mounted_block":{...}}. For the golden eye that form was not read at all (runs ee2 to ee4); the form that works is {openblocks:{mounted_block:{sync:0b,value:{...}}}}. A block with an empty state is removed anyway. Not checked for the mounted block itself.

## Resolution

### 2026-12-31T02:49:24Z · @conductor

Already corrected by the lead before the merge: the scenario summons with the full record, first proves that such a block places itself at normal height, then checks -499 and -600.

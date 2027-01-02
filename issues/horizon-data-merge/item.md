---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: /data merge on an empty mod container leaves it without slots

Run deB: grave by setblock, data merge of perishedUsername, then the container answers with slots [] and 'container is full'. Without the merge the insert works (deG). Seen on the grave only.

---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: advanced-machines-3-2
---

# horizon: container_click is not asked for the world owner's own clicks

Its only call site is the hub guest path, so a mod cannot act before the owner's click on a slot of its block menu (the half used supplement). Workaround planned: compare the slot at the start of the next server tick, one tick late.

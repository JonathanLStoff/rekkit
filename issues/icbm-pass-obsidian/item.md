---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: pass obsidian explosion resistance and dig direction to breaching when the glue builds it

Breaching::new(step, cap) needs obsidian's explosion resistance as the source sees it and the source's direction (DOWN by default); the glue must supply both on creation and again when a saved blast is rebuilt.

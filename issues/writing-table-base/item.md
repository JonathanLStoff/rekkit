---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-2
---

# Writing table base collision box is unverified

BlockWritingTable.func_149743_a (:124-129) sets only the pillar; the base [0,0,0,16,2,16] comes from the outline and the item-render bounds at func_149683_g (:131-133) were not read.

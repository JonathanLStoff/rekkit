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

# openblocks contract autoenchantmenttable: eight scenarios have wrong checks; take the 'ff fix' versions

max level 8 and 0 (the screen step gives no texts), default level 1 (expect_container shows no components), repeat and stall (insert finds no slot after data merge), gauge half (the fluid stands 3 px inside the frame), XP side 80 mB (needs tick freeze), input refuses enchanted (old spelling of the enchantments component). Corrected ones passed and are in zz_autoenchant.json.

## Resolution

### 2026-12-30T23:55:02Z · @conductor

The eight corrected scenarios are merged (2716d72a6); each was seen passing in aeu3, aed2, aed4 or aed5.

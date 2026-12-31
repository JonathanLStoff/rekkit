---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: mystcraft-2-scaffold
---

# contract-check: crashes on string expect_item in falling_block, linkbook_entity, unstable contracts

scripts/contract_check.py line 488 expects a list [item, want]; the crash stops the gate for every mystcraft contract

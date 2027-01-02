---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: a stranger can put a luggage on a lead; in the original only its owner can

## Description

## Resolution

### 2026-12-31T09:04:49Z · @conductor

Repaired in 80b451427 (src/luggage/interact.rs): a lead goes on only for the owner. Unit test only; a stranger's click needs a second player and is on the list for a person.

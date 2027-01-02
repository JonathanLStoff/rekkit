---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:block_entities-contract-book-display-family-b
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract B: book_display_family

Write the contract for the display family (book display, lectern, bookstand, receptacle): one book, no gauge, the lectern accepts only books, from the Java and the spec's Machines section, with scenarios per attribute at their levels. Do not read the other contract. Done: make contract-check is clean for book_display_family.

Size: ~60k tokens.
Covers: book_display_family
Read first: spec Machines / devices
Files: planning/mods/mystcraft.contract_b/book_display_family.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.

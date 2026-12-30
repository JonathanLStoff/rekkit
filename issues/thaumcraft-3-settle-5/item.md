---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: settle which research a table picks when several match equally well

Owner: spec-writer for the decision, domain-builder-pro if it changes. Severity: low. Port: mods/thaumrust_3/src/research/notes.rs:187-205 takes the first on a tie in the order of the entry tables. Java: ResearchManager#findMatchingResearch:96-122 also keeps the first, but walks ResearchList.research, a HashMap by key (ResearchList:12), so its order is that of the keys' hashes and not the order of registration. Ties are common, as only the number of shared aspects counts. Fix: either sort by the original's hash order or note in the spec that table order was chosen.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.

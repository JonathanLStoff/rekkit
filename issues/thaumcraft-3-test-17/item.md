---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: test that the filled research tables auto-unlock exactly the contract's 18 entries

The entry tables were empty when known.rs was written, so its test uses a small table. Once they are filled, compare Known::default().unlock_auto(list) with facts.a.auto_unlocked in research_progress.json.

## Resolution

### 2026-12-28T05:25:38Z · @conductor

Now part of tc3-research-loose-ends.

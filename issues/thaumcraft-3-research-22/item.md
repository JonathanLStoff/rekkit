---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: research entries have no name or popup text

entries_a.rs, as it was during this ticket, gives no texts, so Entry::name is empty and ResearchList::name returns an empty string, while o3-book-texts puts the texts in the lang file. Decide on one place: have callers use book::lang_key, or fill Entry::texts.

## Resolution

### 2026-12-28T05:25:38Z · @conductor

Now part of tc3-research-loose-ends.

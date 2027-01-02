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

# thaumrust_3: research entries have no texts, ResearchList::name returns an empty string

None of entries_a to entries_d calls Entry::texts, so name, long_text and popup_text are empty for all 85 entries and ResearchList::name gives "" for each. Either fill them from research.xml or, if the texts are to come from the lang file (book.rs has lang_key), remove these fields and name(). The contract's notes ask for a unit test of each text of an entry.

## Resolution

### 2026-12-28T05:25:38Z · @conductor

Now part of tc3-research-loose-ends.

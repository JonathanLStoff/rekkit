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

# thaumrust_3: book.rs test must fail when pages.json is missing

the_ports_pages_are_the_originals returns early while pages.json does not exist. After o3-book-texts, remove the early return, and add a loader that includes pages.json as structures() does; an include of a missing file would not compile now. The texts ticket must use the lang keys described at the top of book.rs (research.thaumrust_3.<key>.name, .popup, .long, .page.<n>).

## Resolution

### 2026-12-28T05:25:38Z · @conductor

Now part of tc3-research-loose-ends.

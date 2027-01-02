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

# thaumrust_3: two tests of src/aspects/objects_mods.rs fail

Seen in the last full cargo test, possibly only because the file's ticket was still being worked on: check again once it is done. no_id_repeats_the_other_tables (line 129): left 33, right 34. a_tag_changes_no_item_of_the_other_tables (line 265): thaumrust_3:crucible gives Wood 8, Magic 4, Craft 4 where Magic 4, Craft 4 is expected.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.

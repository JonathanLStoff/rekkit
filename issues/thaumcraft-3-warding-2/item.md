---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: warding.rs DEFINED does not match the warded stone block files

cargo test fails: warding::tests::the_blocks_asked_for_are_those_the_content_defines, src/warding.rs:378, 'lime_warded_stone: change DEFINED'. The block's content file and the DEFINED list disagree; another ticket owns both.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-wire-4.

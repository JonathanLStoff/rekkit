---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 burial_mound contract: the two node scenarios expect a node from /place template

"a dark node of 400 to 599 in the middle (4)" places only the template and then expects a node; by the contract's notes the [b] node scenario depends on the same. The node is made by ThaumcraftWorldGenerator#generateSurface:160-163 after the mound, not by the mound, so they cannot pass as written. I did not catch the /place command (the `command` hook) just to satisfy the test. The test-smith should use a command that runs the mound step.

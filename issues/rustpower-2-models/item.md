---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# rustpower_2: the_models_know_every_look fails on a Windows checkout with CRLF line endings

mods/rustpower_2/src/looks.rs:451 compares gate_looks.json byte for byte with text ending in LF; git ls-files --eol shows i/lf w/crlf and no attribute for the file. Mark it eol=lf in .gitattributes, or ignore line endings in the test.

---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# hooks: java-show refused as a repeat when MEMBER holds a shell variable

The repeat guard compares the unexpanded command, so a second loop over other line ranges with $r was refused though it had not been read. Reran with literal ranges.

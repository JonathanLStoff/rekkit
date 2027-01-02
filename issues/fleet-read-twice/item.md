---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# fleet: the read-twice hook counts commands that were refused

A spec-show inside a command that was rejected before it ran was recorded as read, and the next try was refused with 'its output is still in your context'. It happened with the sections 'Warded Stone' and 'Casting wand actions', which I therefore never read; the Java covered both.

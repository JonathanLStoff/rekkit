---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-2-scaffold
---

# ccrustsensors: Page Down to the end of a reading, or stop early as the Java does?

Spec 2.9.1 says Down works while more rows than fit remain; the Java compares elements with rows and never shows the last rows of a long reading.

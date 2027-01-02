---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: make skill-show crashes on Windows with cp1252 output

scripts/fleet/spec.py raises UnicodeEncodeError on the arrow character; PYTHONUTF8=1 works around it.

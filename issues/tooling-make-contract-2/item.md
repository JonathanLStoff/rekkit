---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: make contract-check SCHEMA=1 does not validate contract files

Tickets give 'the files follow make contract-check SCHEMA=1' as their done condition, but it only prints the format and ignores MOD, so a malformed contract looks as if it passed.

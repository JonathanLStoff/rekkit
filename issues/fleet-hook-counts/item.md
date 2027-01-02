---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# The fleet hook counts a refused command as already run

A combined command holding make skill-toc SKILL=port-mod was refused before running; the plain make skill-toc was then refused as 'already ran in this session', though its output was never shown.

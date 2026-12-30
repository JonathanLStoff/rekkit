---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# make skill-show crashes on Windows with UnicodeEncodeError

make skill-show SKILL=port-mod SECTION="Layout of a mod" fails in scripts/fleet/spec.py line 80: print() to a cp1252 console cannot encode the section's characters, so agents cannot read that section.

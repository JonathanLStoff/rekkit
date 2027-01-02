---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: nether-ores-1
---

# skill-show crashes on Windows for sections with a dash character

make skill-show SKILL=mod-spec SECTION="Outline file and contracts" fails with UnicodeEncodeError (cp932) in scripts/fleet/spec.py line 80: stdout is not set to UTF-8.

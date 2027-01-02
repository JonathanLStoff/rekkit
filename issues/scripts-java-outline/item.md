---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# scripts: java_outline.py find crashes on an unbalanced bracket, spec.py skill-show on non-cp1252 text

make java-find TEXT="boolean b(yc" raises re.PatternError; make skill-show SKILL=port-mod SECTION="Layout of a mod" raises UnicodeEncodeError on Windows, so an agent cannot read that section.

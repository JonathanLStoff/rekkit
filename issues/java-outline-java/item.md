---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: wontfix
priority: normal
epic: nether-ores-1
closed: 2026-12-27
closed_by: conductor
---

# java-outline/java-show: decompiled enum strings can be wrong

Ores.java shows the arguments gem, dust, food, crushed, drop and crystal as empty strings; the class file has the real ones. Agents reading Ores with java-show will get wrong drops and recipes: use the spec's section 5. Other decompiled mods may have the same fault.

## Comments

### 2026-12-27T22:30:38Z · @conductor

Not a decompiler or java-show fault: checked Ores:20-24 on 2026-12-27, both show the strings. Only java-outline blanks string literals, by design. Read the values with java-show.

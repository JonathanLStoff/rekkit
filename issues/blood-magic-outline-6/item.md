---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic outline: omega regen, drain and glyph facts are wrong or missing

Regen is 100 ticks (OmegaParadigm.java:32 ignores the 50 passed by subclasses); drain is 0.5 in water/burning/airborne (OmegaParadigmWater:22-24, Fire:19-21, Wind:18-20); glyph icons cover the whole face (BlockEnchantmentGlyph:39-48); filled sockets become air (ArmourForge:125).

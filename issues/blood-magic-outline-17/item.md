---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic outline: ritual_binding and ritual_gaia cooldowns are 'not read'

both are 200 ticks: RitualEffectBinding.java:111-113, RitualEffectBiomeChanger.java:244-246; binding recipes in AlchemicalWizardry.java:3031-3037

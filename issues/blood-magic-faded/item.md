---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: faded rune block ids and tier limits for altar upgrade counting

UpgradedAltars#getUpgrades lines 159-160 re-count a faded rune at its IFadedRune#getAltarTierLimit tier when the altar tier is above the limit. The IFadedRune implementers were not read, so the ids and limits are unknown; upgrades() counts faded ids as nothing.

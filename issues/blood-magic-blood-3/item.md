---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-blood-letters
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-armour', '@blood-magic-contracts-13', '@blood-magic-contracts-14', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Blood Letter's Pack (chain armour)

Chain-material armour piece (ItemBloodLetterPack, armour type 0, ArmourUpgrade, IAltarManipulator). It is not named in the plan's armour lane; it is armour, so it is here. Its altar manipulation follows the altar lane's blood altar rules; the altar key is not known yet (reported). Done: make contract-check clean; the level 1 and 4 scenarios pass.

Size: ~100k tokens.
Covers: blood_letters_pack
Read first: spec blood_magic: item registry (slice: items)
Java: ItemBloodLetterPack
Files: mods/blood_magic/src/omega/bloodpack.rs, mods/blood_magic/hooks/src/glue/omega.rs

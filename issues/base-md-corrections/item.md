---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# base.md corrections: glasses sound is gadgets, soSerious does not gate serious glasses

ClientTickHandler's glasses sound is SoundEventsManager.isPlayerWearingGlasses, which checks ItemSonicGlasses (gadgets). soSerious only gates BrickManager and the fart key in the Java; serious glasses have no gate, recipe or loot.

## Resolution

### 2026-12-29T23:07:54Z · @issuectl

Corrected in base.md.

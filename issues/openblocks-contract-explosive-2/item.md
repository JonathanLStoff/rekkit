---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract explosive: scenarios that end in a fall or play in creative

A hit knocks the player off the small platform (now knockback_resistance 1); after a level 3 blast at the feet the player fell to death and spoiled the next scenario (now obsidian under the feet); after jump_height the player is in creative, where no fall counts (now survival again); a boost left over from an earlier scenario is used up first. What they expect is unchanged; all pass. The budget stopped me before I could put the JSON here. Paste: the "s" objects with "file" explosive of target/fleet/scratch/openblocks-sleeping-bag-4/paste2.json, except the two about /enchant and costs (bead openblocks-enchantment-data).

## Resolution

### 2026-12-30T19:20:30Z · @conductor

Pasted; passed in ks1/ks4.

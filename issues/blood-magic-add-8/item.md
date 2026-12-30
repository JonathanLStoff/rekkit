---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-5
---

# blood_magic: add needs_iron_tool / needs_stone_tool block tags

AlchemicalWizardry:1152-1169 sets pickaxe harvest level 2 on blood/speed/efficiency/sacrifice/self-sacrifice runes, ritual stone, imperfect and master ritual stone, blood and empty socket, pedestal, plinth, teleposer, and level 1 on the spell table (blockWritingTable is the chemistry set, blockHomHeart the spell table; check the names). The mod has only mineable/* tags, so a wooden pickaxe harvests them. Contracts say 'tool: not set in class' and miss this. Outside this brief's paths.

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

# openblocks wrench: its recipe is the game's own recipe for iron bars, so nobody can craft it

Run g2n: six iron ingots in the crafter give 16 iron bars, and the contract scenario "six iron ingots in two rows of three make one wrench" fails. The recipe is the original's (Config.java:834), and Minecraft 1.7.10 had the same one for iron bars. A person has to decide: another recipe for the wrench, or ours goes first and bars lose theirs. The scenario then follows the decision.

## Resolution

### 2026-12-30T08:42:19Z · @conductor

Same as openblocks-wrench-recipe, which waits for the user's decision.

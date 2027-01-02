---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract: two hand mirror scenarios expect the stack in the inventory right after closing

'a hand mirror loses its link when its mirror goes while the screen is open, and gives the items back' and mirrors.json:684 'the hand mirror keeps a stack it lacks the vis for and gives it back on closing'. ContainerHandMirror:87 throws the stack (dropPlayerItem), so it lies in front of the player first. The second also expects 8 items to pass with a level 1 node about 4 blocks away, but a node serves only within a quarter of its base level (AuraManager:273-278), here 0.25 blocks.

## Resolution

### 2026-12-29T04:09:51Z · @conductor

Fixed in the contracts: the thrown stack is fetched and picked up before it is counted.

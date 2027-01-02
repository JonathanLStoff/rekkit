---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# flag: the outline's post and wall sizes are twice the Java's width (2/16 wide, 10/16 deep, not 1/16 and 5/16)

setupDimensionsFromCenter takes half sizes (OpenModsLib openmods/block/OpenBlock.java:391-393: x - width .. x + width). BlockFlag.java:68-72 passes 0.0625 and 0.3125, so the post is 2/16 wide (x 7..9), a wall flag is 2/16 wide and 10/16 deep (z 3..13), an east/west wall is 10/16 wide and 2/16 deep. planning/mods/openblocks.md:1180-1196 and the outline attribute 'selection box 1/16 wide post ... 5/16 deep' say 1/16 and 5/16. The contract uses the Java's numbers.

## Resolution

### 2026-12-30T01:41:21Z · @conductor

Corrected: 2/16 and 10/16; setupDimensionsFromCenter takes half sizes.

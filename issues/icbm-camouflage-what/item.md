---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:base-camouflage-look
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2', '@icbm-camouflage-copy']
---

# rustbm: Camouflage: what the player sees (faces, glass sides, collision)

The hook-side render of the camouflage block, using the pure face rule from src/camouflage.rs (contraption-camouflage-logic; do not edit that file). Per face: the glass flag (with the Java's opposite-direction test for the four side faces, kept) picks glass, else the copied block's texture file, else blocks.png; the same-id face culling; not opaque, not a normal cube; grass and copied colour with the kept x-for-z column; collision only when isYing. Do not reopen the AO face pass (RBYinXing 166-811) beyond the face index it needs; a finding there is a follow_up. Done: its level 4 and 6 scenarios for camouflage pass (what a player sees on each side). Read further only if the spec leaves a doubt: TYinXing#getQing.

Size: ~120k tokens.
Read first: spec Base: Camouflage look (RBYinXing, BYinXing, TYinXing)
Java: RBYinXing#renderStandardBlock, RBYinXing#renderSpecial, RBYinXing#renderNorthFace, BYinXing#d, BYinXing#b, BYinXing#e, BYinXing#a
Files: mods/icbm/hooks/src/glue/camouflage_look.rs

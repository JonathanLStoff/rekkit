---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: the guide's shape flickers (z-fights) with glass placed in it

## Description

## Comments

### 2026-12-31T17:47:44Z · @domain-builder-pro

[domain-builder-pro] done: The guides' shapes no longer flicker on glass, and their boxes are seen through stained glass, ice, slime and water.
Files: mods/openblocks/src/guide/shape_draw.rs, mods/openblocks/hooks/src/guide/shape_draw.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/content/assets/openblocks/shaders/pipeline/guide.wgsl, planning/mods/openblocks.contract/zz_glass.json
CAUSE (seen on native-050b304-183ce08d5d0b, run glold1, photo_gl_side_b.png: a white shard in tinted glass, a jagged edge in red glass): the slabs' quads lay on block faces and were drawn after the see-through blocks, which write depth. The light behind such a block was missing or came and went.
REPAIR: the shape is drawn once, whole, after the solid blocks and before creatures and see-through blocks, with quads 0.025 inside the shape. A mod cannot draw a shader between creatures and see-through blocks, and creatures would cover the light of the boxes before them. So pixels whose ray meets the box of a creature or block entity (at most 64, creatures up to 96 blocks from the eye, block entities up to 48, listed once a tick) are left out and drawn after them with the 16 slabs as before. A ray that meets a see-through block never goes that second way.
LIMIT: where a creature or chest and a stained glass, ice, slime, honey or water block lie on one ray, the boxes before the creature do not shine over it. The same if more than 64 such blocks lie on the rays to the creatures. The see-through blocks are a list of vanilla names (is_blended): another mod's stained glass is not in it.
TRIALS: 3 of contract guide in zz_glass.json. They fail on native-050b304-183ce08d5d0b (glold3) and pass on native-050b304-3828e3cd3744 (glf1). With 0.01 between the places some pixels at edges always change, so the limits are numbers: the side view changed 18763 and 39839 pixels after the repair, 51278 and 67766 before (limits 35000 and 60000); far, second pair, 1830 against 3074 (limit 2500). The near view does not tell the builds apart; the trial on boxes behind white glass does (0 of 12420 pixels before, all after).
GRAPHICS: the same three trials pass with improvedTransparency on (gloit1).
OLDER: guide and builder_guide drawn 11 of 11 (glf2); without a window all in glf3 (54 of 58 played there before the time limit, the last 4, all trophy, in glf7).
SPEED, half axis 128, frames per second bare / in the shape / 190 blocks off / in it with two pigs: new 965/726/903/964 and 730/666/740/542; old 1090/786/972/683 and 1033/803/1026/941. Each run had another world and other work ran on the computer, so this shows no clear loss and proves no gain. I found no record of openblocks-measure-guides to compare with.
POINT 3, photographed beside glass (gltmp2, trials not kept): projector cone and imaginary block do not flicker; the pattern of an imaginary block's texture cuts holes in the ice beside it, the same in both photos. Golden egg: no flicker, but its beams vanish behind stained glass (follow-up). Read only, no photo: village highlighter's lines (boxes 1/16 off the block faces, drawn with the block entities), crane's line, cannon's line, sky block; I did not look at elevators and path.
make agent-gate MOD=openblocks: passed. 909 domain tests and the hooks crate's tests pass. Build: native-050b304-3828e3cd3744 (2 builds made).

### 2026-12-31T17:54:28Z · @conductor

Checked by the lead: photos right, 3 trials fail on the old build (glold3), pass on the new one (glf1, gloit1). Commit bb9b513ff.

## Resolution

### 2026-12-31T17:47:44Z · @conductor

The guides' shapes no longer flicker on glass, and their boxes are seen through stained glass, ice, slime and water.

---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:glider-render
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-asset-map', '@openblocks-hang-glider', '@openblocks-hangglider-hang', '@openblocks-hangglider-hang-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Hang glider draw, owner's lean and the hand item

render.rs holds the numbers: the 4.8-block quad (half 2.4), the yaw interpolation with the wrap, the offset table for owner and others, first and third person, deployed and not, the 0.4 fold when not deployed, and the first-person visibility rule. hooks/src/glider/render.rs draws the quad through register_entity_renderers and the transforms in that order. pose.rs applies the 75 degree lean (and the three body fields once open question 4 names them) through set_player_pose for each player whose glider is deployed, client only. hand.rs hides the item in the hand while a glider is out and draws the icon transform (0, -0.3, 0; 1.5; 50; 335; -0.9375, -0.0625, 0; thickness 0.0625) otherwise. Done: the level-3 scenarios of hang_glider_render and glider_pose pass; the quad and transforms match the outline's numbers.

Size: ~150k tokens.
Covers: hang_glider_render, glider_pose
Read first: spec hang glider render, glider pose, hand item (the hang glider in the hand)
Java: EntityHangGliderRenderer#func_76986_a, EntityHangGliderRenderer#interpolateRotation, GliderPlayerRenderHandler#onPlayerBodyRender, ItemRendererHangGlider#renderItem
Files: mods/openblocks/src/glider/render.rs, mods/openblocks/hooks/src/glider/render.rs, mods/openblocks/hooks/src/glider/pose.rs, mods/openblocks/hooks/src/glider/hand.rs

## Comments

### 2026-12-30T15:19:43Z · @subagent

[subagent] partial: Wing and lean look right in the photos; in third person the item still shows in the hand, and the fix for that is neither compiled nor seen.
Files: mods/openblocks/hooks/src/glider/render.rs, mods/openblocks/hooks/src/glider/pose.rs, mods/openblocks/hooks/src/glider/hand.rs, mods/openblocks/src/glider/render.rs, mods/openblocks/content/assets/openblocks/shaders/pipeline/hang_glider.wgsl, mods/openblocks/hooks/src/lib.rs
STATUS: partial
PHOTOS of run gl4 (build native-050b304-f8b99deadca7, target/e2e-report/part_gl4) that I looked at. In the air: behind, side, below, front, and first person looking up: the wing is over the player with its tip ahead. On the ground: the wing is on the player's back (side); in first person neither wing nor item is in view. First person straight ahead in the air I saw only in run gl1. The wing was the wrong way round in gl1 and was turned after it.
NOT LOOKED AT from gl4: photo_oo_above, photo_oo_g_behind, photo_oo_g_front.
TEST: 'the hand shows no hang glider item while a glider is out [b]' was not among the failures of gl4. It does not cover third person: photo_oo_behind and photo_oo_below show a small glider in the right hand, where the original draws none (ItemRendererHangGlider.java 26). has_out in render.rs now also finds the own player by place; NOT COMPILED, NOT SEEN.
LEFT: build, play 'oo looks air' again and look at the hand; make hooks-cargo. Another player's glider has never been seen: every run had a single client.

### 2026-12-30T15:19:44Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T16:40:02Z · @domain-builder-pro

[domain-builder-pro] partial: The wing, the lean and the empty hand look right in the pictures of this build, but the drawn runs were cut off
Files: mods/openblocks/src/glider/render.rs, mods/openblocks/hooks/src/glider/render.rs, mods/openblocks/hooks/src/glider/pose.rs, mods/openblocks/hooks/src/glider/hand.rs
LOOKED AT in gl9 (cut off, so no pass): photos held and out are the same view, only the item is gone from the first-person hand; behind, below and front show the wing over the leaning player and no small glider in the hand, so the third-person fix works. The contract scenario 'the hand shows no hang glider item' passed in gl4, which ended, on a build from before that fix (the first person's code is the same). NOT PROVEN: a drawn run that ends; what other players see (their offsets have unit tests only); a player who holds a hang glider without one out, within 1.5 blocks of a player who glides, is drawn without the item too, because the engine tells the item's drawing only the holder's place. A PERSON should judge the wing's place beside the original. What is open needs one drawn run without any wait while the pause menu is open: the two sneak scenarios, the hand, oo tunnel and oo lift (steps in target/fleet/scratch/openblocks-hang-glider/zz_glider_last.json). RUNS: gl3 and gl4 are the earlier agent's, on build f8b99deadca7. gl5 on ab3e18af1585. gl7 (7 of 7, ended) played on another agent's build f9ec2fd45024, finished a minute before this agent's edits to entity.rs and keys.rs, so it does not prove the new follow code. gl8 (6 of 6, ended) on ea0bc81b866b with the present source. gl11 (5 of 6, ended) on ed0d70b6aedb with the present source. gl9 and gl10 (both --drawn) were CUT OFF and are no passes: a scenario of this agent pressed esc, the pause menu stopped the game, and the wait after it never ended. The run budget (6) is used up. TEST: cargo test (mods/openblocks) 514 pass; clippy -D warnings clean; hooks-cargo rc 0 (one warning, in src/paint/mixer.rs, not the glider's); check-mods rc 0. CORE-NEEDS: none.

### 2026-12-30T16:40:03Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T17:26:12Z · @conductor

Built; "the hand shows no hang glider item" passes in gl12 on the last source, and the pictures were looked at.

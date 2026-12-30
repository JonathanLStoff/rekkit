---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: jar sounds, amber's light and sides

The warded jar, brain in a jar and jar of essentia break and step with the sound event thaumrust_3:jar (JarStepSound:8-14). JSON names only a vanilla block, so give them a sound type part as hooks/src/glue/blocks/crystal_sound.rs does (share the code).
Also amber_block and amber_bricks: light opacity 3 and solid sides (BlockCosmeticOpaque:34-37, 67-73), if a BlockPart method can say so (planning/mods/thaumrust_3.engine/blocks.md); if none can, report a follow_up `horizon: ...`.
Done: cargo test --locked passes in both crates; tests show the jar sound.

## Comments

### 2026-12-28T17:54:40Z · @hook-engineer

[hook-engineer] partial: Warded jar and brain in a jar now use thaumrust_3:jar for breaking, placing, steps, falls and hits, sharing one part with the crystals. Amber is unchanged: no BlockPart method or JSON property sets light opacity.
Files: mods/thaumrust_3/hooks/src/glue/blocks/step_sound.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_sound.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs
STATUS: partial (jars done; amber waits on the follow_ups)
HOOKS: BlockPart sound_type -> StepSound -> gives the mod's own sound; BlockPart play_hit_sound -> StepSound -> plays it while mining.
The jar of essentia is an item that places a warded jar, so it needs no part of its own.
The tests cover the sound values, the hit volume and pitch, and that both events are in sounds.json. No test covers the two block_part calls that attach the sound to the jars, and it was not heard in the game.
AMBER: sides need no hook, by reading only (not tested): amber has the glass template and no declared shapes, so it keeps glass's full-cube faces (mod_content/block_rules.rs patch_sturdy_faces). Opacity: light dampening is only readable (block_state_light_dampening); mod_content.rs takes it from the template or the shape.
GAPS: see the horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in both crates (hooks: 460).

### 2026-12-28T17:54:40Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T17:55:52Z · @conductor

Rust side done. The placed features, amber's conductor property and the look in the game went to tc3-content-loose-5 and step 8.

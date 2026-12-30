---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the magic mirror sounds like a jar

`BlockMirror` (constructor, line 17) uses `JarStepSound`; our magic mirror still sounds like vanilla glass. In `mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs`, `register()`: attach `super::step_sound::JAR` the way `brain_jar.rs` (about line 42) does. Check that hit and break sounds are what the original's `JarStepSound` gives.

Acceptance: `cargo test --locked` in `mods/thaumrust_3/hooks` passes.

## Comments

### 2026-12-28T18:53:52Z · @hook-engineer

[hook-engineer] done: The magic mirror makes the jar sound at the original's volume 0.5 and pitch 2.0, not vanilla glass.
Files: mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/step_sound.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_sound.rs
STATUS: done
DIFFERS FROM THE TICKET: it said to attach step_sound::JAR, but BlockMirror:17 is JarStepSound("jar", 0.5F, 2.0F) while BlockJar:14 is ("jar", 1.0F, 1.0F). StepSound now holds volume and pitch (StepSound::new), and the mirror attaches a new step_sound::MIRROR (0.5, 2.0). JAR and CRYSTAL keep 1.0, 1.0 (BlockCrystal:24).
HOOKS: BlockPart::sound_type -> StepSound -> break, step, place, hit and fall are thaumrust_3:jar at 0.5/2.0; BlockPart::play_hit_sound -> StepSound -> mining hit at volume 0.1875, pitch 1.0.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in hooks pass (505). Checked by unit tests and the Java only: not listened to in the running game.

## Resolution

### 2026-12-28T18:53:52Z · @conductor

The magic mirror makes the jar sound at the original's volume 0.5 and pitch 2.0, not vanilla glass.

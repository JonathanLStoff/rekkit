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

# thaumrust_3: a broken warded jar or brain in a jar throws crumbs

Low. Owner: hook-engineer. Java BlockJar#addBlockDestroyEffects:132-134 returns true, so no break particles appear. The port stops only the hit particles (warded_jar.rs:142, brain_jar.rs:224) and no file under hooks/src uses add_destroy_effects, which the engine has. Fix: add_destroy_effects with *event.material = None on both jar blocks.

## Resolution

### 2026-12-28T21:57:38Z · @conductor

In tc3-washed-away / tc3-bore-dust.

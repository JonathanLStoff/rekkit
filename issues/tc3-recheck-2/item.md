---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: second look at the fixes of the recheck

# thaumrust_3: second look at the fixes of the recheck

The recheck (`issuectl show tc3-recheck`; its report: target/fleet/inbox or the issue's notes) ended with "fix-first": F1 (must-fix) zombie leaders, reinforcements and a random follow range on Hard for the angry zombies; F2 (minor) HITS maps never cleared. `tc3-fix-hard` fixed them, and made the wizard tower's WARN a debug line.

Review only these fixes, nothing else:
1. `mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs`: `joined`, `make_plain`, `gone`, `stopped`. Does an angry zombie or giant come out as the original (EntityBrainyZombie, EntityGiantBrainyZombie: fixed health 25 and 60, no leader bonus, no reinforcements), also after a save and load, and is no other mod's or vanilla's mob touched (namespace check first)?
2. `mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs`: `gone`, `stopped`. Is the map cleared for an entity that leaves and at server stop, and still kept while its owner needs it?
3. Is a hurt zombie of an old save handled sensibly?

The game was played: on Hard 60 angry zombies all had 25 health and 40 giants 60, none calls for help (the same test failed on the build before the fix).

Report the verdict as `VERDICT: pass` or `VERDICT: fix-first` with each finding (file:line, what, why, how to fix). Edit nothing.

Acceptance:
- [ ] a verdict, with findings if any

owns: (nothing)

## Resolution

### 2026-12-30T02:45:18Z · @conductor

VERDICT: pass (parity-critic, read-only): F1 and F2 fixed, no new finding.

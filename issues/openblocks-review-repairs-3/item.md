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

# openblocks: repairs after the fourth independent review

## Description

## Comments

### 2026-12-31T09:03:02Z · @domain-builder-pro

[domain-builder-pro] done: All six points of the fourth review repaired and played; the damaged map file and the pitch of the voice are proven by unit tests only.
Files: mods/openblocks/src/crane/whitelist.rs, mods/openblocks/src/crane/carried.rs, mods/openblocks/hooks/src/crane/carried.rs, mods/openblocks/hooks/src/crane/draw_backpack.rs, mods/openblocks/src/death/cause.rs, mods/openblocks/src/death/mod.rs, mods/openblocks/hooks/src/death/cause.rs, mods/openblocks/hooks/src/death/mod.rs, mods/openblocks/hooks/src/death/drops.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/src/maps/data.rs, mods/openblocks/hooks/src/maps/cartographer.rs, mods/openblocks/content/data/openblocks/horizon/entity_type/mini_me.json, mods/openblocks/hooks/src/egg/mini_me.rs, mods/openblocks/hooks/src/egg/mini_me_steps.rs, mods/openblocks/hooks/src/egg/mod.rs, mods/openblocks/hooks/src/sleep/sleeping_bag_render.rs, planning/mods/openblocks.features.json, planning/mods/openblocks.parts/crane.features.json, planning/mods/openblocks.parts/crane.md, planning/mods/openblocks.contract/zz_fix3.json
STATUS: done. Trials: planning/mods/openblocks.contract/zz_fix3.json, 18 scenarios, each seen to pass (runs fz3a, fz3b, fz3c, fz3d; build native-050b304-dc79aff1dbb1).
TEST: cargo test (domain): 895 passed, 1 failed (world::cannon a_shot_comes_down_on_its_target, not this bead's); hooks-cargo test: 44 passed. Clippy names nothing in the files of this bead.
DEFERRED: a damaged map file is proven by a unit test only (no step can damage a file); the height of the mini me's voice is not measurable by a step (the type file's voice_pitch 1.5 is tested as a value; the engine has its own test that it reaches hurt and death sounds).
CORE-NEEDS: none.
Lava: the original does NOT put the block into a lava cell: EntityBlock 193 asks isAirBlock, EntityMountedBlock.canRelease 26 the same. A click in lava lets nothing go, in ours too. Crane lost in lava: first air cell of the seven, in both; none: the original drops it to burn, ours takes a lava or fire cell so that nothing is lost.

## Resolution

### 2026-12-31T09:03:02Z · @conductor

All six points of the fourth review repaired and played; the damaged map file and the pitch of the voice are proven by unit tests only.

---
created: 2026-11-12
updated: 2026-11-12
type: bug
status: fixed
priority: normal
labels:
- mod
- mod:rustpower_2
- needs:rekkit_core
- path:mods/rustpower_2
- step:4
- tier:Hard
- wave:1
beads_id: rk-qst.4.7
epic: redpower-2-4
closed: 2026-11-12
---

# builder: fix Timer logic gate pulse duration to 2 ticks per spec §2.3 and Java TileLogicPointer

Spec §2.3 line 82 and TileLogicPointer.java:150 specify a 2-tick output pulse; step_tick currently pulses for only 1 tick.

## Beads import

- Beads id: `rk-qst.4.7`
- Beads status: `closed`
- Beads priority: `2`
- Beads type: `bug`
- Created (Beads): 2026-11-01T21:01:12Z
- Closed (Beads): 2026-11-01T21:13:35Z
- Close reason (Beads): Fixed Timer logic gate output pulse duration to 2 ticks per spec §2.3 and TileLogicPointer

## Comments

### 2026-11-12T16:48:05Z · @beads-import

[2026-11-01T21:13:34Z · Jonathan Stoff] [domain-builder-pro] done: Fixed Timer logic gate output pulse duration to 2 ticks per spec §2.3 and TileLogicPointer
Files: mods/rustpower_2/src/lib.rs, mods/rustpower_2/tests/mod_tests.rs
STATUS: done
FILES: mods/rustpower_2/src/lib.rs, mods/rustpower_2/tests/mod_tests.rs
TEST: cargo test --manifest-path mods/rustpower_2/Cargo.toml pass (19 unit, 10 integration)
DEFERRED: none
CORE-NEEDS: none

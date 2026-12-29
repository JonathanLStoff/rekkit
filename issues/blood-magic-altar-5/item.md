---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-comparator
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-altar-4', '@blood-magic-soul-2']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Altar comparator output

src/altar/comparator.rs: level = min(15, current x 15 / max) where current is the owner's network essence and max is the orb's unmultiplied base capacity. Slot not an orb: 0. The tile entity's power output is the constant 5. Done: levels 0, half and full match the spec and the crate builds.

Size: ~60k tokens.
Covers: altar_comparator
Read first: spec Comparator output (`BlockAltar#func_149736_g`)
Java: BlockAltar#func_149736_g
Files: mods/blood_magic/src/altar/comparator.rs, mods/blood_magic/src/altar/mod.rs

## Comments

### 2026-12-28T19:33:15Z · @domain-builder

[domain-builder] partial: Altar comparator level and RS power output written in altar/comparator.rs; clippy blocked by a pre-existing unresolved mod_api import in alchemy/effects.rs (not owned).
Files: mods/blood_magic/src/altar/comparator.rs
STATUS: partial. FILES: mods/blood_magic/src/altar/comparator.rs. level(network: &SoulNetwork, bound_orb: Option<(u8, &Binding)>) -> u8 computes min(15, lp * 15 / orb_capacity(tier)) using network.lp(owner) and the unmultiplied base capacity from network::orb_capacity; None (slot not a bound orb) gives 0. RS_POWER_OUTPUT: u8 = 5 added for TEAltar#getRSPowerOutput. Stored LP is never negative per network.rs, so the clamp(0, 15) is a no-op for valid data. rustfmt applied. TEST: cargo clippy --manifest-path mods/blood_magic/Cargo.toml --all-targets -- -D warnings FAILED before reaching this file: error E0432 unresolved import mod_api in src/alchemy/effects.rs:4 (not owned by this bead). Type errors in comparator.rs could not be ruled out while that resolution error stands. No tests written per instruction. DEFERRED: none of the spec items for this bead; where RS_POWER_OUTPUT is used by the glue is not read (spec says so). CORE-NEEDS: none.

### 2026-12-28T19:34:01Z · @domain-builder

[domain-builder] done: Altar comparator level and RS power output written in altar/comparator.rs; clippy and rustfmt pass.
Files: mods/blood_magic/src/altar/comparator.rs
FILES: mods/blood_magic/src/altar/comparator.rs. level(network: &SoulNetwork, bound_orb: Option<(u8, &Binding)>) -> u8 computes min(15, lp * 15 / orb_capacity(tier)) using network.lp(owner) and the unmultiplied base capacity from network::orb_capacity; None (slot holds no bound orb) gives 0. RS_POWER_OUTPUT: u8 = 5 for TEAltar#getRSPowerOutput. Stored LP is never negative per network.rs, so clamp(0, 15) matches the Java for valid data. TEST: cargo clippy -q --manifest-path mods/blood_magic/Cargo.toml --all-targets -- -D warnings: pass (exit 0); rustfmt --check: pass. An earlier E0432 on alchemy/effects.rs had cleared by the re-run. No tests written per instruction. DEFERRED: the glue that reads slot 0 and calls level and RS_POWER_OUTPUT is not in this bead (spec says where it is used is not read). CORE-NEEDS: none.

## Resolution

### 2026-12-28T19:34:01Z · @conductor

Altar comparator level and RS power output written in altar/comparator.rs; clippy and rustfmt pass.

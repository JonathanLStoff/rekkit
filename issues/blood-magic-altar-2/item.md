---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-upgrades
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-altar']
closed: 2026-12-28
---

# blood_magic: Altar upgrades: rune counts and multipliers

src/altar/upgrades.rs: count the upgrade slots of the tier list by effect (speed S, efficiency E, sacrifice Sa, self-sacrifice Ss, altar capacity A, dislocation D, orb capacity O, better capacity B, acceleration Ac). Blood rune meta: 0 blank, 1 capacity, 2 dislocation, 3 orb, 4 better capacity, 5 acceleration; the block ids speed_rune 1, efficiency_rune 2, rune_of_sacrifice 3, rune_of_self_sacrifice 4. Tier 1: consumption 0, efficiency 1.0, sacrifice 0, self-sacrifice 0, capacity 1.0, orb 1.0, dislocation 1.0, acceleration 0, not upgraded. Tier 2 and up: consumption 0.2 x S; efficiency 0.85^S; sacrifice 0.1 x Sa; self-sacrifice 0.1 x Ss; capacity 1.1^B + 0.2 x A; dislocation 1.2^D; orb 1 + 0.02 x O; acceleration Ac. The tier is the layout tier, not the count. A faded rune is re-counted at its limit tier. Done: the multipliers match the spec numbers for a set of test layouts and the crate builds.

Size: ~120k tokens.
Covers: blood_altar_upgrades, runes
Read first: spec Rune effects (`common/block/BloodRune.java`), Upgrade multipliers (`TEAltar#checkAndSetAltar`, `AltarUpgradeComponent`)
Java: UpgradedAltars#getUpgrades, BloodRune#getRuneEffect, TEAltar#checkAndSetAltar
Files: mods/blood_magic/src/altar/upgrades.rs, mods/blood_magic/src/altar/mod.rs

## Comments

### 2026-12-28T19:14:39Z · @domain-builder

[domain-builder] partial: Upgrade rune counts, multipliers, LP/buffer capacity and capacity-shrink clamp in altar/upgrades.rs. Faded runes not implemented.
Files: mods/blood_magic/src/altar/upgrades.rs
Public API: upgrades(view: &dyn View, altar: Pos, tier: u8) -> Option<Upgrades> (None on an unloaded upgrade-slot cell); Upgrades (u32 counts: speed, efficiency, sacrifice, self_sacrifice, altar_capacity, dislocation, orb_capacity, better_capacity, acceleration) with multipliers(&self) -> Multipliers; Multipliers (f32: consumption, efficiency, sacrifice, self_sacrifice, capacity, dislocation, orb_capacity; u32 acceleration) with capacity_lp() -> i32 and buffer_capacity() -> i32; consts BASE_CAPACITY 10000, BASE_BUFFER 1000; fit(amount, limit) -> i32 = min. Formulas (TEAltar.java checkAndSetAltar lines 683-691, computed in f64 then stored as f32): consumption 0.2*S; efficiency 0.85^S (Java uses getSpeedUpgrades, not efficiency runes); sacrifice 0.1*Sa; self_sacrifice 0.1*Ss; capacity 1.1^B + 0.2*A (the 1.0* factor dropped, identity); dislocation 1.2^D; orb 1+0.02*O. capacity_lp = (10000f32 * capacity) as i32 (TEAltar.java line 690); buffer = (1000f32 * capacity) as i32 (line 691). Counts from UpgradedAltars#getUpgrades lines 147-196 and BloodRune#getRuneEffect 46-63 (effect 1..9 mapped to block ids: speed_rune, efficiency_rune, rune_of_sacrifice, rune_of_self_sacrifice, rune_of_augmented_capacity (altar capacity, effect 5), rune_of_dislocation (6), rune_of_the_orb (7), rune_of_superior_capacity (8 better capacity), rune_of_acceleration (9)). Choices: effect is by block id, not meta; blood_magic:blood_rune (meta 0 blank) and any other id count nothing; the layout tier, not the count, selects the slots (layout(tier) filtered to Need::UpgradeSlot, so the list is cumulative). Tier 1 has no slots, so zero counts give the bare values (consumption 0, efficiency 1, capacity 1, dislocation 1, orb 1, accel 0) with no special case. Capacity shrink: the Java clamps fluid to capacity and both buffers to bufferCapacity in the upgraded branch (TEAltar 693-703); fit() is that clamp, the caller applies it to the tank and both buffers after computing the new capacities. Java tier-1 branch (lines 653-663) never sets capacity or bufferCapacity and never clamps, so a stale capacity survives a drop to tier 1 in Java; this port gives 10000/1000 at tier 1 instead and clamps, which is the spec's base value. Deferred: faded runes (IFadedRune, getAltarTierLimit, UpgradedAltars line 159-160 recount at the limit tier). Not implemented because the faded rune block ids and their limits are not in the spec and IFadedRune implementers were not read. Obfuscated names relied on: world.func_147439_a (getBlock) and world.func_72805_g (getBlockMetadata) at UpgradedAltars 156-157, only inherited via the view; the meta is not read by this port. TEAltar.isUpgraded is not exposed: it is tier >= 2 with counts present. Tests: none written (per instruction). Checks: cargo clippy -j 4 --manifest-path mods/blood_magic/Cargo.toml -- -D warnings passes; rustfmt --check passes on upgrades.rs. Not run: cargo test, make contract-check (per instruction).

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:core-orb-items
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-soul-3', '@blood-magic-contracts', '@blood-magic-contracts-2']
closed: 2026-12-28
---

# blood_magic: Blood orbs: six LP orbs, right-click and fill rules

hooks/src/glue/orb.rs and registry.rs: weak_blood_orb 5000 (orbLevel 1), apprentice 25000 (2), magicians 150000 (3), master 1000000 (4), archmages 10000000 (5), transcendent 30000000 (6); max stack 1; damage is a durability counter and the orb holds no LP. Right-click: unbound orb binds to the player (a failed bind stops); an owned orb raises the owner's max orb to max(given, current) and adds 200 LP to the owner's network up to the orb's max, then costs the player 2 HP for 200 LP; an orb with an empty owner does nothing. Done: contract-check is clean for the six orb ids and their scenarios at their levels pass.

Size: ~150k tokens.
Covers: weak_blood_orb, apprentice_blood_orb, magicians_blood_orb, master_blood_orb, archmages_blood_orb, transcendent_blood_orb, orbs
Read first: spec Orb capacities (`ModItems#init` for the constructor argument, `EnergyBattery` base maxEssence), Orbs (orbLevel)
Java: EnergyBattery#func_77659_a
Files: mods/blood_magic/hooks/src/glue/orb.rs, mods/blood_magic/hooks/src/glue/registry.rs

## Comments

### 2026-12-28T20:06:27Z · @hook-engineer

[hook-engineer] partial: Six blood orb right clicks (bind, owner max orb, 200 LP to owner network, 2 HP to holder) written; altar fixed to use registry::tier_of and to key multipliers by dimension and position, with altar::stopped() added. Clippy blocked by other workers' files; check-mods and agent-gate not run.
Files: mods/blood_magic/hooks/src/glue/orb.rs, mods/blood_magic/hooks/src/glue/altar.rs
HOOKS: ItemPart::use_item (server) for each of the six blood_magic:*_blood_orb keys (registry::ORBS) -> orb::register -> Orb::use_item: unbound orb binds to holder via network::bind (failed bind stops); owner's max orb raised only when holder is the owner (Java SoulNetworkHandler/EnergyBattery condition), then owner's network gets 200 LP capped at orb_capacity(tier) via network::update; holder loses 2 HP unless creative; a result at or under 0.0005 HP goes through entity.hurt(minecraft:magic, 1000) so the engine runs the death path, otherwise set_health. The holder entity is resolved before LP is added, so no LP is added without the payment being attempted. Held stack written back with game.set_held after a fresh bind. altar.rs: ORBS and orb_tier removed, bound_orb uses registry::tier_of; MULTS is Vec<(dimension, pos, Multipliers)>; new pub fn stopped() clears it. CHECK: cargo clippy --manifest-path mods/blood_magic/hooks/Cargo.toml --all-targets -- -D warnings: FAILED only in ritual.rs:112 (break_block not a BlockPart member, another worker's file), so the crate does not finish lint checks; orb.rs and altar.rs report no errors. rustfmt --edition 2024 --check on orb.rs, altar.rs, registry.rs: pass. WIRING NEEDED: lib.rs (on server stop) must call glue::altar::stopped(); altar is a private mod, so the orchestrator needs a pub(crate) or re-export path. Not verified in game: contract scenarios (fills, holds LP) and the orb's sound and particles from EnergyBattery, which are not ported.

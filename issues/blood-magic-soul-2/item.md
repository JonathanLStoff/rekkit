---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:core-network
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-core']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Soul network: LP table, orb tiers, syphon, hurt, binding

src/network.rs: SoulNetwork keyed by the owner's UUID (name kept for tooltips): lp and max_orb, both saved. Tier caps: 1 = 5000, 2 = 25000, 3 = 150000, 4 = 1000000, 5 = 10000000, 6 = 30000000, any other tier 1. add_from_orb(cap): returns 0 when current >= cap, else new = min(cap, current + added) and returns the difference. syphon(dmg) is all or nothing. syphon_or_hurt(player, dmg) -> Payment {Paid, Hurt{amount}}: the player takes dmg minus what was syphoned; hurt cost is 1 HP for 0 < e < 100, else ceil(e / 100) HP, stopping at death; creative players take nothing. Owner binding: item data {owner uuid, name}; a bound item is not rebound; a cancelled bind leaves it unbound. One saved table per world. Done: the crate builds; the rules match the spec sections (features soul_network and orb_owner_binding have no contract id).

Size: ~150k tokens.
Covers: soul_network, orb_owner_binding
Read first: spec SOUL NETWORK (`api/soulNetwork/SoulNetworkHandler.java`, `api/soulNetwork/LifeEssenceNetwork.java`), Orb capacities (`ModItems#init` for the constructor argument, `EnergyBattery` base maxEssence)
Java: SoulNetworkHandler#addCurrentEssenceToMaximum, SoulNetworkHandler#syphonAndDamageFromNetwork, SoulNetworkHandler#hurtPlayer, SoulNetworkHandler#checkAndSetItemPlayer
Files: mods/blood_magic/src/network.rs

## Comments

### 2026-12-28T19:05:53Z · @domain-builder-pro

[domain-builder-pro] done: network.rs: SoulNetwork LP table per owner, orb tier capacities, add_from_orb, syphon, syphon_or_hurt with hurt_steps, Binding with bind_if_unbound and owns. clippy -D warnings clean, rustfmt clean.
Files: mods/blood_magic/src/network.rs
TEST: not run (ticket says no tests). CHECK: cargo clippy -j 4 --manifest-path mods/blood_magic/Cargo.toml -- -D warnings PASS. DEFERRED: none. CHOICES: set_max_orb stores the tier as given (setMaxOrbToMax body not read). add_from_orb and syphon create or read entries without a name; name set by see(). syphon_or_hurt returns Hurt amount in HP as f32 from hurt_steps(dmg) (int hurtPlayer formula, syphoned is 0 when short); caller applies 1 HP per step, stops at death, skips creative. Negative amounts refused (syphon false, add 0, syphon_or_hurt Paid). Bind: allowed=false (cancelled) leaves slot None. rustfmt run on network.rs only, not cargo fmt, to keep other files untouched.

## Resolution

### 2026-12-28T19:05:53Z · @conductor

network.rs: SoulNetwork LP table per owner, orb tier capacities, add_from_orb, syphon, syphon_or_hurt with hurt_steps, Binding with bind_if_unbound and owns. clippy -D warnings clean, rustfmt clean.

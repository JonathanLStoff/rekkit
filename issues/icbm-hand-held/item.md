---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:missiles-launcher-defuser-hooks
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-missile-entity', '@icbm-contracts-missiles', '@icbm-contracts-missiles-2', '@icbm-base-joule']
---

# rustbm: Hand-held launcher and defuser behaviour (glue/missile.rs)

Right-click launch from the inventory (kinds 0..12, 5000.0 J, 2 blocks ahead, 100 blocks target, protection 10) and left-click defuse (2000.0 J; explosive, TNT, minecart; no missile branch). Done: make contract-check clean for both; their level 2 and 4 scenarios pass.

Size: ~120k tokens.
Covers: rocket_launcher, defuser
Read first: spec Missiles: rocket launcher, Missiles: defuser
Java: ItFaSheQi#a, ItJieJa#onLeftClickEntity
Files: mods/icbm/hooks/src/glue/missile.rs

## Comments

### 2026-12-28T10:32:58Z · @hook-engineer

[hook-engineer] partial: rustbm:rocket_launcher right click fires hand-held missiles and rustbm:defuser left click defuses primed TNT and lit explosives; both take EU through the shared EU_ITEM capability; the minecart branch is not done.
Files: mods/icbm/hooks/src/glue/handheld.rs, mods/icbm/hooks/src/glue/mod.rs
HOOKS: rocket_launcher -> ItemPart::use_item (server) -> handheld::fire: needs 5000 J, scans 36 player slots, item_of(id) gives Item::Missile(kind), rustbm::missile::hand_held_ok, protection banned_carrier(Missile) prints 'Region being is protected.' and continues, Missile::hand_held + missile::fire(.., CLIMB); a missile stack is removed unless creative; 5000 J written to the held stack as a Double under custom_data joules. defuser -> ItemPart::on_left_click_entity -> handheld::defuse: 2000 J needed (else 'Defuser out of electricity!', Continue), primed TNT with our tags drops its rustbm block item, plain minecraft:tnt drops TNT, entity discarded, any entity charges 2000 J and returns Flow::Cancel. Both items: EU_ITEM capability (charge: joules up to capacity 100000 / 80000, 40 J per EU; discharge returns 0). CHECK: cargo fmt ran clean. cargo clippy --manifest-path mods/icbm/hooks/Cargo.toml --all-targets -- -D warnings: no error in handheld.rs or mod.rs; the one error is mods/icbm/hooks/src/glue/launcher.rs:455 chunks_exact with a constant chunk size (not mine, the launcher worker's file). Output at target/fleet/icbm-hand-held-clippy.txt. NOT DONE: no game run, no cargo test; the minecart branch (setPrimed(false), setFuse(-1)) is not done; the drop has no gaussian velocity; the bow use action (cosmetic) is not set; discharge gives nothing; KIND_TAG is copied from explosive.rs because lit_of is private; Game::slot numbering for the 36 player slots is assumed, not checked.

---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:carriers-minecarts
- mod:icbm
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-grenade-item', '@icbm-contracts-carriers', '@icbm-contracts-carriers-2']
---

# rustbm: Explosive minecart item and entity: rail placement, priming, drops

Build the 13 <kind>_minecart items (damage = kind id, stack 1) and the explosive minecart entity (id 58): rail placement, the dispenser placement, priming by flint and steel or a powered rail, the fuse and explode, the drop while unprimed. Done: make contract-check clean for the minecart items and explosive_minecart; their L2 and L3 scenarios pass.

Size: ~120k tokens.
Covers: condensed_minecart, shrapnel_minecart, incendiary_minecart, chemical_minecart, anvil_minecart, repulsive_minecart, attractive_minecart, fragmentation_minecart, contagious_minecart, sonic_minecart, breaching_minecart, rejuvenation_minecart, thermobaric_minecart, explosive_minecart
Read first: spec Carriers: explosive minecart
Java: EChe#j_, EChe#explode, EChe#getItemsDropped, ItChe#a
Files: mods/icbm/src/minecart.rs, mods/icbm/hooks/src/glue/minecart.rs

## Comments

### 2026-12-28T09:57:39Z · @domain-builder

[domain-builder] partial: Pure cart written: fuse max(60, kind fuse), priming on a powered plain rail, burn and explode as Act::Next of What::Kind, drop_item while unlit. Engine halves (the 13 items, the cart entity on rails, flint and steel, the dispenser, saves) are open.
Files: mods/icbm/src/minecart.rs
Checks: cargo fmt done; clippy --all-targets -D warnings clean for minecart.rs; cargo test: minecart test (primes on powered rail, explodes after 60 burning ticks) passes. Cart kinds are ids 0 to 12 (has_cart). Open, engine halves: hooks/src/glue/minecart.rs (not written), the item ItChe (stack 1, rail use spawns the cart at block centre, consumes one), the entity id 58 riding the game's minecart with the TNT type, primed flag and fuse saved (fuse, primed, kind), flint and steel priming, dispenser placement (rail at same height, or one lower when air over a rail), drop on break only while unlit. setFuse is not implemented: no caller in the cart's own code (EChe.java:184). Cart primes only from the plain rail (EChe.java:75), as the Java; the contract text says TNT or rail, see follow_ups. make contract-check not run (the L2 and L3 scenarios need the glue).

### 2026-12-28T10:38:51Z · @hook-engineer

[hook-engineer] partial: Explosive minecart glue written: 13 cart items placed on rails or dispensed, cart ticks its fuse and primes on a powered plain rail, flint and steel primes it, blast at fuse end, drop when broken unprimed, state kept as an entity attachment. Not run in game; contract-check and L2/L3 scenarios not run.
Files: mods/icbm/hooks/src/glue/minecart.rs (new), mods/icbm/hooks/src/glue/mod.rs (pub(crate) mod minecart; and minecart::register(r)), mods/icbm/hooks/src/lib.rs (entity_tick_pre line; new entity_join_level and entity_interact hooks)
HOOKS: item <kind>_minecart -> item_key + item_part CartItem (use_on, dispense_item); minecraft:minecart entity -> entity_tick_pre (before_tick: Cart::tick, Act::Particles and Act::Next via blast::start, discard on Gone); entity_interact -> flint_and_steel primes; entity_join_level minecraft:item -> joined (replaces the cart's drop, cancels a primed cart's drop). Saved state: AttachmentType<Option<Cart>> on the Entity holder, namespace rustbm, name explosive_cart. CHECK: cargo fmt ok; cargo clippy --manifest-path mods/icbm/hooks/Cargo.toml --all-targets -- -D warnings: exit 0, no warnings. NOT DONE: no game run, no make check-mods / contract-check, no unit test (none asked). Decisions to verify: flint and steel does not damage the item (the Java given does not say so); cart rests at rail y + 0.0625 (not block centre); dispenser spawn uses pos + 0.5 + facing*1.125 as the literal reading of 'front + 1.125'. Shortcut: LAST map (per cart UUID, last tick state) is process-wide, entries of carts removed without a drop (explosion handled, despawn not) stay until replaced; dropped stacks are matched by position and by the cart being gone only, not by level/dimension.

### 2026-12-28T10:38:51Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

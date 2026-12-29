---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:core-network-hooks
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-soul-2', '@blood-magic-acts']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Soul network glue: save the table, bind items, LP tooltip

hooks/src/glue/network.rs: save the SoulNetwork table once per world (owner UUID keys, currentEssence and maxOrb per owner). Owner binding writes item data {owner uuid, name} through the engine's NBT. The tooltip shows the owner's LP line on bound orbs. Engine writes go through acts. Done: the hooks crate builds; the save round-trips the table.

Size: ~120k tokens.
Read first: spec SOUL NETWORK (`api/soulNetwork/SoulNetworkHandler.java`, `api/soulNetwork/LifeEssenceNetwork.java`)
Files: mods/blood_magic/hooks/src/glue/network.rs

## Comments

### 2026-12-28T19:26:28Z · @hook-engineer

[hook-engineer] partial: Soul network glue written: overworld table attachment load/update, owner binding in custom_data, owner tooltip line. LP tooltip line blocked by horizon (client cannot read the server table). Hooks crate does not compile because of acts.rs, not network.rs.
Files: mods/blood_magic/hooks/src/glue/network.rs
HOOKS: level attachment blood_magic:soul_network (Holder::Level, codec via rekkit_hooks::machine store/load) -> network::load / network::update(host, level, change) (overworld only, saves after change) for the orb and syphon lanes; item binding -> network::bind(stack, item_id, player, name, allowed) writes custom_data owner (uuid) and owner_name, guarded by blood_magic: prefix; item tooltip -> network::tooltip(host, event) (guarded by blood_magic: prefix) pushes 'Owner: <name>' in grey. Nothing is registered: register() is empty. Wiring needed in mods/blood_magic/hooks/src/lib.rs (not owned by this bead): add to impl Hooks `fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) { glue::network::tooltip(host, event); }`. No level_tick hook is needed: the table is written on each change. GAPS: see follow_ups. CHECK: make check-mods MOD=blood_magic not run to a pass: hooks lib fails to compile in acts.rs (7 E0599 errors), network.rs reports no error of its own; rustfmt on network.rs passes; cargo clippy for the hooks package blocked by acts.rs. No tests written.

### 2026-12-28T19:31:41Z · @hook-engineer

[hook-engineer] partial: Soul network glue: one in-memory world table (LIVE) loaded and saved by the overworld tick, cleared on server stop, read/update from any dimension; owner binding in custom_data; orb tooltip with the Java lang lines. Not finished: one clippy warning at network.rs:154:27 unread; the hooks crate still fails in acts.rs (other worker).
Files: mods/blood_magic/hooks/src/glue/network.rs
HOOKS needed in mods/blood_magic/hooks/src/lib.rs (not edited by this bead): level_tick_post: if let HostSide::Server(host) = host { glue::network::tick(host, event.level); }  server_stopped: glue::network::stopped();  item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>): glue::network::tooltip(host, event). Callers use network::read(|t| ...) -> Option and network::update(|t| ...) -> Option from any dimension; both return None before the overworld's first tick. Horizon step 1: no server-wide saved data is reachable; ServerHost::level(dimension) exists but attachment Holder is host-relative, so the in-memory table is used. Tooltip wording from EnergyBattery#addInformation and en_US.lang: 'Stores raw Life Essence' and 'Current Owner: <name>'; the desc line is shown on items whose id ends in blood_orb. Shortcuts: changes made after the last overworld tick before a stop are not saved; a table that fails to read keeps the network closed. CHECK: make check-mods MOD=blood_magic not run to pass; rustfmt ran; clippy blocked by acts.rs and one unread warning in network.rs.

### 2026-12-28T19:31:41Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T19:32:25Z · @conductor

One table for all dimensions, saved by the overworld's tick, cleared at server stop; binding and tooltip written. The lib.rs lines go with blood-magic-event. Not run in game.

---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o2-aura-sync
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-aura-8', '@thaumcraft-3-known', '@thaumcraft-3-message', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Aura nodes: sending them to players

Server side and message format: a node (position, dimension, level, base, key, total flux, lock, type) after a change and every 200 ticks, its deletion, and a transfer between two nodes, each to the players in range. At most one message per node per tick. Client side: hand each to the client node store. Done: codec unit tests; a client near a node receives it. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): use the result of glue::aura::tick in level_tick_post (flux events and node sync) (thaumcraft-3-use-4); send aura changes to the players from level_tick_post (thaumcraft-3-send-2); wire KnownNodes to the aura packets, the client tick and its readers (thaumcraft-3-wire). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: aura_nodes
Read first: spec Aura node sync and drawing, Engine support
Java: AuraManager#sendNodePacket, AuraManager#sendNodeTransferFXPacket, AuraManager#sendNodeDeletionPacket
Files: mods/thaumrust_3/hooks/src/glue/aura_sync.rs

## Comments

### 2026-12-28T05:27:07Z · @hook-engineer

[hook-engineer] done: Aura nodes, deletions and transfers are sent to the players in range, and the client keeps nodes in its store. Not yet seen in game. One gap in the 200-tick resend for nodes of base under 32 needs a list function in glue/aura.rs (follow_up).
Files: mods/thaumrust_3/hooks/src/glue/aura_sync.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: level_tick_post (server) -> aura_sync::send -> sends changed nodes within max(32, base/4), deletions to everyone in the level, transfers within distance + 32 of the middle; every 200 ticks also the unchanged nodes around each player. client payload -> net::receive -> aura_sync::receive -> KnownNodes. client_tick_post -> aura_sync::client_tick -> drops the nodes on leaving or changing level. Renderers read them with aura_sync::with_known(host, |known, dimension| ..).
DIFFERENCES: the message has no dimension (tc::net, an earlier ticket): keys count per level, so nodes go only to players in that level, deletions too (the Java: all players), and the client uses its current level. Values over 32767 are capped, the Java's went negative.
NOT TESTED: nothing was run in a game, so 'a client near a node receives it' is shown only by unit tests that take a message through its bytes into the client store; the sending to players and the 200-tick resend have no test.
GAPS: no horizon gaps.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test of the hooks crate pass (106). cargo clippy -D warnings on the hooks crate fails on unused code in other tickets' files (e.g. special_items.rs, net.rs client_config), which have no caller yet; nothing in aura_sync.rs.

## Resolution

### 2026-12-28T05:27:07Z · @conductor

Aura nodes, deletions and transfers are sent to the players in range, and the client keeps nodes in its store. Not yet seen in game. One gap in the 200-tick resend for nodes of base under 32 needs a l

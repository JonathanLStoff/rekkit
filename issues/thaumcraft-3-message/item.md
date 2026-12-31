---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-net
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-config', '@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-research-20', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Message channel

One place for the mod's messages: an id and codec for each (src/net.rs, pure, refusing broken input), and the sending to one player or to those within a distance and the receiving on each side by the native_net_* hooks (glue). A ticket adds a message by adding its codec and a handler; say how at the top of the file. First message: the server config, sent at login; the client keeps it beside its own config and forgets it at disconnect. Drop the deferred carpet messages. Done: codec tests pass; the networking config scenario passes. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~110k tokens.
Covers: networking
Read first: spec Network messages, Engine support
Java: PacketHandler:712-745
Files: mods/thaumrust_3/src/net.rs, mods/thaumrust_3/hooks/src/glue/net.rs

## Comments

### 2026-12-28T05:24:25Z · @hook-engineer

[hook-engineer] done: Message channel written and wired: codecs for all ten server-to-client messages, sending to one player or within a distance, and the server config sent at login, used by the client and dropped at disconnect. Unit tests and checks pass; nothing was played in game.
Files: mods/thaumrust_3/src/net.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: register -> glue::net::register -> declares the payload channel thaumrust_3:message (server to client) and its receiver | player_logged_in -> glue::net::logged_in -> sends the server config to that player | client_player_logging_out -> glue::net::logged_out -> the client's own config counts again
GAPS: none in horizon
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate pass; 8 net unit tests pass; clippy clean for the domain crate. In the hooks crate clippy still warns that to_near and client_config are unused, until other tickets call them.

NOT RUN: the networking scenarios (step 8). Sending, receiving, login and disconnect are compiled but not seen working in game.

DIFFERENCES FROM THE TICKET: (1) Built on Horizon's typed payloads, as the engine reference says, not on native_net_*. (2) There is no client-to-server channel: the only two such messages of the original (30, 40) belong to the deferred carpet. A ticket that needs one must add play_to_server_typed in glue/net.rs. (3) Codecs exist for all messages in the contract, because its notes ask for their round trip; only the server config has a handler, the others are logged at debug level and ignored.

CHOICES: a player at exactly the range receives (the contract says 64 yes, 65 no), so to_near does not use ToClient::send_near, which excludes exactly the radius. A chance outside a signed byte is clamped; the original's writeByte cut it off (200 became -56). Limits of our own: a research key is at most 64 bytes, and one message holds at most 1024 keys. A broken message is logged and ignored.

ENGINE REFERENCE: three lines added to world.md, 'Learned by tickets': how to use glue::net, payload handler thread and send_near, client_player_logging_out.

## Resolution

### 2026-12-28T05:24:25Z · @conductor

Message channel written and wired: codecs for all ten server-to-client messages, sending to one player or within a distance, and the server config sent at login, used by the client and dropped at disc

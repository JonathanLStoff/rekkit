---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-net-effects
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-message', '@thaumcraft-3-messages', '@thaumcraft-3-messages-2', '@thaumcraft-3-particles', '@thaumcraft-3-particles-2', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Messages for effects: sparkle, bubbles, wisp zap

Block sparkle, block bubbles and wisp zap: a server function for each that sends to players within 64 blocks, and the client side calling the particle functions. The wand, axe and wisp tickets call them. Done: codec tests pass; the sparkle scenario passes. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/render.md` and `world.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): send and handle the other messages (bore dig, aura node/transfer/gone, wisp zap, sparkle, bubbles, research finished, all finished) (thaumcraft-3-send-3). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~80k tokens.
Covers: networking
Read first: spec Network messages, Particles
Java: PacketHandler:275-281, PacketHandler:307-321, PacketHandler:494-504
Files: mods/thaumrust_3/src/net.rs, mods/thaumrust_3/hooks/src/glue/net_effects.rs

## Comments

### 2026-12-28T06:10:19Z · @hook-engineer

[hook-engineer] done: Senders and client handlers for block sparkle, block bubbles and wisp zap are in glue/net_effects.rs. Sparkle and bubbles call the particle functions; a zap's end points are queued, as no bolt drawing exists yet. Not played in the game; nothing calls the senders yet.
Files: mods/thaumrust_3/hooks/src/glue/net_effects.rs, mods/thaumrust_3/hooks/src/glue/net.rs, planning/mods/thaumrust_3.engine/world.md
STATUS: done
HOOKS: payload thaumrust_3:message -> glue::net::receive -> net_effects::receive: sparkle -> particle_light::block_sparkle (count 5), bubbles -> particle_block::crucible_bubble on four sides, wisp zap -> both entities looked up, end points queued (at most 32) for net_effects::take_zaps. Server: block_sparkle(host, by, pos, colour), block_bubbles(host, by, pos, rgb), wisp_zap(host, source, target), to players within 64 blocks of `by` or the wisp, as PacketHandler:271,303,490 measure from the entity and not the block.
src/net.rs is unchanged: its codec and range tests already covered these messages.
Zap end: target's eyes - 0.7 (FXLightningBoltCommon:53). For the client's own player the original is probably 0.12 higher (from memory of 1.4.7, not checked).
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; 3 new unit tests and the 8 net tests pass. clippy has no error, but warns that block_sparkle, block_bubbles, wisp_zap, send and take_zaps are never used, until the callers below exist.
The sparkle scenarios were not run: they need the callers (step 8).

## Resolution

### 2026-12-28T06:10:19Z · @conductor

Senders and client handlers for block sparkle, block bubbles and wisp zap are in glue/net_effects.rs. Sparkle and bubbles call the particle functions; a zap's end points are queued, as no bolt drawing

---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a resting frost shard still swings into the floor: keep its rotation, and its place from the first tick

# thaumrust_3: a resting frost shard still swings into the floor: keep its rotation, and its place from the first tick

tc3-shard-rest draws a resting shard at the place it landed. Photographed again in the game (a photo every 3 ticks, shard
summoned with Motion [0,-0.3,0.6]; server's Rotation at rest is [0, -15..-24]), two things are left:

1. For the first 9 ticks or so after it lands it still sinks, then jumps back up: the attachment (`frost_shard_lying`) reaches the
   client only with the entity's next update. Until then the client's copy falls through the floor.
2. After that it goes down again, first fast and then slowly, and is under the floor 40 ticks after landing (it should show for 200, only 0.2
   blocks lower at the end). The place is held but not the rotation: `Crystals::submit` (`glue/entities/projectiles.rs`) turns by
   `entity.pitch` and `entity.yaw` of the client's copy, whose pitch goes to -90 as it falls; the crystals' middle is 0.2 to 0.4 blocks
   from the turning point, so they swing down into the floor.

In the original neither changes at rest (EntityFrostShard#j_:143-159: only ticksInGround counts).

To do: keep yaw and pitch of the landing with the place (the dart has `golem_dart_yaw` and `golem_dart_pitch` already: look whether its
own drawing at rest uses them) and turn by those at rest. For the first ticks: find a way for the client to know at once, e.g. the client's own tick or the
render state modifier sees that the copy's step went through a block with a collision shape (a `clip` from its last place
to this one, or from the last place above the floor), and holds that place and rotation until the attachment comes or the copy is
corrected; or have the landing sent at once if the engine lets a hook do that (a small packet of the mod's own to the
players who track it is fine: mods/thaumrust_3/src/net.rs). The same for the dart if it needs it.

The conductor photographs it again after the ticket.

Acceptance
- [ ] A resting shard is drawn with the yaw and pitch of its landing.
- [ ] It does not sink before the attachment has arrived.
- [ ] The dart has neither fault.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/entities, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/tests, mods/thaumrust_3/src/net.rs, mods/thaumrust_3/src/items

## Comments

### 2026-12-29T07:19:54Z · @hook-engineer

[hook-engineer] done: A resting frost shard keeps the yaw and pitch of its landing, and the client learns of a landing (shard or dart) at once by a message, with its own copy's collision as a stopgap. The checks pass; not yet seen in the game.
Files: mods/thaumrust_3/hooks/src/glue/entities/at_rest.rs, mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/darts.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/src/net.rs
HOOKS: entity_tick_pre -> projectiles::tick, darts::tick -> keep Rest {since, at, turn} in the synced attachment and send ThrownRests (id 113), or ThrownLoose (id 114) when the block changes, to players within 96 blocks. The shard's turn is worked out as the engine turns a thrown entity in its landing tick: a fifth of the way to the step's direction. client_tick_post -> at_rest::watch -> clips each copy's last step and holds it at the block it ran into (shard: only where it would settle; dart: any block; shards within 33 blocks of the viewer, darts within 64). register_entity_render_state_modifiers -> shows place, turn and light. register_entity_renderers -> both draw by them. The client goes by the message or its own guess for 20 ticks, then by the attachment. DART: it already drew at rest with its landing yaw and pitch, so it lacked only the first ticks. TO CHECK IN PHOTOS: (1) no sinking in the first 10 ticks; (2) the shard stays above the floor, about 0.2 lower at 200 ticks; (3) at the landing the drawing may jump to the resting place up to one tick early, as the last step is not interpolated; (4) a shard on glass: it breaks the glass and falls on. The attachments' saved keys changed, so shards or darts at rest in an old test world lose their resting look. The Java was not read again (java-show found no folder thaumrust_3); the ticket's reading of EntityFrostShard#j_ was used. GAPS: none. CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-29T07:19:54Z · @conductor

A resting frost shard keeps the yaw and pitch of its landing, and the client learns of a landing (shard or dart) at once by a message, with its own copy's collision as a stopgap. The checks pass; not

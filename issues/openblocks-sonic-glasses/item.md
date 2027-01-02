---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-sound-overlay
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-sonicglasses-code', '@openblocks-sonicglasses-content', '@openblocks-sonicglasses-contract', '@openblocks-sonicglasses-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Sonic glasses sound overlay

Record the sounds started while the helmet holds the glasses, draw their icons at their positions in first person, dim the world by sonicGlassesOpacity or the texture, remove dead events each tick. The icon table is read in pieces. Done: L3 and L4 scenarios for sound_events pass.

Size: ~120k tokens.
Covers: sound_events
Read first: spec sound_events
Java: SoundEventsManager#onSoundEvent, SoundEventsManager#isPlayerWearingGlasses, SoundEventsManager#tickUpdate, SoundEventsManager#dimWorld, SoundEventsManager#renderEvents, SoundIconRegistry#registerDefaults
Files: mods/openblocks/src/gadgets/sound_events.rs, mods/openblocks/hooks/src/gadgets/sound_events.rs

## Comments

### 2026-12-30T08:36:58Z · @domain-builder

[domain-builder] done: The worn glasses darken the first-person world and show an icon at each sound
Files: mods/openblocks/src/gadgets/sound_events.rs, mods/openblocks/hooks/src/gadgets/sound_events.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/content/assets/openblocks/shaders/pipeline/sprite.wgsl, mods/openblocks/content/assets/openblocks/shaders/pipeline/glasses_obsidian.wgsl, mods/openblocks/content/assets/openblocks/textures/item/glasses_obsidian.png, mods/openblocks/content/assets/openblocks/textures/item/sound_player.png, mods/openblocks/content/assets/openblocks/textures/item/sound_creeper.png, mods/openblocks/asset-map.json
STATUS done, with one approximation. Run g2b: six sounds show six icons at their places over the obsidian darkness, all gone later; flat darkness at opacity 0.5, none at 0: pass, photos looked at. the two photo scenarios of the contract (worn look, darkness) pass on the final build (run g2l). APPROXIMATION: the engine does not tell when a sound of the game ends, so each is taken to play one second (divided by its pitch) before its icon fades for 20 x pitch ticks as in the original; the icon of a long sound (a record) goes too early. The original's table has the sound names of 1.7.10; src/gadgets/sound_events.rs maps today's names to its rows, by my reading and with the egg colours of 1.7.10 from memory, not from a source in the project. "hurt" always gives the hurt icon, where the original knew only "hit". Two pictures are my own (16 x 16): the player's and the creeper's head, which the game no longer has as flat icons. At most 256 sounds at once (the original had no bound). FOR A PERSON: whether the icons fit the sounds in real play. cargo test (domain crate): 211 pass; clippy of the domain crate clean; clippy of the hooks crate names nothing in gadgets (one error stands in src/xp/xpdrain.rs:30, type_complexity, the xp agent's file).

## Resolution

### 2026-12-30T08:36:59Z · @conductor

The worn glasses darken the first-person world and show an icon at each sound

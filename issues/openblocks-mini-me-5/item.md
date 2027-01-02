---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:egg-mini-me-skin
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-mini-me-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: mini_me: skin, biped model, rename changes the owner

The mini me's look and owner rules. mini_me_skin.rs: the skin of the owner's profile on the client, the default skin when there is no owner or it is not loaded; the profile filled off the tick (resolve_name or the profile hook), the fallback profile for no owner (UUID d4d119aa-d410-488a-8734-0053577d4a1a); a name tag with a new name takes that player's profile as owner and sends the change to every client. mini_me_model.rs: the biped model with texture 64 by 32, scale 0.5, arms raised while ridden. hooks/src/egg/mini_me_skin.rs: the skin source (player_profile, client_player_skins for the Tab list) and the rename event (player_name_entity). A mob drawn with a chosen skin texture has no hook: report it as a gap, do not fake it. Done: the mini me wears its owner's skin, a rename changes it for every client, and the owner's skin never blocks the tick.

Size: ~120k tokens.
Covers: mini_me, mini_me_owner_skin
Read first: spec mini_me: skin and owner, Engine features
Java: EntityMiniMeRenderer:9-17, ModelMiniMe:7-22
Files: mods/openblocks/src/egg/mini_me_skin.rs, mods/openblocks/src/egg/mini_me_model.rs, mods/openblocks/hooks/src/egg/mini_me_skin.rs

## Comments

### 2026-12-31T03:15:24Z · @domain-builder

[domain-builder] partial: skin, body and name tag written; not yet proven in the game
Files: mods/openblocks/src/egg/mini_me_skin.rs, mods/openblocks/src/egg/mini_me_model.rs, mods/openblocks/hooks/src/egg/mini_me_skin.rs
Interim report: build 1 (native-050b304-33ff4df87b12) is made, run egg_u1 is still going, no result read yet. Nothing is claimed as passed.

## Resolution

### 2026-12-31T04:40:48Z · @conductor

In e6a6868c7. Compared with ModelMiniMe and the renderer; skins, name tag, ridden and walking passed in eg4, egg_u8; photos looked at. A second real player's skin is for a person.

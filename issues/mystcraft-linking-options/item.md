---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-linking
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-age-dimension', '@mystcraft-contracts-linking', '@mystcraft-contracts-b-16']
---

# mystcraft: Linking: options, permissions, teleport

Build the link options and flags, the per-player depart and enter permission lists saved in the world, and the teleport steps (mounts, players, other entities, collision lift, momentum). Done: levels 4 and 5 pass for the three features.

Size: ~200k tokens.
Covers: link_permissions, link_options_flags, link_teleport
Read first: spec Linking
Java: LinkOptions, LinkListenerPermissions#isLinkPermitted, LinkListenerPermissions#canPlayerEnterDimension, LinkListenerBasic#isLinkPermitted, LinkListenerBasic#handleMomentum, LinkController#teleportEntity, LinkController#getCollidingWorldGeometry
Files: mods/mystcraft/src/linking/options.rs, mods/mystcraft/src/linking/permissions.rs, mods/mystcraft/src/linking/teleport.rs

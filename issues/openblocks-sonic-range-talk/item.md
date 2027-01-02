---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
---

# openblocks: discuss how far the sonic glasses should reach

## Description

## Comments

### 2026-12-31T15:16:36Z · @conductor

Opened at the user's wish (2026-12-31): 'let's limit it to 256 blocks, while keeping an issue open for further discussion'. The user found a trial chamber 30 chunks away with them. The original has no limit of its own (SoundEventsManager#onSoundEvent takes every sound the game plays); in 1.7.10 most sounds reached the client only within about 16 blocks, louder ones farther (from memory). Today trial spawners and vaults hum on the client wherever chunks are loaded, so the glasses find them. For the talk: 256 blocks for all (now), the hearing range of each sound (the lead's suggestion), a setting, or none. Do not close without the user.

### 2026-12-31T16:14:58Z · @conductor

2026-12-31: the user: '64 blocks seems more reasonable'; the limit is now 64 instead of 256. For the talk: the user's find was made at a render distance of 47 chunks; the glasses show what the client plays, which is only in loaded chunks, so at 12 chunks nothing beyond about 192 blocks could show. Still open.

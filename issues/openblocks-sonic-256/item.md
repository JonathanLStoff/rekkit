---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: the sonic glasses show sounds up to 256 blocks away, no farther

## Description

## Comments

### 2026-12-31T16:14:57Z · @conductor

2026-12-31: the user changed the limit: '64 blocks seems more reasonable'. So 64 blocks, not 256 (the slug and title keep the old number).

### 2026-12-31T17:47:52Z · @domain-builder-pro

[domain-builder-pro] done: The sonic glasses show sounds that start up to 64 blocks away (the user changed 256 to 64).
Files: mods/openblocks/src/gadgets/sound_events.rs, mods/openblocks/hooks/src/gadgets/sound_events.rs, planning/mods/openblocks.contract/zz_glass.json
FARTHEST = 64.0 and is_near in the domain crate with a unit test (64 yes, 64.1 no, height counts). A sound that moves on keeps its icon. A sound the game marks as relative (without a place) is shown as before. The distance is taken from the camera of the last picture.
TRIAL: 60 blocks has an icon, 68 has none (glf1); on native-050b304-183ce08d5d0b the one at 68 has an icon (glold3).
OLDER: without a window all pass (glf6, 44 of 44 with imaginary). Drawn, two of sonicglasses failed in 3 runs on the new build (glf4, glf8, glf9): 'a sound before the eyes ...' and 'seen from outside ...'. In glf8 the changed pixels are all in the sea of that random world, and there is no icon in the photos. In a world with land (glold91) both pass on the same new build, and the first fails on the OLD build too in a world with a stream (49 pixels of 40 allowed). So it is the scenery, not this change; follow-up in openblocks-guide-glass.
LINE FOR openblocks.differences.md: Sonic glasses: a sound that starts more than 64 blocks from the eyes gets no icon. The original had no limit; today's game plays block sounds such as spawners and vaults wherever chunks are loaded.
make agent-gate MOD=openblocks: passed. 909 domain tests and the hooks crate's tests pass. Build: native-050b304-3828e3cd3744 (2 builds made).

### 2026-12-31T17:54:28Z · @conductor

Limit 64 blocks as the user decided; icon at 60, none at 68. Talk goes on in openblocks-sonic-range-talk. Commit bb9b513ff.

## Resolution

### 2026-12-31T17:47:52Z · @conductor

The sonic glasses show sounds that start up to 64 blocks away (the user changed 256 to 64).

---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: a client mod cannot ask whether a sound of the game still plays

play_sound gives an instance number, but sound_state answers only for sounds the mod started. The sonic glasses need it (SoundEventsManager.java:206-212, isSoundPlaying).

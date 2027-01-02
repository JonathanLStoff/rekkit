---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: /data get entity, /tag and /kill do not work on a declared entity that is not saved

general_row_record returns None for GeneralSavePolicy::NoSave, so data get says 'No entity was found'. /tag add reports the tag as added, but a selector with tag= does not find the entity (gl9). kill_target does nothing for Target::General while the command reports 'Killed Hang Glider' (read in the source, not played by itself).

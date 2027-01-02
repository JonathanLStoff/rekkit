---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- mod:gravrust_gun
- step:9
- story
blocked_by: ['@gravity-gun-8']
closed: 2026-12-29
closed_by: conductor
---

# gravrust_gun: 9 Package

## Description

## Comments

### 2026-12-28T22:42:13Z · @scribe

[scribe] partial: Wrote mods/gravrust_gun/README.md; the rest of the package step is still open.
Files: mods/gravrust_gun/README.md
STATUS: partial. FILES: mods/gravrust_gun/README.md. Written from the spec, with the ids, recipes and block tags compared with the content files. Nothing was built or played. Root README.md not touched, as instructed.

### 2026-12-29T07:24:00Z · @release-clerk

[release-clerk] done: gravrust_gun 0.1.19 validated and packaged (.hmod and target/package/gravrust_gun); nothing to commit; the README has four omissions and one dated reason.
Files: target/mods/gravrust_gun/horizon-mod/gravrust_gun.hmod, target/package/gravrust_gun
STATUS: done. VERSION: 0.1.19 (version-sync changed nothing). COMMIT: none made, the mod has no uncommitted work; last mod commit 8638874f. ARTIFACTS: target/mods/gravrust_gun/horizon-mod/gravrust_gun.hmod, 217871 bytes, sha256 c717235701d1fca213cf911d5fa6fde27c1d15fdfe550387e9dbd2bf3a21da32, content only; target/package/gravrust_gun, folder, 801434 bytes by du, content and code, its hooks sources match the worktree apart from line endings. No .hnmod: the code is in hooks/. check-mods COMPLETE=1 passed. Not compiled or played here. release_plan.py: hold, 13 original copied assets remaining. package-mod replaced the 02:08 package folder at 02:22:58 while scripts/qa/run_part.py was running; the old folder was 802216 bytes with another content hash, and what differed was not established. planning/mods/gravrust_gun.contract/dimension_and_logout.json has 54 uncommitted added lines (seen: item-clearing commands) that are not from this bead; left uncommitted.

### 2026-12-29T07:25:46Z · @scribe

[scribe] done: Updated mods/gravrust_gun/README.md: block_display, portals, settings warnings, tests, shadow reason. Root README.md already has one GravRust Gun row and was not changed.
Files: mods/gravrust_gun/README.md
STATUS: done. FILES: mods/gravrust_gun/README.md. Checked against the hooks source: block_display, settings warnings; portal behaviour only from code comments and travel.rs. The contract holds 316 scenarios (counted). That they were played live on 2026-12-29 is written on the conductor's word: no record of the run was found in the few places searched. Unlike the task text, a name that does not exist does not fall back to its default: it is kept and matches nothing (names_of_nothing in mods/gravrust_gun/src/settings.rs), and the README says so. Root README.md: the table sits between MOD-PROGRESS markers and has only name and status columns, no place for the original's name or version 0.1.19. The row reads Planning yes, Code Finished yes, Parity Tested no, Assets Created no, Done no; Parity Tested was left for the conductor. Nothing was built or played.

### 2026-12-29T07:25:46Z · @conductor

Report filed, status not changed to done: issuectl close gravity-gun-9: Error: validation: issue gravity-gun-9 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-29T07:24:01Z · @conductor

gravrust_gun 0.1.19 validated and packaged (.hmod and target/package/gravrust_gun); nothing to commit; the README has four omissions and one dated reason.

### 2026-12-29T08:06:26Z · @conductor

Packaged at 0.1.20: target/package/gravrust_gun (content and code) and gravrust_gun.hmod (content only). README and board up to date. Not pushed, not merged into main (left to the user). release_plan.py holds a full release: 13 copied original assets remain.

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._

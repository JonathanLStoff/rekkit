---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: high
epic: soul-shards-9
labels:
- ticket
- step:9
- mod:oxidized_shards
- role:release-clerk
closed: 2026-12-29
---

# oxidized_shards: make the packages

Package oxidized_shards at the version it already has. All of the mod's code, content, planning and tooling is committed on feat/soul_shards, so expect no version change.

1. `make version-sync` (should change nothing), then `make check-mods MOD=oxidized_shards COMPLETE=1`.
2. `make pack-mods MOD=oxidized_shards`. On this PC a build needs, per command: CMAKE pointing at cmake.exe in, and PATH containing, `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin`. Builds of every mod take turns: `[lock] waiting` is normal. Run it in the background if it may take more than 2 minutes.
3. Report the .hmod and .hnmod paths and sizes. If one is not made, say which and quote the error; do not work around it.

Commit only if version-sync or packaging changed a tracked file of this mod. Do NOT commit issues/ or planning/fleet-board.md: the conductor does that last. The creative tab file keeps its old name for now (a person must approve the rename): leave it. No push, no release, no signing, no merge.

Done when: both packages exist for the current version, or the report says exactly why one does not.

## Comments

### 2026-12-29T06:05:24Z · @release-clerk

[release-clerk] partial: oxidized_shards 0.1.18: the .hmod was built (33,881 bytes); no .hnmod was made, and pack-mods exited 0 with no error saying why.
STATUS: blocked on the .hnmod
VERSION: 0.1.18 (version-sync changed nothing)
COMMIT: none made; no tracked change in mods/oxidized_shards or crates/rekkit_core. Latest commit touching the mod: 1b08a2f6ee9c52ce5c07b00ac98acba57efe2bcb fix(oxidized_shards): the soul shard's tooltip lines are visible
ARTIFACTS: D:/Programming/rekkit/.claude/worktrees/soul-shards-7c1345/target/mods/oxidized_shards/horizon-mod/oxidized_shards.hmod, 33881 bytes, sha256 956bbf57ac8252cfdfa5f19293199f4a26a23b6aafc1561a1d50cdf802290935. No .hnmod: the .hmod is the only file in that folder.

CHECKS: `make version-sync`: 'Versions in step'. `make check-mods MOD=oxidized_shards COMPLETE=1`: [OK] Validated oxidized_shards v0.1.18 (content files: 92, native sources: 11, hooks API: mod_api). `make pack-mods MOD=oxidized_shards`: the same [OK] line, then only '-> Built ...oxidized_shards.hmod'; exit 0, no warning or error, no cargo output.

NOT AS THE TICKET ASKED: pack-mods ran WITHOUT the CMAKE and PATH settings. The command with them was refused ('This command requires approval') and nobody could approve it in this session, so I ran the plain command. I do not know whether that is why the .hnmod is missing: nothing in the output mentions CMake or a native build. The cause is unknown; the hook refused a search of scripts/pack_mod.py, and I did not read it another way.

RELEASE PLAN: `release_plan.py --mod oxidized_shards` says: hold oxidized_shards 0.1.18: 15 original copied asset(s) remaining (run `make assets-inf MOD=oxidized_shards`). So it names neither a pre-release nor a release. rekkit-release.json has human_approved: false.

## Resolution

### 2026-12-29T06:11:34Z · @issuectl

v0.1.18: oxidized_shards.hmod (33,881 bytes, content only) and target/package/oxidized_shards (content and code, the one the game is built from). No .hnmod for this kind of mod.

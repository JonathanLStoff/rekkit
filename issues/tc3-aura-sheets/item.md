---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:5
- mod:thaumrust_3
- role:asset-smith
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: aura sheets in the block atlas, the gore sound

- The aura node layers are drawn from the block atlas, but their sheets lie only in textures/particle: make aura_1, aura_2, aura_3, pure, chaos and aura_lock .png in mods/thaumrust_3/content/assets/thaumrust_3/textures/block/ too. Do it through asset-map.json (a second entry with the "out" path in block/) and the slicing command, so nothing has to be moved or deleted.
- flux_goo's step sound in the original is CustomStepSound 'thaumcraft.gore' (BlockFluxGoo:21, CustomStepSound:8-14): look for gore*.ogg in the original archive's sounds (the extract-jar-assets skill). If it is there, add it as the sound event thaumrust_3:gore with its files in sounds.json; if it is not, say so in the report.
Done: the six files exist, `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T18:16:54Z · @asset-smith

[asset-smith] done: The six aura node sheets are now in textures/block too (check-mods passes). The original ships no gore sound, so no sound event was added.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/aura_1.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/aura_2.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/aura_3.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/pure.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/chaos.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/aura_lock.png
TEXTURES: 6 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: thaumcraft.gore (no source file). GENERATED: none.
Sheets: six second entries under copies in asset-map.json; the files were copied with cp from assets/extracted (I found no slicing command in make help or the asset-map skill section). Each has the same sha256 as its particle/ twin; the particle/ files are untouched. Not seen in game.
Gore: BlockFluxGoo:21 does ask for CustomStepSound("gore"), i.e. thaumcraft.gore, but a fresh extraction of all audio (ogg, wav, mp3) from assets/direwolf20/mods/Thaumcraft.zip gives 53 files, none named gore, and that line is the only occurrence of 'gore' in the decompiled Java. So the original names a sound it does not ship; its steps on flux goo should be silent (inferred from the files, not heard in game). sounds.json is unchanged. The Agrarian Skies 4.2.3.5 jar was not checked: listing it needed an approval.
Checks: `make check-mods MOD=thaumrust_3` passes. The two commands the brief lists before reporting both FAIL, on items this ticket did not touch: contract-check OWNER=asset-smith has 7 problems (magic_mirror x6, notes_parchment x1); check-mods COMPLETE=1 has 2 (creative tab). See follow_ups.
Leftover: assets/extracted/thaumrust_3/recheck_sounds (gitignored, 53 duplicate sounds) can be deleted.

## Resolution

### 2026-12-28T18:16:55Z · @conductor

The six aura node sheets are now in textures/block too (check-mods passes). The original ships no gore sound, so no sound event was added.

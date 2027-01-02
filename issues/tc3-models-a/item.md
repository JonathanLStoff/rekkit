---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:asset-smith
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: models and sprites of the magic mirror

You may edit the magic mirror's textures, models, blockstate, block and item file and its lang keys. Do these:
- magic_mirror: plain sprite 112 texture, with 113/114 as separate overlays (magic-mirror-plain)
- magic_mirror: placed linked mirror needs sprite 114 over the moving portal field (magic-mirror-placed)
- magic_mirror: lang keys for the link tooltip and the already-linked message (magic-mirror-lang)
- magic_mirror: item rarity uncommon (magic-mirror-item)
- magic_mirror: jar step sound (magic-mirror-jar)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: contract-check lists nothing for magic_mirror; check-mods passes.

## Comments

### 2026-12-28T18:47:56Z · @asset-smith

[asset-smith] partial: Magic mirror: item rarity uncommon added. Textures, overlays and models were already in place, and lang needs no keys. The jar step sound is not done (needs one line of native code), and check-mods COMPLETE=1 still fails on 111 contract problems, none naming magic_mirror.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/block/magic_mirror.json
STATUS: partial. TEXTURES: 0 new. SOUNDS: 0 new. UNMAPPED: none for the mirror. GENERATED: none.
- plain: already done. magic_mirror.png is mapped to sprite 112 alone, 113/114/115 are separate textures (mirror_glass, mirror_sheen, mirror_glass_linked); contract-check OWNER=asset-smith is clean.
- placed: already done. render_starfield.rs has mirror_sheen (114) and mirror_glass (113) pipelines for linked and unlinked mirrors; read in the source, not seen in game.
- lang: nothing to add. The tooltip and the already-linked message are Text::literal strings in src/magic_mirror/mod.rs, so keys would be unused.
- item: added components minecraft:rarity uncommon to the block JSON, which patches the block's own item. The files validate; not seen in game.
- jar: NOT done. Block JSON can only name a vanilla block's sounds, and magic_mirror.rs register() does not attach step_sound::JAR as brain_jar.rs and warded_jar.rs do. That is hooks code, outside this role's paths.
- check-mods MOD=thaumrust_3 COMPLETE=1 exits 1: 111 contract problems (74 test-smith, 37 content-author), the same count before and after the edit. No line of the verbose contract-check names a mirror.
- The five magic-mirror-* issues are already closed as fixed/done; magic-mirror-jar is not fixed.

### 2026-12-28T18:47:56Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T18:48:54Z · @conductor

Models, textures and rarity are done; the step sound is tc3-mirror-sound; the other contract problems belong to step 4.

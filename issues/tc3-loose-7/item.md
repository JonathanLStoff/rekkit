---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
labels:
- step:5
- mod:thaumrust_3
- role:asset-smith
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: creative entries, unused slices, mirror, parchment and nitor pictures

Small loose ends (content and assets):
- mods/thaumrust_3/content: essentia_phial and wisp_essence are in no creative tab: list them once per aspect if the original does (ItemEssence / ItemWispEssence getSubItems), as the tab's {id, components} entries; `make check-mods MOD=thaumrust_3 COMPLETE=1` then passes.
- asset-map.json: drop the unused greatwood/silverwood log and leaf slices and obsidian_tile.png (only the _all/_side/_top files are used), so slicing again does not bring them back.
- magic_mirror.png shows the frame with glass, the contract says sprite 112 of ss_core.png (the empty frame): read BlockMirror/its renderer and put right whichever is wrong.
- notes_parchment and parchment screens are the same picture: draw each from its own slots in art/gui.json, as the original screens differ.
- block/nitor_all.png is ss_core.png#161, a magenta placeholder used as the particle: give the particle the sprite the original shows when a nitor breaks.
Done: `make check-mods MOD=thaumrust_3 COMPLETE=1` passes and the lines above are true.

## Comments

### 2026-12-28T18:31:03Z · @asset-smith

[asset-smith] partial: Mirror, parchment and unused slices put right (contract-check OWNER=asset-smith passes, 7 problems before); check-mods COMPLETE=1 still fails on essentia_phial and wisp_essence although the tab already lists both for all 48 aspects: it seems not to count {id, components} entries.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/mirror_glass_linked.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror_linked.png (removed), mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_tile.png (removed), mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/notes_parchment.png (removed), mods/thaumrust_3/content/assets/thaumrust_3/models/block/magic_mirror_linked.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror_linked.json
STATUS: partial. TEXTURES: 2 block changed or added, 0 item, 0 gui; 3 removed. SOUNDS: 0. UNMAPPED: none found. GENERATED: none.

CREATIVE TAB: no change made. The tab already had 48 entries each for essentia_phial and wisp_essence, {aspect: <key>} in custom_data, in EnumTag's order without UNKNOWN, as ItemEssence and ItemWispEssence list them; they equal the cases of items/<id>.json. The empty phial is glass_phial, listed just before. check-mods COMPLETE=1 still reports both as 'not in any creative tab'. They are the only two ids in the tab that appear only with components; the three golems that also have a bare entry pass. That is why I think the check misses such entries; I did not read the script. I did not add a bare entry to quiet it: that would show a phial and an essence with no aspect, which the original does not list.

SLICES: greatwood_log, silverwood_log, greatwood_leaves, silverwood_leaves and obsidian_tile (without suffix) dropped from asset-map.json; no model uses them.

MIRROR: the contract was right. TileMirrorRenderer draws sprite 112 as the pane and 113 or 114 as a separate quad over it, and render_starfield.rs already draws that glass, so the texture had it twice. Both block models now show the plain frame. The item is two layers as in BlockMirrorItem: 112 with 113, or with 115 when linked. Not looked at in game.

PARCHMENT: the ticket's premise does not hold. The original has one parchment.png for both the research table popup (GuiResearchTable:117) and the held notes (HandheldItemRenderer:149), and both of our screens already use gui/parchment. notes_parchment.png was an unused copy, so it is removed and nothing is drawn in art/gui.json.

NITOR: left as it is. BlockNitor#a(int) returns 161 for every side and the class overrides no break effect, and the contract names 161. So the magenta sprite is the block's own in the original; that the 1.4.7 break particles use it is from my knowledge of Minecraft, not checked in its source. Another sprite would be a deliberate departure and a person's choice. asset-map.json has a note saying so.

CHECKS: contract-check OWNER=asset-smith passes; check-mods passes; check-mods COMPLETE=1 fails on the two lines above. contract-check without OWNER reports 111 problems for other roles; none of its lines names the mirror, nitor or parchment.

### 2026-12-28T18:32:07Z · @asset-smith

[asset-smith] partial: Mirror, parchment and unused slices are put right and contract-check OWNER=asset-smith passes; check-mods COMPLETE=1 still fails on essentia_phial and wisp_essence although the tab lists both 48 times. The remaining fix looks to be in scripts/pack_mod.py, which asset-smith does not own.
Files: mods/thaumrust_3/asset-map.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/mirror_glass_linked.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/magic_mirror_linked.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/obsidian_tile.png, mods/thaumrust_3/content/assets/thaumrust_3/textures/gui/notes_parchment.png, mods/thaumrust_3/content/assets/thaumrust_3/models/block/magic_mirror_linked.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror.json, mods/thaumrust_3/content/assets/thaumrust_3/models/item/magic_mirror_linked.json
STATUS: partial. TEXTURES: 2 block changed or added, 0 item, 0 gui; 3 removed (magic_mirror_linked, obsidian_tile, notes_parchment). SOUNDS: 0. UNMAPPED: none found. GENERATED: none.

This run changed no asset: it re-ran both checks and confirmed the tab entries and the asset-map slices. The changes and the readings of the Java below are from the earlier run of this bead.

CREATIVE TAB: no change. The tab has 48 {id, components} entries for each item, one per aspect. check-mods COMPLETE=1 reports both as 'not in any creative tab of the mod' (message at scripts/pack_mod.py:662). Likely cause, inferred: the check does not count ids listed only with components. The hooks refuse reading that script, so this is not confirmed. No bare entry was added to quiet it: it would show a phial and an essence with no aspect, which the original does not list.

SLICES: the suffixless greatwood/silverwood log and leaves and obsidian_tile are gone from asset-map.json and the textures folder.

MIRROR: the contract was right (112, the empty frame); the renderer draws the glass over it. Not looked at in game.

PARCHMENT: the ticket's premise does not hold: the original uses one parchment.png for both GuiResearchTable and HandheldItemRenderer. The unused copy was removed and nothing drawn.

NITOR: not changed. BlockNitor returns 161 for every side and overrides no break effect, and the contract names 161. That 1.4.7 break particles use it is from general knowledge of Minecraft, not checked in its source. Another sprite would be a person's choice.

CHECKS (this run): contract-check OWNER=asset-smith passes; check-mods COMPLETE=1 fails on the two tab lines only.

### 2026-12-28T18:32:07Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T18:33:48Z · @conductor

Done; the check counts {id, components} entries now. The nitor keeps sprite 161: the original's block returns it for every side.

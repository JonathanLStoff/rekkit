# Thaumcraft 4.2.3.5 - behaviour spec, part A (aspects, scanning, research machinery)

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Clean-room: behaviour in our own words. The full base item/entity table is in `planning/mods/thaumcraft_4.partA2.md`. Obfuscated field names are noted as unverified.

## 1. Aspects (api/aspects/Aspect.java)

Each aspect has a tag (internal id), a shown name (tag with first letter capitalised), a localisation key `tc.aspect.<tag>`, an RGB colour (stored as 0xRRGGBB int), a list of two component aspects (or none for primal), an icon at `thaumcraft:textures/aspects/<tag lowercase>.png`, and a blend mode integer (1 for most; 771 for entropy, void, and the two aspects built on them; the meaning of 771 is unverified). Duplicate tags throw at registration. Aspects with exactly two components are compound; all others (including ones with no components) are primal.

Primal (6 in the core set, plus the two extras below):

| tag | shown | colour hex | blend | components |
|---|---|---|---|---|
| aer | Aer | FFFF7E | 1 | primal |
| terra | Terra | 56C000 | 1 | primal |
| ignis | Ignis | FF5A01 | 1 | primal |
| aqua | Aqua | 3CD4FC | 1 | primal |
| ordo | Ordo | D5D4EC | 1 | primal |
| perditio | Perditio | 404040 | 771 | primal |

Compound (tag, shown, hex, blend, components):

| tag | shown | hex | blend | components |
|---|---|---|---|---|
| vacuos | Vacuos | 888888 | 771 | aer, perditio |
| lux | Lux | FFF663 | 1 | aer, ignis |
| tempestas | Tempestas | FFFFFF | 1 | aer, aqua |
| motus | Motus | CDCCF4 | 1 | aer, ordo |
| gelum | Gelum | E1FFFF | 1 | ignis, perditio |
| vitreus | Vitreus | 80FFFF | 1 | terra, ordo |
| victus | Victus | DE0005 | 1 | aqua, terra |
| venenum | Venenum | 89F000 | 1 | aqua, perditio |
| potentia | Potentia | C0FFFF | 1 | ordo, ignis |
| permutatio | Permutatio | 578357 | 1 | perditio, ordo |
| metallum | Metallum | B5B5CD | 1 | terra, vitreus |
| mortuus | Mortuus | 887788 | 1 | victus, perditio |
| volatus | Volatus | E7E7D7 | 1 | aer, motus |
| tenebrae | Tenebrae | 222222 | 1 | vacuos, lux |
| spiritus | Spiritus | EBEBFB | 1 | victus, mortuus |
| sano | Sano | FF2F34 | 1 | victus, ordo |
| iter | Iter | E0585B | 1 | motus, terra |
| alienis | Alienis | 805080 | 1 | vacuos, tenebrae |
| praecantatio | Praecantatio | 9700C0 | 1 | vacuos, potentia |
| auram | Auram | FFC0FF | 1 | praecantatio, aer |
| vitium | Vitium | 800080 | 1 | praecantatio, perditio |
| limus | Limus | 01F800 | 1 | victus, aqua |
| herba | Herba | 01AC00 | 1 | victus, terra |
| arbor | Arbor | 876531 | 1 | aer, herba |
| bestia | Bestia | 9F6409 | 1 | motus, victus |
| corpus | Corpus | EE478D | 1 | mortuus, bestia |
| exanimis | Exanimis | 3A4000 | 1 | motus, mortuus |
| cognitio | Cognitio | FFC2B3 | 1 | ignis, spiritus |
| sensus | Sensus | 0FD9FF | 1 | aer, spiritus |
| humanus | Humanus | FFD7C0 | 1 | bestia, cognitio |
| messis | Messis | E1B371 | 1 | herba, humanus |
| perfodio | Perfodio | DCD2D8 | 1 | humanus, terra |
| instrumentum | Instrumentum | 4040EE | 1 | humanus, ordo |
| meto | Meto | EEAD82 | 1 | messis, instrumentum |
| telum | Telum | C05050 | 1 | instrumentum, ignis |
| tutamen | Tutamen | 00C0C0 | 1 | instrumentum, terra |
| fames | Fames | 9A0305 | 1 | victus, vacuos |
| lucrum | Lucrum | E6BE44 | 1 | humanus, fames |
| fabrico | Fabrico | 809D80 | 1 | humanus, instrumentum |
| pannus | Pannus | EAEAC2 | 1 | instrumentum, bestia |
| machina | Machina | 8080A0 | 1 | motus, instrumentum |
| vinculum | Vinculum | 9A8080 | 1 | motus, perditio |

Note: the source registers 6 primal + 42 compound = 48 aspects (Aspect.java lines 17-64). Metal/crystal/etc. are compounds. Every compound's components are primal or earlier compound, so a list built in source order resolves.

## 2. Finding an item's aspects (common/lib/crafting/ThaumcraftCraftingManager.java)

Order for an item stack (getObjectTags, lines 224-332):
1. Look up the registered list for (item, meta). If none, look for a registered meta range (int[]) containing the meta. If none, look for the wildcard entry (meta 32767). If still none and the meta is the wildcard, try metas 0..15 in order and use the first hit.
2. If still none, generate from recipes (generateTags, see below).
3. Wand (casting wand): add magic = (rod craft cost + cap craft cost)/2 and tool = (rod + cap)/3.
4. Potion item: add water 1; if the potion is a splash variant add entropy 2; then per effect add magic (amplifier+1)*2, and per effect type a fixed aspect at (amplifier+1)*3 (darkness, eldritch, weapon, trap, tool, senses, flight, motion, poison, death, heal, air, fire+armor at amplifier+1 and fire at *2). The effect-to-aspect mapping is in the source; the exact pairing per potion id is in the source and was not transcribed here (unverified for the full list).
5. The result is capped per aspect at 64 (capAspects).

Bonus tags (getBonusTags, lines 348-486): tools and armour get extra aspects derived from material and enchantments. Not transcribed in this pass (unverified; read it when the port needs tool/armour aspect totals).

Recipe fallback (generateTags, 492-515; generateTagsFromCrucibleRecipes, generateTagsFromArcaneRecipes, generateTagsFromInfusionRecipes, generateTagsFromCraftingRecipes, getAspectsFromIngredients, generateTagsFromRecipes at 905-920): when an item has no registered list, its aspects are the sum of its ingredients' aspects, taken from its crafting recipes, crucible recipes, arcane recipes and infusion recipes, with a history list to stop cycles. The exact averaging/division by output count was in lines 846-903 and was not transcribed (unverified).

## 3. Scanning (common/lib/research/ScanManager.java)

Targets: an item or block (scan type 1), a dropped item entity (type 2), another living entity (type 2, not an item), and a node/phenomenon (type 3, phenomena string starting with "NODE").
- Item scan: uses the grouped-tag redirection (a grouped id is replaced by its first meta), then the registered list, then the bonus list. If the list is empty and the id is positive, the lookup is repeated.
- Entity: aspects come from a per-entity table (generateEntityAspects, lines 193-250; the table is in ConfigAspects, see partA2 entity tags).
- Node: aspects from the node's aura type (generateNodeAspects, lines 252-292; not transcribed).

Validity (validScan, 504-535): a scan is valid only if the list is non-empty and every non-primal aspect in it has its parent aspects already discovered by the player. If invalid on the client, a message names the first missing parent. An empty list is invalid with an "unknown object" message.

Completion (completeScan, 388-472): on success, the scanned object (item, entity or phenomenon) is recorded in research under a prefix (`#` for thaumometer scans, `@` for other). For each aspect in the list whose parents the player has discovered, points are added to the player's aspect pool:
- Thaumometer scans give 0 base points (amt = 0), then +1 for the `#` prefix; other scans give the list amount, +1 for `#`.
- checkAndSyncAspectKnowledge (474-502): if the aspect was not discovered yet, +2 points and the discovery is sent to the client. If the pool is at or above the aspect total cap (Config.aspectTotalCap), amount = floor(sqrt(amount)). If the pool is at or above 1.25 times the cap and amount > 1, amount = 1. The pool gains amount; if it changed, sync; the research manager is told the new pool value.
- A clue item or entity is created with the gained aspects (ResearchManager.createClue) when there is one.

Saved data: per-player PlayerKnowledge (common/lib/research/PlayerKnowledge.java): discovered aspects, aspect pools (per aspect count), discovered parents, completed research keys, and warp state (see section 5). Not transcribed in full (unverified field layout).

## 4. Research notes (common/lib/research/ResearchManager.java, ResearchNoteData.java, client GuiResearchTable)

Not transcribed in this pass (time limit). Known from the outline: the research table GUI (GuiResearchTable) draws a hex grid with HEX_SIZE 9, tracks the selected aspects (select1, select2), a drag aspect, the current note (ResearchNoteData), a lines map of hex links, and a checked/highlight list. The hex utilities are HexUtils.Hex. Grid size by complexity, start-hex placement, link rule, blanks, paper/ink cost, table bonuses, combining, copying and failure are UNVERIFIED and need reading of ResearchNoteData and ResearchManager.

## 5. Research entries, unlocking and warp

Not transcribed in this pass (time limit): research entry properties (hidden, lost, concealed, round, stub, secondary, auto unlock, virtual, special), parents and siblings, the unlock flow, warp gain, temporary and permanent warp storage, and the WarpEvents thresholds and chances (WarpEvents.checkWarpEvent at common/lib/WarpEvents.java:39-226; spawnMist, grantResearch, spawnGuardian, suddenlySpiders, checkDeathGaze, getWarpFromGear). All UNVERIFIED for this part.

## Oddities and bugs

- Duplicate `order` key in the lead nugget registration and duplicate `earth` in some stone-type lists: the source uses add, so the sum is taken. Port must keep sum semantics, or record the choice.
- Some ConfigAspects lists are copies of another stack's list with one add/remove (complex tags). They depend on order of registration.
- Skeleton, Pech and Creeper are registered twice under the same name with different NBT; the port must key entity tags by name plus NBT variant, not name alone.
- Thaumcraft.Wisp is registered in a loop over all aspects with the aspect as its NBT type.
- The thaumcraft tooltip/shown name is WordUtils.capitalizeFully(tag). The localised name comes from a lang key; the port should use the lang key, not the tag.

## Unclear (not confirmed in this pass)

- Blend value 771 meaning (unverified).
- Bonus tags for tools and armour (ThaumcraftCraftingManager 348-486).
- Recipe-derived aspect averaging (846-903).
- All research note minigame rules and PlayerKnowledge layout.
- WarpEvents thresholds and chances.

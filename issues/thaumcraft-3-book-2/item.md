---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:o3-book-texts
- mod:thaumrust_3
- role:asset-smith
- step:3
- ticket
blocked_by: ['@thaumcraft-3-book', '@thaumcraft-3-research-18', '@thaumcraft-3-research-19']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Book pages: the original's texts

Convert thaumcraft/resources/research.xml (in assets/direwolf20/mods/Thaumcraft.zip, 75 kB, 85 projects, 213 pages) with a one-off script kept outside the repository: names, popup, long and page texts to lang keys, the pages to pages.json. Do not retype or shorten a text. Leave out the Flying Carpet's project and any for the Rod of the Nine Hells (deferred). Done: a count in the report of projects and pages by kind, and the L1 scenario of research_book passes. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: research_book
Read first: spec Research texts and pages
Files: mods/thaumrust_3/content/assets/thaumrust_3/research_book/pages.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json

## Comments

### 2026-12-28T04:41:25Z · @asset-smith

[asset-smith] done: All 85 projects and 213 pages of research.xml converted by script to pages.json and 348 lang keys; the unit test against the contract passes. The L1 scenario has not been played (step 8).
Files: mods/thaumrust_3/content/assets/thaumrust_3/research_book/pages.json, mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json
TEXTURES: 0 block, 0 item, 0 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: none.
Projects: 85. Pages: 213 = text 113, infusioncrafting 51, crafting 16, arcanecrafting 15, crucible 11, compoundcrafting 7. Lang keys added: 348 = 85 name, 85 popup, 65 long, 113 page texts; the other 20 projects have no long text, so no .long key.
Left out: nothing. The ticket excludes the Flying Carpet and the Rod of the Nine Hells, but research.xml has no project for either (no text contains 'carpet', 'nine hells' or 'hellrod'), and the contract lists the same 85.
Only change to a text: trailing whitespace trimmed from the long texts of ELEMENTALHOE (a space) and GOGGLES (a newline), because the contract counts them trimmed; the original's loader (ResearchItem, getTextContent) does not trim. Names, popups and page texts are untouched, including line breaks and trailing newlines.
For whoever draws the text: restable.page.4 and goggles.page.0 contain a literal '%', so they must not go through a format/translate-with-arguments call. I did not check how the book screen reads them.
Checks: cargo test research::book 10 passed (the_ports_pages_are_the_originals now really compares); contract-check OWNER=asset-smith clean; check-mods COMPLETE=1 FAILS on 30 assets, none in this ticket's files (see follow_ups). Clippy not run: no Rust changed.
Scenario L1 'every entry of the original can be learnt' not run: for step 8.
The one-off script is outside the repository (user temp folder, tc_book/convert.py).

## Resolution

### 2026-12-28T04:41:25Z · @conductor

All 85 projects and 213 pages of research.xml converted by script to pages.json and 348 lang keys; the unit test against the contract passes. The L1 scenario has not been played (step 8).

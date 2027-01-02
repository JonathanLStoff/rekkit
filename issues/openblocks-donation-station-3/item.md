---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-donation_station-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-donation-station-2', '@openblocks-donation-station']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: donation_station: screen (name, authors, the donate button that opens nothing)

Write the screen in src/decor/donation_station_screen.rs and hooks/src/decor/donation_station_screen.rs: 176 by 172 pixels with the title openblocks.gui.donationstation; one input slot at (30, 30) and the player's inventory at y 90 (a container of its own over the block entity's slot); the mod name label at (55, 31) width 100 and the authors label at (55, 42) width 200 scaled 0.5, both from the item's namespace (the mod name, or Vanilla / Unknown with no item; the authors are empty, see open question 3); the donate button at (31, 60), 115 by 13, drawn with the text that says no address is opened (decor's own lang key), and clicking it does nothing. Open through player_open_mod_menu; the screen draws with screen_draw. Every hook checks its openblocks: namespace first. Done: the screen opens on a right click, the slot holds one item, the labels and the button follow the rules above, and make contract-check is clean for donation_station.

Size: ~90k tokens.
Covers: donation_station, donation_station_screen
Read first: spec donation_station
Java: GuiDonationStation, ContainerDonationStation
Files: mods/openblocks/src/decor/donation_station_screen.rs, mods/openblocks/hooks/src/decor/donation_station_screen.rs

## Comments

### 2026-12-30T09:16:22Z · @domain-builder-pro

[domain-builder-pro] done: Donation station's screen: mod name and authors of the item, and a button that opens nothing.
Files: mods/openblocks/src/decor/donation_station_screen.rs, mods/openblocks/hooks/src/decor/donation_station_screen.rs, mods/openblocks/content/assets/openblocks/lang/en_us.json
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. IN GAME: 'names the mod' and 'Vanilla / Unknown' passed in decg3, pictures looked at: 'OpenBlocks' with 'Mikee,NeverCast,boq,Lyqyd', the vanilla porkchop, the empty slot. The button's click: corrected steps passed in decs5. The authors come from the mod's own manifest, so the open question in the spec about an empty authors line is settled. The button is drawn disabled at its place and says 'Opens no address'; the original's text is 'Donate to the author'. NOT PROVEN: a second mod's item, a long name in the game (unit test only).

## Resolution

### 2026-12-30T09:16:22Z · @conductor

Donation station's screen: mod name and authors of the item, and a button that opens nothing.

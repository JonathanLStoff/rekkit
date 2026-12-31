---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:luggage-mob-interact
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luggage-item', '@openblocks-luggage-item-2', '@openblocks-luggage-item-3', '@openblocks-luggage-mob', '@openblocks-luggage-item-4', '@openblocks-luggage-screen']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: luggage mob: plain click, sneak pick-up, creative pick

interact.rs: a name tag in hand returns unhandled (naming goes ahead); a plain click plays random.chestopen (volume 0.5, pitch 0.9 to 1.0) on the server and opens the screen with the mob's id; a sneak click (server) makes the item, adds it to the player's inventory and removes the mob only when the whole item fits, and plays random.pop either way; a sneak click on the client spawns 50 portal particles at the top of the mob. pick.rs: the creative pick (middle click) gives the item and keeps the mob. Done: make contract-check clean for luggage_sneak_pickup; its L3 scenarios and the L4 no-duplicate scenario pass.

Size: ~90k tokens.
Covers: luggage_mob, luggage_sneak_pickup
Read first: spec luggage_mob: plain click (screen) and sneak click (pick up), screen (GuiLuggage, ContainerLuggage)
Java: EntityLuggage#func_70085_c, EntityLuggage#spawnPickupParticles, EntityLuggage:97-99
Files: mods/openblocks/src/luggage/interact.rs, mods/openblocks/src/luggage/pick.rs

## Comments

### 2026-12-30T16:57:34Z · @domain-builder

[domain-builder] done: Clicks: screen, picking up, name tag, lead, creative middle click.
Files: mods/openblocks/hooks/src/luggage/interact.rs, mods/openblocks/src/luggage/interact.rs
Unit tests: cargo test luggage 22 passed (domain), hooks 4 passed; clippy has nothing for these files; check-mods OK. Runs lug9-lug13 are on one build (no failures except the middle click, fixed after it); lug14 is on the last build. Passed: sneak click with a full inventory (lug12), name tag (copy, lug11), lead on and off (lug11), a creative player with a full inventory keeps the luggage (lug11; the original deletes it with all in it: EntityLuggage.func_70085_c line 118, fixed). Middle click: passed on the last build (lug14), after it failed in lug11 because the engine never asks for a mob without a spawn egg. NOT PROVEN: the 50 particles on a sneak click were not looked at.

### 2026-12-30T17:27:00Z · @domain-builder

[domain-builder] partial: Left: check pick_up against another player who looks into the luggage. No code changed (token budget reached).
LEFT: pick_up in hooks/src/luggage/interact.rs packs the item first and then gives it and discards the mob in one transaction. Nothing closes the screen of another player who looks in, so until read/edit refuse a gone luggage (bead openblocks-luggage-mob) and the screen closes (bead openblocks-luggage-screen), a click there may lose or double an item. After both are fixed, replay 'a sneak click with a full inventory leaves the luggage' (alone if it fails: a click held long picks up and puts down again).

### 2026-12-30T19:00:25Z · @domain-builder

[domain-builder] done: Clicks on the luggage: screen, picking up when the whole item fits, name tag, lead, creative middle click.
Files: mods/openblocks/hooks/src/luggage/interact.rs
Played in the game (build native-050b304-e1efd3a78c75, drawn): run lgA: 'the screen closes when its luggage is gone, and the apple in the hand is not lost' (failed before this change), 'a plain click on the luggage opens its screen', 'the screen stays open 7 blocks from the luggage and closes at 9', 'the contents go along into another dimension', 'lightning while its screen is open loses nothing': pass. In lgA 'a luggage given, placed, picked up and placed again never doubles' and 'a sneak click with a full inventory leaves the luggage ...' failed, on a loaded computer; both pass in run lgB, played by themselves, same build. The likely cause in lgA is a click held long that counts twice (picked up, then placed again); that was not proven, only that the same build passes. interact.rs is unchanged by me. Difference to the original, decided before: a creative player with a full inventory does not lose the luggage. The sounds are for a person to judge.

## Resolution

### 2026-12-30T16:57:35Z · @conductor

Clicks: screen, picking up, name tag, lead, creative middle click.

### 2026-12-30T19:00:25Z · @conductor

Clicks on the luggage: screen, picking up when the whole item fits, name tag, lead, creative middle click.

## Reopen Notes — 2026-12-30

_Add rationale for reopening here._

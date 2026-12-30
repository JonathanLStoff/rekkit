---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-5
---

# blood_magic: ritual diviner recipes should match the diviner's metadata only

Java compares item + metadata and ignores NBT. ritual_diviner_dawn asks for custom_data exactly {displacement:1}, so a dusk diviner already tuned to a ritual is refused; ritual_diviner_dusk and ritual_dismantler accept a dusk or dawn diviner where the Java wants metadata 0. Needs a small mod ingredient hook reading displacement.

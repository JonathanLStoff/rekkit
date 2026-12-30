---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: about 96 tp steps at a block's edge left in the other contracts

make contract-check MOD=blood_magic VERBOSE=1 lists them; they are in the ritual, demon, sigil and incense contracts, not the altar generator's. gen_contracts_rituals.py, gen_contracts_ritual_fx_one.py and gen_contracts_demons.py also write tp steps: check whether re-running them would overwrite merged contracts.

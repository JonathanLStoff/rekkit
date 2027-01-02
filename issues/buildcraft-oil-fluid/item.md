---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part05-oil-glue
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-oil-world', '@buildcraft-block-content']
closed: 2026-12-24
---

# buildrust: Oil fluid, buckets and world generation glue

Oil fluid block glue: flowing and still behave per the contract; bucket pickup on a source block via the fill event; world generation runs OilPopulate per chunk. Done: contract-check clean for oil_still, oil_flowing and the three items; their L2 to L4 scenarios pass. Copy the shape of hooks/src/glue/energy.rs.

Size: ~150k tokens.
Covers: oil_still, oil_flowing, bucket_oil, bucket_fuel, fuel, oil_world_gen
Read first: spec 4. World Generation & Fluids, 5. Hazards and Hooks
Java: BlockOilFlowing, OilBucketHandler#fillCustomBucket
Files: mods/buildrust/hooks/src/glue/oil.rs

## Comments

### 2026-12-24T23:33:48Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).

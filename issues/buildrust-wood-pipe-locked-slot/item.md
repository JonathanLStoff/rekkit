---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
related: ['@buildrust-pipe-transit-loss']
---

# buildrust: the wooden pipe stalls for good on a matching stack in a slot that lets nothing out

## Description

Found by additional-pipes-p12 (2026-12-30) while fixing the same fault in extra_rustpipes' advanced wooden pipe (mods/extra_rustpipes/hooks/src/glue/items.rs, pipes.rs): when the first matching stack sits in a slot the container will not let out, the pipe keeps asking for that slot and never moves on to the next, so extraction stops for good. buildrust's wooden pipe has the same pattern. Not claimed by this lane and not edited. Wanted: skip a slot that yields nothing and try the next, as the fix in extra_rustpipes does (see target/fleet/slices/additional-pipes-p12.md). Unverified: read from code, not played; no vanilla block is known that shows it.

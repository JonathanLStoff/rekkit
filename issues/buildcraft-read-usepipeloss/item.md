---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-1-spec
closed: 2026-12-24
---

# buildrust: read usePipeLoss default and BuildRustTransport.diamondTextures

BuildRustTransport:142-144 and diamond texture indices are not read; part06-power and part06-art-pipes need them.

## Comments

### 2026-12-24T23:41:31Z · @conductor

Read in the Java 2026-12-24: DefaultProps 93: on by default; receiveEnergy takes the pipe's resistance off, as power.rs does.

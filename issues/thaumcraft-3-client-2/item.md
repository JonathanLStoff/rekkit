---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the client must also learn the research on Message::ResearchFinished

PacketHandler#handleResearchCompletePacket:393-404 completes it on the client as well as queueing the popup. The arm in glue/net.rs receive only queues the popup; the client's list of known research does not exist yet. Not needed if the research is kept in an attachment synced to its owner.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-fixes-a.

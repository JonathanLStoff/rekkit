---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# features: empty_socket attribute 'an Armour Forge paradigm counts it as a socket slot' contradicts the Java

EmptySocket (EmptySocket.java:10-27) has no tile entity and no createTileEntity; ArmourForge#isParadigmValid (ArmourForge.java:171-231) requires instanceof TESocket, so the forge refuses an empty-socket paradigm. The contract scenario asserts the Java; the features attribute should be corrected.

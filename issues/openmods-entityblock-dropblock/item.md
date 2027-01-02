---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# openmods: EntityBlock.dropBlock never drops the stored contents

openmods/entity/EntityBlock.java dropBlock tests this.tileEntity instanceof IInventory, but tileEntity is an NBTTagCompound, so the check is always false: a carried chest, hopper or furnace loses its contents when damaged or when no cell is free. The port's crane fixes this (drops every stack once). Every other user of the library class has the same loss.

## Resolution

### 2026-12-29T23:09:30Z · @issuectl

In crane-carried-block: every stored stack drops once.

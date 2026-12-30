---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-3-2
---

# hook-show: print the fields and signature of a hook's event struct

make hook-show NAME=get_arm_pose prints `fn get_arm_pose()` with no parameters, and NAME=GetArmPoseEvent is not found. The fields, the return type and whether the host is mutable could only be learned from compile errors and the generated mod_api_generated.rs.

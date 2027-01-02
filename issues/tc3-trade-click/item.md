---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
closed: 2026-12-30
closed_by: conductor
---

# thaumrust_3: ThaumRust 3: the Wand of Equal Trade's left-click does nothing when the click is short

# thaumrust_3: ThaumRust 3: the Wand of Equal Trade's left-click does nothing when the click is short

The Wand of Equal Trade's left-click usually does nothing when the click is short. Find out why in the running game and fix it.

What it must do (contract planning/mods/thaumrust_3.contract/wand_of_equal_trade.json): a left-click on a block while the wand remembers one swaps that block alone, wears the wand by 1 and pays one block. The block breaks at once with this wand (swap_queue.rs DIG_SPEED 2000), and the break itself is replaced by the swap.

What happens: on build target/e2e/bin/241c96ae1f61-450462ce0fd4 the block stays, no wear, no payment, though the wand remembers its block (custom data picked is set). Failing runs: Z3, Z25, ZR2, ZS2, ZF60, ZF120. In ZS1 the same test passed; before main was merged on 2026-12-29 both tests passed (P3, V3, Y3). The engine is the same commit in all of them. The harness now caps the game at 30 frames a second (REKKIT_GAME_FPS sets another number; 60 and 120 fail too).

Scenarios: "wand_of_equal_trade: left-click swaps the struck block alone" and "wand_of_equal_trade left-click swaps only the block hit, and breaks nothing before it remembers one [b]".

Already read, nothing random found in them: mods/thaumrust_3/hooks/src/glue/items/world_wands.rs (breaks, break_speed, harvests, trade, tick, swap_one), mods/thaumrust_3/src/items/swap_queue.rs. Their code did not change since the passing runs, only comments. crates/rekkit_core and crates/rekkit_hooks did change, and so did hooks/src/lib.rs of this mod.

Check first which step is lost: does the client start the break, does the server get the break event, does acting_player() give the player, is the swap queued, does tick() play it. Look too at whether a one-tick click mines at all with this wand (is the break speed event answered on the client side as well as on the server), and whether the hotbar change or the sneak just before the click matters. A real player's click must work at any frame rate. If the engine cannot be made to do it, say so with the evidence as a follow_up "horizon: ...".

Do not change the tests to hold the button longer to make them pass. Play both tests three times on your build; other tests of this wand and of the Wand of Excavation must still pass. Temporary log lines must be gone from the final code.

## Comments

### 2026-12-30T08:37:39Z · @hook-engineer

[hook-engineer] partial: Found and fixed why the Wand of Equal Trade's short left-click was lost (its dig speed never reached the client); checks pass, but the in-game tests are not run: the native build needs an approval.
Files: mods/thaumrust_3/hooks/src/glue/items/world_wands.rs
CAUSE (read in the engine source and consistent with the recorded traces, NOT yet watched in a running game): holds_wand() resolved the holder with LivingRef::player, which is documented to answer None on a client. So player_break_speed (DIG_SPEED 2000) and the harvest check applied on the server only. The client saw a slow dig: a short click sends START and, in the same input tick with the button up, ABORT. The server breaks an instant block on its next tick_mining, not on START; when START and ABORT are both handled before that tick the dig is cleared and break_block never fires. The swap happens only when a server tick falls between them. That race fits ZS1 passing while the other runs fail, and frame rate not curing it. I found nothing in this path that depends on the hotbar change or the sneak. Why the runs before the 2026-12-29 merge passed is not proven; timing is the likely reason.
FIX: held_trade_wand takes the EntityRef and reads the main hand through host.living(..).equipment(..), which answers for the local player on a client. The client should now see an instant break and send START alone.
HOOKS: player_break_speed and player_harvest_check -> now answer on both sides; break_block -> unchanged.
GAPS: none in horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; hooks clippy -D warnings clean; hooks tests pass (683 in the main suite).
NOT DONE: the two left-click scenarios three times each, and the other tests of this wand and the Wand of Excavation. 'bash scripts/qa/native_build.sh thaumrust_3' needs a permission approval this non-interactive session cannot get, and I did not build it another way. No game was started. To finish: run that build, then play the tests.
CLEAN-UP: temporary log lines were added and removed; the source has none. One harness call packed target/mods/thaumrust_3/horizon-mod/thaumrust_3.hmod and .hnmod while they were in, so repack those before using them.

### 2026-12-30T08:39:06Z · @hook-engineer

[hook-engineer] partial: The fix for the lost short left-click is in the source and passes check-mods and agent-gate, but it has never been built or played: the native build was refused for want of an approval a second time.
Files: mods/thaumrust_3/hooks/src/glue/items/world_wands.rs
STATUS: blocked on a permission approval for 'bash scripts/qa/native_build.sh thaumrust_3'. Another agent in the same non-interactive setup will meet the same refusal: the conductor or a person must run the build.
CAUSE (previous agent, from reading the engine source; NOT watched in a running game): holds_wand() resolved the holder through LivingRef::player, which answers None on a client, so the wand's dig speed applied on the server only. The client saw a slow dig and sent START then ABORT for a short click; the server loses the break when both arrive before its next mining tick. Why the runs before the 2026-12-29 merge passed is not proven.
FIX: held_trade_wand takes the EntityRef and reads the main hand through host.living(..).equipment(..).
HOOKS: player_break_speed and player_harvest_check -> meant to answer on both sides now; break_block -> behaviour unchanged.
GAPS: none known in horizon; whether the fix is enough is only known after the play tests.
CHECK: this session: make check-mods MOD=thaumrust_3 pass, make agent-gate MOD=thaumrust_3 pass. Clippy and the hooks unit tests were reported passing by the previous agent and not rerun.
NOT DONE: both left-click scenarios three times each; the other tests of this wand and of the Wand of Excavation. The newest build in target/e2e/bin (241c96ae1f61-75c02ce67813, 2026-12-29 23:55) is older than the fix (2026-12-30 03:36), so a run on it proves nothing.
TO FINISH: run the build, then 'py -3 scripts/qa/try.py thaumrust_3 <NAME> "wand_of_equal_trade.*left-click" --build <new build dir>' three times, then the rest of wand_of_equal_trade and the Wand of Excavation.
CLEAN-UP: the previous agent reported that target/mods/thaumrust_3/horizon-mod/thaumrust_3.hmod and .hnmod were packed while temporary log lines were in; I did not repack them. Repack before using them. The source diff has no temporary log lines.

### 2026-12-30T08:39:06Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T09:22:34Z · @conductor

Built and played on 241c96ae1f61-7b1746f40074: both left-click scenarios pass three times of three, all 60 scenarios of the two wands pass.

# ComputerCraft 1.5 (Minecraft 1.4.7): core

Source: `dan200/computer/core/` (Computer, ComputerThread, Terminal, LuaJLuaMachine, FileSystem, FileMount, JarMount, HTTPRequest).
Sides are indexed 0..5 in this order: top 0, bottom 1, front 2, back 3, left 4, right 5. (`Computer#` constants)
Lua runtime is LuaJ 2.x (Lua 5.1 semantics). Numbers reach Lua as doubles.
UNSURE: the decompiled code does not show which Lua library version or the exact luaj type-code constants; the mapping below follows the code as written.

## Computer states

- State 0 Off, 1 Starting, 2 Running, 3 Stopping. (`Computer#State`, `Computer#startComputer`, `Computer#stopComputer`)
- `isOn()` is true when state is 2 OR the computer is unloaded. (`Computer#isOn`)
- `turnOn(data)` calls `startComputer`, which does nothing unless state is 0. Saved state data is ignored (`restored` is always false; `saveState` returns false). (`Computer#turnOn`)
- `turnOff()` calls `stopComputer(false, 0)`. `destroy()` calls `turnOff()`.
- `stopComputer` does nothing unless state is 2. So a turn-off during Starting or Stopping is ignored. (`Computer#stopComputer`)
- `reboot()` = stop with reboot flag and delay 0. `reboot(delay)` = stop with reboot flag and delay. The API `shutdown()` calls turnOff; the API `reboot(delay)` calls reboot(delay). (`Computer#reboot`, `Computer#APIEnvironment`)
- `unload()`: if on, set isUnloaded and stop. (`Computer#unload`)

## Start-up order (`Computer#startComputer`)

1. State 0 becomes 1. A task is queued on ComputerThread.
2. Task runs only if state is still 1:
   a. Terminal: text colour 15, background colour 0, clear, cursor to (0,0), cursor blink off.
   b. `initFileSystem`: user dir = save dir + `/computer/` + computer id (id assigned if needed; see below). Creates a read-write FileSystem with root label `hdd`, the environment's space limit, then mounts the ROM from the static dir and the loading jar.
      - On FileSystemException: cursor blink off; write `Error mounting ComputerCraft/lua/rom.`; cursor moves to column 0, next row (no clamp); write `Check you have installed ComputerCraft correctly.`; state becomes 2; stop. (`Computer#startComputer`)
   c. `initLua`: create LuaJ machine; for each API in order: add it as a global, then call its startup. Then find BIOS:
      - file `<static dir>/mods/ComputerCraft/lua/bios.lua` if it exists and is a file; else classpath resource `/lua/bios.lua`.
      - BIOS stream null: cursor blink off; write `Error loading bios.lua`; next row col 0; write `Check you have installed ComputerCraft correctly` (no full stop). Machine unloaded, no machine. (`Computer#initLua`)
      - BIOS fails to compile (machine already finished): write `Error starting bios.lua`; next row; `Check you have installed ComputerCraft correctly` (no full stop). Machine unloaded. (`Computer#initLua`)
   d. If no machine after initLua: write `Error loading bios.lua`; next row; `Check you have installed ComputerCraft correctly.` (with full stop); state 2; stop. (`Computer#startComputer`)
   e. Otherwise: the main coroutine is started by an event with no name (first resume runs the BIOS to its first yield). State becomes 2.
- On any failure above the state goes to 2, then stop is queued. Stop clears the terminal (see stop below), so the error text is replaced by a blank screen almost at once. UNSURE: whether a player ever sees the error text, since stop runs on the same thread right after.

## Stop order (`Computer#stopComputer`)

1. State 2 becomes 3. A task is queued.
2. Task runs only if state is still 3:
   a. Each API's `shutdown()`, in order.
   b. File system unloaded and dropped.
   c. If a machine exists: terminal colour 15, background 0, clear, cursor (0,0), blink off; machine unloaded and dropped.
   d. All 6 redstone outputs set to off and bundled outputs to 0; output-changed flag set.
   e. State becomes 0.
   f. If reboot: delayed start = delay (in advance ticks), data null.

## Computer IDs and save data (`Computer#getUserDir`, `Computer#writeToNBT`, `Computer#readFromNBT`)

- A computer with id < 0 gets one when its folder is first needed. If `computer/lastid.txt` does not exist: id = lowest integer >= 0 whose folder does not exist. Otherwise: read first line of lastid.txt, parse int, add 1.
- Then id is written to lastid.txt (overwrite).
- IO error messages (printed to stdout, not shown in game): `An error occured while trying to assign the computer folder. Please check you have relevant permissions.` (the spelling "occured" is as in the code)
- Save data (NBT keys):
  - `userDir`: id as a string, only if id >= 0.
  - `on`: boolean, true when isOn().
  - `input`: int bitmask of redstone inputs (bit n = side n), only if non-zero.
  - `rp` + side name (`rptop`, `rpbottom`, `rpfront`, `rpback`, `rpleft`, `rpright`): bundled input, only if non-zero.
- Load: `userDir` must parse as an int, otherwise print `ComputerCraft: Error: Computer has non-numerical userDir; this is not allowed. A new ID will be assigned.` and keep no id.
- Load: if `on`, delayed start = 0 (starts on the next advance tick) and data null. Otherwise delayed start = -1.
- Load: restores inputs and bundled inputs for all 6 sides (missing keys read as 0).
- Saved output state is not stored.

## Ticks and events (`Computer#advance`)

- `advance(dt)` is called once per game tick.
- Delayed start: if delayed start >= 0, subtract 1; when it reaches <= 0 call turnOn and set it to -1.
- If state is 2:
  - If inputs changed: queue event `redstone` (no args) and clear the flag.
  - Call each API's `advance(dt)` in order.
- Cursor blink state: blinking = cursor blink on AND cursor inside the terminal bounds (0 <= x < width, 0 <= y < height). If blinking changes, set the output-changed flag (so clients get the update).
- `isBlinking()`: computer on AND blinking. (`Computer#isBlinking`)
- `pollChanged()`: returns the output-changed flag and clears it.

## Events queued from the outside (`Computer#pressKey`, `clickMouse`, `terminate`)

All events are only queued when state is 2. Each queued event is dropped if state is not 2 when it runs.

- `pressKey(ch, key)`:
  - If key >= 0: event `key`, one argument: the key code.
  - If the character is in the printable set `u.a` (obfuscated constant, UNSURE which characters): event `char`, one argument: the character as a string.
- `clickMouse(x, y, button)` (x and y are 0-based character cells; Lua gets 1-based):
  - buttons 0, 1, 2: event `mouse_click` (button + 1, x + 1, y + 1).
  - button 3: event `mouse_scroll` (1, x + 1, y + 1).
  - button 4: event `mouse_scroll` (-1, x + 1, y + 1).
  - buttons 5, 6, 7: event `mouse_drag` (button - 4, x + 1, y + 1), so 1, 2, 3.
  - other buttons: nothing.
- `terminate()`: event `terminate`, no args.
- Any event queued while running: if the machine has finished after running it, the terminal shows `Error resuming bios.lua` / `Check you have installed ComputerCraft correctly.` (with full stop), then stop. (`Computer#queueLuaEvent`)

## Redstone (`Computer#setInput`, `setOutput`, `setBundledInput`, `setBundledOutput`, `getOutput`, `getInput`)

- Inputs and outputs are per side: 6 booleans and 6 bundled ints (0..255 mask, in practice).
- Setting a value that differs from the stored one marks it changed. Setting the same value does nothing.
- Input changes set the input-changed flag; the `redstone` event is queued on the next advance tick while running.
- Output changes set the output-changed flag (sent to clients through `pollChanged`).
- `getOutput(side)`: false when not on. `getBundledOutput(side)`: 0 when not on.
- `getInput(side)` and `getBundledInput(side)` are not gated by state.
- Peripheral: `setPeripheral(side, p)` stores the peripheral and tells the API environment's listener when it differs. (`Computer#setPeripheral`)

## API environment (`Computer#APIEnvironment`)

Gives APIs: computer, computer id, computer environment, terminal, file system, queue event, shutdown, reboot(delay), set/get output, get input, set/get bundled output, get bundled input, get peripheral, set peripheral listener. Notes: the peripheral getter and listener set are under the peripheral lock.

## APIs created in order (`Computer#createAPIs`)

TermAPI, RedstoneAPI, FSAPI, PeripheralAPI, OSAPI, BitAPI, and HTTPAPI only if the environment reports HTTP enabled. Each is also started in this order (see initLua).

## ComputerThread (`ComputerThread`)

- One dispatcher thread. Task queue is a LinkedBlockingQueue of capacity 4096. When full, `offer` fails and the task is dropped silently (the code has an empty branch).
- Each task runs on its own worker thread.
- Timeouts:
  - Wait 5000 ms for the worker.
  - Still alive: `abort(false)` on the owner (soft abort), wait 1250 ms.
  - Still alive: `abort(true)` (hard abort), wait 1250 ms.
  - Still alive: interrupt and `Thread.stop()`.
- `abort(hard)` only acts when state is 2, and uses the message `Too long without yielding`.
- `isBusy()`: queue non-empty or a task is running.
- `start()` starts the thread if not running. `stop()` interrupts it. Computer constructor calls `start()`.

## LuaJ machine (`LuaJLuaMachine`)

Globals and wrapping:
- Standard globals come from debug globals. These are set to nil: `collectgarbage`, `dofile`, `load`, `loadfile`, `module`, `require`, `package`, `io`, `os`, `print`, `luajava`, `debug`, `newproxy`. `loadstring` and `assert` are kept.
- `coroutine.create` is wrapped: each new coroutine gets a count hook every 100000 VM instructions. The hook yields when a hard abort message is set.
- `addAPI(api)`: wraps the API as a table of methods; sets each name from `getNames()` as a global to that table. (`LuaJLuaMachine#addAPI`)
- Method wrapper (every API method call from Lua):
  - First calls `tryAbort`: if a soft abort message is set, clears both messages and throws a Lua error with that message.
  - Passes all Lua arguments (converted to Java). Calls the method. Any exception becomes a Lua error with the exception's message.
  - Returns the results converted to Lua values.

Loading the BIOS (`LuaJLuaMachine#loadBios`):
- Reads the stream line by line, joins lines with `\n` (no trailing newline).
- Compiles with `loadstring(text, "bios")` under `assert`, then makes a coroutine from it as the main routine.
- Compile error: main routine is abandoned and cleared. Machine then reports finished.

Resuming (`LuaJLuaMachine#handleEvent`):
- Only runs if main routine exists AND (no event filter set, OR event name is null, OR event name equals the filter, OR event name is `terminate`).
- Resume arguments: the coroutine, then the event name and the event args (args start at position 2). With no event name, only the coroutine.
- After resume:
  - If a hard abort message is set: Lua error with that message.
  - If resume reports failure: Lua error with the error message from the coroutine.
  - Yield value: if it is a string, it becomes the event filter; otherwise the filter is cleared.
  - If the coroutine status is `dead`: main routine cleared (machine finished).
- Any Lua error: main routine abandoned and cleared.
- Always (finally): soft and hard abort messages cleared.
- `softAbort(msg)` sets soft message. `hardAbort(msg)` sets both soft and hard messages.
- `isFinished()`: main routine is null.
- `unload()`: abandons the main routine and clears it.
- `saveState` and `restoreState` both return false (no state saving).

Java to Lua (`LuaJLuaMachine#toValue`, `toValues`):
- null becomes nil. Number becomes a double. Boolean stays boolean. String stays string.
- Map becomes a Lua table: each entry converted key and value.
- Any other ILuaObject becomes a table of wrapped methods.
- Anything else: prints `ComputerCraft: Could not convert object of type <class> to LuaValue` to stdout and gives nil.
- `toValues(array, leaveEmpty)`: null or empty array gives leaveEmpty nils; otherwise array with leaveEmpty leading nils, then each value.

Lua to Java (`LuaJLuaMachine#toObject`, `toObjects`):
- Number (type codes -2 and 3, as written in the code) becomes a double.
- Nil (codes -1 and 0) becomes null.
- Boolean (1) becomes boolean.
- String (4) becomes string.
- Code 2, 5 and default (tables, functions, threads, userdata) become null.
- `toObjects(args, start)` converts argument `start` to the last argument.

## Terminal (`Terminal`)

- Constructor takes width and height (callers' sizes: NOT READ). Default text colour 15, background 0. Cursor (0,0), blink off.
- Colour indices 0..15 use the hex digits `0123456789abcdef`.
- Each row stores text and a colour row (text colour per cell then background colour per cell).
- Changed flags: whole-terminal flag, per-row text flag, per-row colour flag. `clearChanged` resets them.
- `setCursorPos`, `setCursorBlink`, `setTextColour`, `setBackgroundColour`: only mark changed when the value differs. Setting a colour rebuilds the blank colour row.
- `resize(w, h)`: if size differs, rebuild. Rows kept from the old terminal are cropped or padded with spaces (padding uses the blank colour row for text and background). Rows past the old height are blank. Every row is marked changed.
- `write(s)` (`Terminal#write`):
  - Nothing if cursor row is out of 0..height-1.
  - If cursor x is less than -len: nothing (more than the text is off the left edge).
  - If cursor x < 0: the first (-x) characters are dropped and the cursor is treated as 0.
  - Tabs become spaces.
  - If cursor x >= width: nothing.
  - Otherwise: overwrite from the cursor. Text past the right edge is cut. Each written cell takes the current text colour and background colour.
  - Cursor does not move. Changed flags set only when the row actually changes.
- `scroll(yDiff)`: new row y = old row y + yDiff; rows coming from outside the terminal are blank (current blank row). Rows that differ are marked changed.
- `clear()`: every row becomes the blank row (only changed rows are marked).
- `clearLine()`: blank the cursor's row, if the cursor row is in range.
- `getLine(y)`: row text, or a blank row when out of range. `getColourLine(y)`: colour row, or empty string when out of range.
- `setLine(y, text, colours)`: text padded or cut to width; colours padded or cut to width * 2. Marks row changed. No range check (throws if y is out of range).

## Not read

- `ILuaMachine`, `ILuaAPI`, `IComputerEnvironment` interfaces: NOT READ (only the methods called here are known: getSaveDir, getStaticDir, getLoadingJar, getComputerSpaceLimit, isHTTPEnabled, getDescription).
- Callers that create Terminal and Computer (the block entities) and what sizes they pass: NOT READ.
- Fields `m_nextForce`, `m_forceYielded`, `m_killThread`, `m_threadStart`, `m_runningTime`, `m_coCount` in Computer: declared, not used in the read code.
- `State` inner class in Computer: declared only; the state values are plain ints in the code.
- `Computer#APIEnvironment` `queueEvent` passes args straight through.

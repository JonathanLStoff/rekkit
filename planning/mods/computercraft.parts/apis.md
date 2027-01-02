# ComputerCraft 1.5 (Minecraft 1.4.7): Lua APIs, file system, HTTP, peripherals

Source: `dan200/computer/core/apis/*`, `FileSystem`, `FileMount`, `JarMount`, `HTTPRequest`.
Conventions that apply to every Lua function here (see core.md for the machine):
- Argument checks use the Java types Lua gives: string, number (always a double), boolean. Nil, table, function and userdata arrive as null.
- A failed check throws; the Lua error message is exactly the text below (LuaJ may add position info: UNSURE).
- Methods with no return value return nothing (Lua nil).
- Numbers written as text (e.g. `term.write(3)`) become Java's `Double.toString`: `3` gives `3.0`, `1e20` gives `1.0E20`. Booleans give `true`/`false`. Nil, tables and functions give the empty string.
- Every API method is `api.name(...)` (dot call). `tryAbort` runs first on each call (see core.md).

## os (`OSAPI`)

Names: `os`. Startup: clock 0, time read from environment; empty timer and alarm lists. Shutdown: clears timers and alarms.

Each tick (`OSAPI#advance`):
- Clock += dt (seconds since startup).
- Each timer: time left -= dt. When <= 0: queue event `timer` (token). Timer removed.
- Alarms: current time of day `now` (environment). Previous value `last` (time at last tick). If now < last: now += 24. For each alarm with time t: if t < last, t += 24. If now >= t: alarm fires, removed. Fired alarms are queued as `alarm` (token) in ascending order of their raw time.
- `last` = now (raw environment value).
- Reboot countdown: starts at 60, minus 1 per tick (not below 0).

Functions:
- `os.queueEvent(name, ...)`: name must be a string (`Expected string`). Queues event `name` with the remaining arguments (nil args stay nil). Calls with no args: `Expected string`.
- `os.startTimer(seconds)`: exactly 1 arg, must be a number (`Expected number`). Returns token (number, from 0, incrementing per timer). Event `timer` with token after seconds.
- `os.setAlarm(time)`: exactly 1 arg, number (`Expected number`). If time < 0 or time > 24: `Number out of range`. Returns token (from 0, incrementing). Event `alarm` with token at that time of day.
- `os.shutdown()`: turns the computer off (see core.md turnOff).
- `os.reboot()`: reboots with delay = current reboot countdown (60 at first, fewer if ticks have passed since the last reboot call). Countdown reset to 60 after the call.
- `os.computerID()` and `os.getComputerID()`: computer id (number; -1 if never assigned).
- `os.setComputerLabel(label)`: optional. Nil or no argument clears it. A non-string, non-nil argument: `Expected string or nil`. Sets the label through the environment.
- `os.computerLabel()` and `os.getComputerLabel()`: label string, or nil if none.
- `os.clock()`: seconds since startup (sum of ticks).
- `os.time()`: time of day as of the last tick (environment units: NOT READ).
- `os.day()`: day count from environment (NOT READ).

## fs (`FSAPI`)

Names: `fs`. Shutdown drops the file system reference. Every call uses the computer's file system (core.md mounts).

Paths are sanitized before use (`FileSystem#sanitizePath`, see the file system section below). No error is raised for odd characters; they are removed.

- `fs.list(path)`: string (`Expected string`). Returns a table `{1 = name, 2 = name, ...}` of names in that directory (includes mount points in that directory). FileSystem error: its message (`No such file`, `Invalid Path`, `Not a directory`). Note: listing a JAR file (not a directory) fails with a null-pointer (Lua error text null; UNSURE what the port should show).
- `fs.combine(a, b)`: both strings (`Expected string, string`). Returns the sanitized join. If a is empty: returns b. If b is empty: returns a.
- `fs.getName(path)`: string (`Expected string`). Returns the last segment; `root` for an empty path.
- `fs.getSize(path)`: string (`Expected string`). Returns bytes (number). Errors: `No such file`, `Invalid Path`. Size rules: see the file mount section.
- `fs.exists(path)`: string (`Expected string`). Returns boolean. Any file system error: false.
- `fs.isDir(path)`: string (`Expected string`). Returns boolean. Any error: false.
- `fs.isReadOnly(path)`: string (`Expected string`). Returns boolean. Any error: false.
- `fs.makeDir(path)`: string (`Expected string`). Errors: `Access denied`, `File exists`, `Not enough space to create directory`, `Invalid Path`.
- `fs.move(from, to)`: both strings (`Expected string, string`). Errors, checked in this order: `Access denied` (source or destination read-only, including a mount point), `No such file`, `File exists`, `Can't move a directory inside itself`. Then a copy, then a delete of the source. Any error from copy or delete is thrown with its message.
- `fs.copy(from, to)`: both strings (`Expected string, string`). Errors, in order: `Access denied` (destination read-only), `No such file`, `File exists`, `Can't copy a directory inside itself`, `Copy failed.` (file bigger than free space on the destination, when that space is limited; or an IO error during copy). Directories copy recursively (children first created under the destination).
- `fs.delete(path)`: string (`Expected string`). Read-only path: `Access denied`. Missing path: does nothing. Directories are deleted recursively; any delete that fails: `Access denied`.
- `fs.getDrive(path)`: string (`Expected string`). Path does not exist: nil. Otherwise the mount label of the mount that holds the path (root drive label `hdd`; ROM label `rom`; a peripheral's save or fixed mount is labelled with its side name). Other errors: their message.
- `fs.getFreeSpace(path)`: string (`Expected string`). Returns free bytes (number), or the string `unlimited` when the drive has no limit. Errors: their message. Read-only mounts and JAR mounts report 0.
- `fs.open(path, mode)`: both strings (`Expected string, string`). Any other mode: `Unsupported mode` (this one is raised as an error). Any file system error (`Access denied`, `No such file`, `Too many open file handles.`, `Not enough space ...`, etc.): returns nil, with no error text. Modes:
  - `r`: handle with `readLine()` (next line without the newline, nil at end), `readAll()` (all remaining lines joined by `\n`, no final newline; empty string at end), `close()`.
  - `w`: handle with `write(text)` (no newline), `writeLine(text)` (adds the host line separator), `close()`, `flush()`. Creates or truncates.
  - `a`: same handle as `w`, appends.
  - `rb`: handle with `read()` (next byte as number 0..255, nil at end), `close()`.
  - `wb`: handle with `write(n)` (number argument only; other types do nothing; writes the low 8 bits), `close()`, `flush()`. Creates or truncates.
  - `ab`: same as `wb`, appends.
  - Text write argument: any value, converted as in the convention above (nil gives empty text). Errors on write: the file system's IO message (`Not enough space to write to file`, `Opened for reading, only reading is possible.`). Close and flush ignore IO errors.
  - Read on a write handle: `Opened for writing, only writing is possible.` (only in the file layer; the Lua handles expose only the matching methods, so this is not reached from Lua).

## term (`TermAPI`)

Names: `term`. The terminal is the computer's Terminal (core.md). Colour checks use `isColour()` from the environment (NOT READ).

- `term.write(text)`: converted text (convention above). Writes at the cursor, then the cursor moves right by the text's length. Nothing returned.
- `term.scroll(n)`: number (`Expected number`). Terminal scroll by n rows (n is truncated to an int; positive moves content up).
- `term.setCursorPos(x, y)`: both numbers (`Expected number, number`). Lua coordinates are 1-based; stored 0-based (truncated int).
- `term.setCursorBlink(b)`: boolean (`Expected boolean`).
- `term.getCursorPos()`: returns x + 1, y + 1.
- `term.getSize()`: returns width, height.
- `term.clear()`: whole terminal blank (cursor not moved).
- `term.clearLine()`: cursor's row blank. Off-screen cursor row: nothing.
- `term.setTextColour(n)` and `term.setTextColor(n)`: same function. `term.setBackgroundColour(n)` and `term.setBackgroundColor(n)`: same function. Colour parsing (`TermAPI#parseColour`):
  - Argument must be a number (`Expected number`). Colour value must be > 0 (`Colour out of range` for 0 or less).
  - Index = 16 minus the number of bits in the value. For a power of two this gives the colour index: 1 gives 15 (white), 2 gives 14, ..., 32768 gives 0 (black). Other values use their highest bit.
  - Index outside 0..15: `Colour out of range`.
  - If the computer is not a colour computer and the index is neither 0 nor 15: `Colour not supported`.
  - Colour index names are not in these files (NOT READ: the `colors` table lives in the Lua ROM).
- `term.isColour()` and `term.isColor()`: returns boolean from environment `isColour()` (NOT READ).

## rs and redstone (`RedstoneAPI`)

Names: `rs` and `redstone` (same table). Sides as in core.md: `top`, `bottom`, `front`, `back`, `left`, `right`.
Side parse (`RedstoneAPI#parseSide`): first arg must be a string (`Expected string`); unknown name: `Invalid side.`.

- `rs.getSides()`: returns table `{1 = "top", 2 = "bottom", 3 = "front", 4 = "back", 5 = "left", 6 = "right"}`.
- `rs.setOutput(side, on)`: exactly 2 args, string and boolean (`Expected string, boolean`); then side checked. Sets output. Output changes are sent when the computer's changed flag is polled.
- `rs.getOutput(side)`: returns boolean. False when the computer is off.
- `rs.getInput(side)`: returns boolean.
- `rs.setBundledOutput(side, n)`: exactly 2 args, string and number (`Expected string, number`). Stores n as an int (truncated, no range check).
- `rs.getBundledOutput(side)`: returns the stored int (0 when off).
- `rs.getBundledInput(side)`: returns the stored int.
- `rs.testBundledInput(side, mask)`: exactly 2 args, string and number (`Expected string, number`). Returns true when every bit of mask is set in the bundled input. Mask 0 always gives true.
- Events: none from this API. Input changes raise `redstone` (core.md).

## bit (`BitAPI`)

Name: `bit`. Functions and their values (all results are unsigned 32-bit, as numbers 0..4294967295):
- `bit.bnot(a)`: bitwise not.
- `bit.band(a, b)`, `bit.bor(a, b)`, `bit.bxor(a, b)`: and, or, xor.
- `bit.brshift(a, b)`: arithmetic (sign-keeping) shift right by b.
- `bit.blshift(a, b)`: shift left by b.
- `bit.blogic_rshift(a, b)`: logical shift right by b.
- Shift counts use only their low 5 bits (Java rule): shifting by 32 shifts by 0.
- Argument check (`BitAPI#checkInt`), applied to each argument used:
  - Missing or nil: `too few arguments`.
  - Not a number: `number expected`.
  - Number not a whole number (`d % 1 != 0`): `passed number is not an integer`.
  - Number >= 2^32: `number is too large (maximum allowed: 2^32-1)`.
  - Negative numbers are not range-checked.
  - Converted to int (value truncated through a long).

## http (`HTTPAPI`)

Name: `http`. Only created if the environment reports HTTP enabled (core.md createAPIs).

- `http.request(url [, post])`: at least 1 arg (`String expected, got nil` when none). First arg not a string: `String expected`. Second arg used only if it is a string (any other type = GET).
  - Errors from the request constructor, raised immediately: `Invalid URL` (malformed), `Not an HTTP URL` (protocol not http or https). The error class is `HTTPRequestException` (NOT READ; message taken as given).
  - Returns nothing. The request runs on its own thread. Its result is reported by an event on a later tick.
- Request thread (`HTTPRequest`):
  - No post text: GET. With post text: POST, body written as text (default charset).
  - Reads the response line by line; each line is kept with a `\n` after it (including the last line).
  - Cancelled (computer shut down): result discarded, not reported as success.
  - Any IO exception, including an HTTP error status (the Java URL connection throws for 4xx and 5xx): failure. Response code stays -1 on failure.
  - Success: response code read from the connection after the body is read.
  - No connect or read timeout is set in the code (Java defaults). UNSURE for the port: what the default timeouts should be.
- Events (`HTTPAPI#advance`): on each tick, every finished request leaves the list:
  - Success: event `http_success` with args (url string, handle).
  - Failure: event `http_failure` with args (url string).
- Handle (success only), methods:
  - `readLine()`: next line (without newline), or nil at end.
  - `readAll()`: remaining text, lines joined by `\n`, no final newline; empty string when nothing is left.
  - `close()`.
  - `getResponseCode()`: HTTP status code (number). Note: a success always has a status below 400 because error statuses fail.
- Shutdown: all pending requests cancelled and dropped.

## peripheral (`PeripheralAPI`)

Name: `peripheral`. Sides as in core.md. Side parse: `Expected string` or `Invalid side.` (same as redstone).

Lua functions:
- `peripheral.isPresent(side)`: returns true if a peripheral is attached on that side, else false.
- `peripheral.getType(side)`: returns the peripheral's type string, or nil if none.
- `peripheral.getMethods(side)`: returns table `{1 = name, 2 = name, ...}` of method names, or nil if none attached.
- `peripheral.call(side, method, ...)`: second argument must be a string (`Expected string, string`; also when it is missing). Checked after the side. No peripheral on side: `No peripheral attached`. Method not in the peripheral's list: `No such method <name>`. Otherwise calls the method with the remaining args. Exceptions from the peripheral: their message is the Lua error.

Events (`PeripheralAPI#onPeripheralChanged`, called when the side's peripheral changes):
- If a peripheral was on the side: a detach task is queued on ComputerThread (detaches it if it is attached), and event `peripheral_detach` (side name) is queued at once.
- If a peripheral is now on the side: a new wrapper is made; a task is queued that attaches it when the API is running and it is not attached; event `peripheral` (side name) is queued.
- Order: `peripheral_detach` first, then `peripheral`.
- Startup: attaches every wrapper not yet attached, then sets running. Shutdown: running false, detaches all attached wrappers.
- Each tick: every peripheral with a hosted update gets `update()`.

Wrapper facts (what a peripheral sees, `PeripheralAPI.PeripheralWrapper`):
- `attach`: sets attached, then the peripheral's attach. `detach`: the peripheral's detach, attached false, and unmounts every mount this peripheral made.
- `createNewSaveDir(subPath)`: needs attached, else error `You are not attached to this Computer` (a runtime error to the peripheral; the Lua side sees that text). Creates the lowest id >= 1 under `<save dir>/<subPath>/` that does not exist, creates that folder, returns the id.
- `mountSaveDir(desiredLoc, subPath, id, readOnly, spaceLimit)`: needs attached (same error). Location = `desiredLoc` if free, else `desiredLoc` followed by 2, 3, ... (first free). Folder `<save dir>/<subPath>/<id>` created. Mount added with the side name as label (the mount itself failing is swallowed, but the location is still recorded). Returns the location, or nil if no location was found.
- `mountFixedDir(desiredLoc, subPath, readOnly, spaceLimit)`: same as above, folder is `<static dir>/<subPath>`, no id.
- `unmount(location)`: needs attached (same error). Location not made by this peripheral: `You didn't mount this location`. Otherwise unmounts it.
- `getID()`: needs attached (same error). Computer id.
- `queueEvent(event, args)`: needs attached (same error). Queues on the computer.
- `getAttachmentSide()`: side name.
- Method call errors from the peripheral: its message is rethrown as the Lua error.

## File system core (`FileSystem`)

Mounts: a map of location (path inside the computer) to mount. Root mount: location empty, label `hdd`, read-write, space limit from environment. The ROM mount is at `rom`.

Paths (`FileSystem#sanitizePath`), applied to every path:
- Backslash becomes `/`.
- Removed characters: `"` `<` `>` `|` `*` `:` `?`, and all control characters 0 to 31.
- Split on `/`; empty and `.` parts dropped.
- `..` removes the previous part; with nothing before it (or a previous `..`) it is kept.
- Each part cut to 255 characters.
- Joined with `/`. Result may begin with `..` (outside the root): see below.

Mount lookup (`FileSystem#getMount`): among the mounts whose location contains the path, the one with the shortest relative path (the most specific). If none, the root mount. A path outside the root (starts with `..`) gives `Invalid Path`.

Containment (`_contains`): a path B is in mount A when: B is `..` or starts with `../` → no; B equals A → yes; A empty → yes; else B starts with A + `/`.

`mount(path, realPath, readOnly, label, spaceLimit)`:
- Real path must exist, else `No such path`.
- Path after sanitizing containing `..`: `Cannot mount below the root`.
- An existing mount at the path is replaced.

`romMount(staticDir, jar)`: once per process (static). If the ROM folder under `mods/ComputerCraft/lua/rom` exists and a jar is given: a priority mount (folder first, then the jar). Jar only: a jar mount at `lua/rom/`. Neither jar nor folder: error `Unable to mount virtual filesystem. Please ensure you have installed ComputerCraft correctly.` Folder only: a read-only folder mount. The ROM is always read-only.

`unmount(path)`: removes that mount. `unload()`: unmounts all, root too.

`copy` and `move` checks are listed under fs. Copy of a directory: creates destination first, then copies each child (recursion). File copy: size check against destination free space (`Copy failed.` if bigger, unless free space is unlimited); byte-by-byte copy; any IO exception: `Copy failed.`.

## FileMount (`FileMount`): read-write folders (root drive, save dirs)

Constructor: location, real folder, read-only flag, label, space limit (0 or less means no limit: stored as -1), root flag.
Name and parent come from the location.

Space:
- Used space: sum over files under the folder: each file counts max(name length + file length, 512). Each sub-folder counts 512, plus its contents. The folder itself is not counted.
- Free space: read-only mount: 0. No limit: -1 (unlimited). Else limit - used - bytes written to currently open handles but not yet closed; never below 0.
- Size of a path (`getSize`): folder = 512; file = max(name length + file length, 512). Missing: `No such file`.

Rules:
- Mount location itself is always read-only (`isReadOnly` true for the location path).
- `exists`: for the root only: the location path counts as existing even if the real folder is missing.
- `list`: existing folder: names of children that exist. Not a folder: root mount gives an empty list; any other mount gives `Not a directory`. (A missing folder on a non-root mount also gives `Not a directory`.)
- `isDirectory`: same root rule as exists.
- `makeDir(path)`: no-op on the location itself. Read-only: `Access denied`. Exists and is a file: `File exists`. Exists as folder: nothing. Missing: free space (if limited) minus 512 below zero → `Not enough space to create directory`; create folders; failure: `Access denied`.
- `delete(path)`: read-only (including the location): `Access denied`. Missing: nothing. Otherwise recursive delete; any failed delete: `Access denied`.
- `openForRead(path)`: 128 open handles per mount (`Too many open file handles.`). Opening a missing file gives `It doesn't matter what we throw here.` (the text is in the code; `fs.open` hides it).
- `openForWrite(path, append)` and binary: read-only: `Access denied`; 128 handles limit; root folder created if missing; new file (not existing yet) needs 512 bytes free (if limited): `Not enough space to create file`.
- Writes: each byte or text write needs its length free (if limited), else IO error `Not enough space to write to file`. Text write with newline also counts the host line separator. Unwritten bytes add to the open-handle total until the handle closes.
- Unmount closes all open handles.
- `FileMount#move` exists but `FileSystem` does not use it (copy then delete is used).

## JarMount (`JarMount`): read-only view of a folder inside a jar

Constructor: jar must exist and be a file (`File doesn't exist`); cannot be read as zip: `Error loading zip file`; the folder entry path is not in the zip: `Path doesn't exist inside zip file`. Builds a tree of entries under that path (entries seen before the folder entry itself are skipped).

- Every write operation: `Access Denied` (capital D here; `FileSystem` checks read-only first, so users see `Access denied`).
- `isReadOnly`: always true. Used space 0. Free space 0.
- `getSize(path)`: missing: `File does not exist`. Folder entries 0 at the top; a file entry is max(entry size, 512); entries below the top are max(entry size + name length, 512).
- `list(path)`: names of children for a folder; null for a file or missing path (then `FileSystem.list` fails with a null pointer; the Lua error text is null).
- `exists(path)`: tree lookup.
- `isDirectory(path)`: missing: `Invalid File`.
- `openForRead(path)`: missing: `File does not exist`. Text read via the class-path resource at `/` + the full path inside the jar. No handle limit. `readLine()` only; `close()`.
- `openForBinaryRead(path)`: same, `read()` per byte, `close()`.
- `unmount`: nothing.

## HTTP request class (`HTTPRequest`)

Covered in the http section above. Summary: thread per request; text body; no timeouts; errors and cancel as stated.

## Not read

- `IComputerEnvironment` (isColour, getTimeOfDay, getDay, setLabel, getLabel, getSaveDir, getStaticDir, getComputerSpaceLimit, isHTTPEnabled): NOT READ except where named above.
- `HTTPRequestException`, `FileSystemException`, `IMountable`, `IMountedFile*`, `ILuaAPI`, `ILuaObject`, `PriorityMount`: NOT READ (message handling assumed to be the given text).
- `dan200.computer.api.IPeripheral`, `IComputerAccess`, `IHostedPeripheral`: NOT READ (only the calls used here are known).
- Tick length: NOT READ (dt is passed by the caller; timer and clock use seconds of dt).
- The `u.a` printable set in core.md and the line separator used by `writeLine`: the host line separator is what the code uses; the port must choose one.
- `colors` table and the English colour names: NOT READ (in the Lua ROM, not in these files).

## UNSURE

- Exact luaj error prefixing (position info) on every error above.
- Whether `fs.list` on a JAR file is reachable from the ROM at all.
- Whether the `os.time` units match the environment's (NOT READ).

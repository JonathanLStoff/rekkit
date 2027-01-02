# ComputerCraft 1.5 (Minecraft 1.4.7): bios.lua and rom/apis

Source: `assets/extracted/computercraft_lua/lua/bios.lua` (533 lines, all read) and `lua/rom/apis/*` (all read, except `rom/help`, skipped as asked). Lua 5.1 with the CC natives. Everything here is behaviour to rebuild in our own Lua; no code is copied.

Tags: `bios.lua:<line>` gives where a group starts.

## bios.lua, in order

- Lines 2-93 are inside a `--[[ ... ]]` block: the safe `xpcall`, `pcall`, `pairs`, `ipairs`, `coroutine.wrap` and `string.gmatch` replacements are COMMENTED OUT. They are not active. The natives stay. (UNSURE whether this is intended; the port should keep the natives.)
- `bios.lua:96` `setmetatable` wrapper: saves the native. If the metatable is a table whose `__index` is a table, `__index` becomes a function that looks the key up in that table. Same for `__newindex` (a table becomes a function that stores into it). Then calls the native.
- `bios.lua:112` `os.version()`: returns `"TurtleOS 1.5"` if the global `turtle` exists, else `"CraftOS 1.5"`.
- `bios.lua:119` `os.pullEventRaw(filter)`: `coroutine.yield(filter)`.
- `bios.lua:123` `os.pullEvent(filter)`: pulls raw. If the event name is `"terminate"`, raises `error("Terminated", 0)`. Else returns all event values.
- `bios.lua:132` `sleep(t)`: starts timer `os.startTimer(t)`, then waits for a `"timer"` event whose id matches.
- `bios.lua:139` `write(text)`: word wrap to the terminal width. Per loop:
  - leading spaces/tabs: written as-is, cursor re-read.
  - `\n`: newline.
  - a word (no space/tab/newline): if longer than the width, written in chunks, breaking to a new line whenever the cursor x is past the width. Else if `x + len - 1 > width`, newline first, then write the word.
  - newline: if `y+1 <= height` move to `(1, y+1)`, else move to `(1, height)` and `term.scroll(1)`.
  - Returns the number of line advances (newlines and wraps).
- `bios.lua:199` `print(...)`: `write(tostring(v))` for each argument (no separator), then `write("\n")`. Returns the line count.
- `bios.lua:208` `printError(...)`: if `term.isColour()`, text colour red. `print(...)`. Text colour white.
- `bios.lua:216` `read(replaceChar, history)` (line editor):
  - Cursor blink on. Replace char = first char of arg, if given.
  - Starts at the current cursor; `redraw` writes the buffer from the start cell, or the replace char repeated for each character. Horizontal scroll when the cursor passes the right edge.
  - `char`: insert at cursor, cursor +1.
  - `enter`: finish.
  - `left` / `right`: move one char within the line (not past ends).
  - `up` / `down` (only with a history table): blank the line, then up: if no history position, go to the last entry; else step back (not below 1). Down: at the last entry go to "no position" (empty line); else step forward. Entry shown with cursor at end; no position = empty line, cursor 0.
  - `backspace`: delete char before cursor (no-op at start).
  - `home`: cursor 0. `end`: cursor at end. `delete`: delete char at cursor.
  - Other keys do nothing. No tab completion.
  - On finish: blink off, cursor to `(width+1, startY)`, `print()` (newline), returns the line. read() does NOT add to history; the shell does.
- `bios.lua:335` `loadfile(path)`: opens for read. Missing file returns `nil, "File not found"`. Else compiles the contents with chunk name = file name. Returns the function, or nil and the compile error.
- `bios.lua:345` `dofile(path)`: loadfile; on success set the function's env to the caller's env (`getfenv(2)`) and call it. On failure `error(err, 2)`.
- `bios.lua:356` `os.run(env, path, ...)`:
  - loadfile fails: print the error via printError if non-empty, return false.
  - Else sets `env`'s metatable to `{__index = _G}`, sets the function env to `env`, runs it under pcall with the args.
  - Error (non-empty): printError(err), return false. Success: return true.
- `bios.lua:381` `getmetatable(x)`: a string argument raises `error("Attempt to access string metatable", 2)` and returns nil. Else native.
- `bios.lua:393` `os.loadAPI(path)`:
  - name = file name. If that name is already loading: printError `"API <name> is already being loaded"`, return false.
  - Marks loading. Runs the file in a new env (`{}` with `__index = _G`). Compile error: printError, clear the flag, return false.
  - Copies every key of the env into a new table; sets global `<name>` to that table; clears the flag; returns true.
  - Note: a runtime error inside the API file is NOT caught; the loading flag stays set.
- `bios.lua:423` `os.unloadAPI(name)`: if name is not `_G` and the global is a table, set the global to nil.
- `bios.lua:429` `os.sleep(t)`: `sleep(t)`.
- `bios.lua:433` `os.shutdown()`: native shutdown, then yields forever. `bios.lua:441` `os.reboot()`: same with native reboot.
- `bios.lua:450` HTTP (only if `http` exists):
  - `wrapRequest(url, post)`: `http.request(url, post)`, then waits for `http_success` (returns param2, the handle) or `http_failure` (returns nil) with param1 == url. Other events ignored.
  - `http.get(url)` = wrapRequest(url, nil). `http.post(url, body)` = wrapRequest(url, body or "").
- `bios.lua:473` `peripheral.wrap(side)`: if present, a table with one function per method from `peripheral.getMethods(side)`; each calls `peripheral.call(side, method, ...)`. Not present: nil.
- `bios.lua:488` API loading: `fs.list("rom/apis")` in its order. Skip names starting with `.`, skip directories, `os.loadAPI` each. If `turtle`: same for `rom/apis/turtle`. (Order of fs.list: UNSURE, not sorted.)
- `bios.lua:511` start-up:
  - pcall around `parallel.waitForAny(shell, rednet.run)`: the first runs `os.run({}, "rom/programs/shell")`, the second `rednet.run()`. waitForAny returns when either ends.
  - Shell or rednet error: printError(err).
  - Then (always, after a normal or error exit): cursor blink off, print `"Press any key to continue"`, wait for a `key` event.
  - Then `os.shutdown()`.

Note on start-up order: rom/startup runs inside the shell (see programs.md), not here.

## rom/apis

Each file loads as a global table named after its file (`colors`, `colours`, `disk`, `gps`, `io`, `keys`, `paintutils`, `parallel`, `rednet`, `term`, `textutils`, `vector`, `help`, and `turtle` on turtles).

### colors
Constants (value = bit): white 1, orange 2, magenta 4, lightBlue 8, yellow 16, lime 32, pink 64, gray 128, lightGray 256, cyan 512, purple 1024, blue 2048, brown 4096, green 8192, red 16384, black 32768.
- `combine(...)`: bitwise OR of all args (0 for none).
- `subtract(colors, ...)`: colors AND NOT each arg.
- `test(colors, color)`: `(colors AND color) == color`, boolean.

### colours
Runs `colors` and copies all its keys. Then: `gray` removed, `grey` = gray; `lightGray` removed, `lightGrey` = lightGray. So it has the same values plus combine/subtract/test and the grey spellings.

### disk
Every function first checks `peripheral.getType(side) == "drive"`. Not a drive: return the default silently (no error).
- `isPresent(side)`: `isDiskPresent`; default false.
- `getLabel(side)`: `getDiskLabel`; default nil.
- `setLabel(side, label)`: `setDiskLabel(label)`.
- `hasData(side)`: `hasData`; default false.
- `getMountPath(side)`: `getMountPath`; default nil.
- `hasAudio(side)`: `hasAudio`; default false.
- `getAudioTitle(side)`: `getAudioTitle`; default nil.
- `playAudio(side)`: `playAudio`.
- `stopAudio(side)`: no side: for each side in `redstone.getSides()` call stopAudio(side). With side: `stopAudio` if drive.
- `eject(side)`: `ejectDisk`.
- `getID(side)`: `getDiskID`; default nil.

### io
- `read(fmt)`: fmt given and not `"*l"` raises `"Unsupported format"`. Else `_G.read()`.
- `write(text)`: `_G.write(text)`.
- `type(h)`: a table with `bFileHandle == true` gives `"closed file"` if `bClosed` else `"file"`. Anything else nil.
- `open(path, mode)`: mode default `"r"`. `fs.open` nil gives nil.
  - `"r"`: handle with `close`, `read(fmt)` (`"*l"` = readLine, `"*a"` = readAll, other raises "Unsupported format"), `lines()` iterator (closes the file and sets bClosed at end).
  - `"w"` / `"a"`: `close`, `write(text)`, `flush`.
  - `"rb"`: `close`, `read()` (one byte).
  - `"wb"` / `"ab"`: `close`, `write(number)`, `flush`.
  - Any other mode: closes file, raises `"Unsupported mode"`.

### keys
Key codes: the table index is the code (1-based as written). Names (code: name), nil slots omitted:
2 one, 3 two, 4 three, 5 four, 6 five, 7 six, 8 seven, 9 eight, 10 nine, 11 zero, 12 minus, 13 equals, 14 backspace, 15 tab, 16 q, 17 w, 18 e, 19 r, 20 t, 21 y, 22 u, 23 i, 24 o, 25 p, 26 leftBracket, 27 rightBracket, 28 enter, 29 leftCtrl, 30 a, 31 s, 32 d, 33 f, 34 g, 35 h, 36 j, 37 k, 38 l, 39 semiColon, 40 apostrophe, 41 grave, 42 leftShift, 43 backslash, 44 z, 45 x, 46 c, 47 v, 48 b, 49 n, 50 m, 51 comma, 52 period, 53 slash, 54 rightShift, 55 multiply, 56 leftAlt, 57 space, 58 capsLock, 59 f1, 60 f2, 61 f3, 62 f4, 63 f5, 64 f6, 65 f7, 66 f8, 67 f9, 68 f10, 69 numLock, 70 scollLock (spelling as in source), 71 numPad7, 72 numPad8, 73 numPad9, 74 numPadSubtract, 75 numPad4, 76 numPad5, 77 numPad6, 78 numPadAdd, 79 numPad1, 80 numPad2, 81 numPad3, 82 numPad0, 83 numPadDecimal, 87 f11, 88 f12, 100 f13, 101 f14, 102 f15, 112 kana, 121 convert, 123 noconvert, 125 yen, 141 numPadEquals, 144 cimcumflex, 145 at, 146 colon, 147 underscore, 148 kanji, 149 stop, 150 ax, 152 numPadEnter, 153 rightCtrl, 179 numPadComma, 181 numPadDivide, 184 rightAlt, 197 pause, 199 home, 200 up, 201 pageUp, 203 left, 205 right, 207 end, 208 down, 209 pageDown, 210 insert, 211 delete.
- `keys["return"]` = enter.
- `getName(code)`: the name or nil.
- Note: numPadEnter is 152 in this file (Minecraft's own code differs); port must match this file.

### paintutils
- Colour lookup: byte of `0`-`9`,`a`-`f` maps to 2^(n-1) (0 = 1 ... f = 32768). Any other char: 0 / transparent.
- `loadImage(path)`: missing: nil. Else each line is a row of colour values (char by char, unknown = 0).
- `drawPixel(x, y, colour)`: if colour, set background; write one space at (x, y).
- `drawLine(x1, y1, x2, y2, colour)`: floor all; sets background if colour. Same point: one pixel. Else takes the endpoint with the smaller x as min. If x-span > |y-span|: step x, y accumulates slope, rounded. Else step y (up or down), x accumulates, rounded. (Source leaves minY/maxX/maxY as globals.)
- `drawImage(img, x, y)`: each cell > 0: set background to that colour, draw one space at (x + col - 1, y + row - 1). Cell 0 skipped.

### parallel
- Internal: `create(...)` makes a coroutine per function argument.
- `runUntilLimit(routines, limit)`: loop: each live routine not filtered out (filter nil, equal to event name, or event is `"terminate"`) is resumed with the event; resume error is re-raised; its yield value becomes its filter. When a routine dies it is removed; once living <= limit, returns its index. Then pulls the next event raw (`os.pullEventRaw()`) and repeats.
- `waitForAny(...)`: returns index of the first routine to finish.
- `waitForAll(...)`: runs until all finish. Returns nothing.

### rednet
- Channels: broadcast 65535. (GPS channel lives in `gps`.)
- Valid sides = `rs.getSides()`.
- `open(side)`, `close(side)`, `isOpen(side)`: non-string arg raises `"string expected"`; not a valid side raises `"Invalid side"`; no modem on side raises `"No modem on <side> side"` (isOpen returns false instead). open/close call `open`/`close` on the modem for `os.getComputerID()` and for broadcast. isOpen returns both checks ANDed.
- `send(recipient, message)`: first side where `isOpen` is true: `transmit(recipient, computerID, message)`; return. None: raises `"No open sides"`.
- `broadcast(message)`: `send(65535, message)`.
- `receive(timeout)`: with timeout starts a timer; waits for `rednet_message` (returns sender, message, distance) or the matching timer (returns nil). No timeout: waits for `rednet_message` only.
- `run()`: raises `"rednet is already running"` if running. Loop: raw `modem_message` (side, channel, replyChannel, message, distance). If side is open and channel is our id or broadcast: queues `rednet_message` with (replyChannel, message, distance). No stop function.

### term
- `native = term.native or term`. Every native function is wrapped to call the current redirect target.
- `redirect(obj)`: `obj` nil or not a table raises `"Invalid redirect object"`. For each native function name missing from `obj`, installs a stub that calls `term.restore()` and raises `"Redirect object is missing method <name>. Restoring."`. Pushes the old target; target = obj.
- `restore()`: pops to the previous target if any.
- Exposed as the `term` global table.

### textutils
- `slowWrite(text, rate)`: rate default 20; rate < 0 raises `"rate must be positive"`. Per char: set cursor back to the start, sleep 1/rate, write the prefix so far, re-read cursor for wrapped lines.
- `slowPrint(text, rate)`: slowWrite, then print().
- `formatTime(t, twentyFour)`: not 24h: "PM" if t >= 12 else "AM"; t >= 13 subtracts 12. Hour = floor(t); minute = floor(frac * 60). Output `"%d:%02d %s"` (12h) or `"%d:%02d"` (24h).
- Paged scroll: on each scroll line, if free lines (default 0) are used up: at the bottom row print `"Press any key to continue"`, wait for a `key` event, clear that line. Else one free line is used.
- `pagedPrint(text, freeLines)`: swaps term.scroll for the paged one, prints, restores (re-raises errors). Returns print's count.
- `tabulateCommon(paged, ...)`: args are tables (lists of strings) or numbers (a number sets text colour). Column width = max(len + 1, width/8). Columns = floor(width / colWidth). Items fill row by row, each column at `1 + (col-1) * (width / cols)`. Paged: when lines used >= height - 3, calls `pagedPrint()` with no text (this prints the text `nil`; source bug). Each list ends with a newline.
- `tabulate(...)`: not paged. `pagedTabulate(...)`: paged.
- `serialize(t)`: tables as `{[k]=v,...}`; strings `%q`; numbers, booleans, nil via tostring. A table seen once (even if not recursive) raises `"Cannot serialize table with recursive entries"`. Other types raise `"Cannot serialize type <type>"`.
- `unserialize(s)`: loadstring of `"return " .. s` with env `{}`. Compile fails: returns s unchanged. Else returns the value (runtime errors not caught).
- `urlEncode(s)`: nil stays nil. `\n` becomes `\r\n`; each char that is not alnum and not space becomes `%XX` (uppercase hex); space becomes `+`.

### vector
- `new(x, y, z)`: defaults 0. Metatable: methods add, sub, mul (scalar), dot, cross, length, normalize (mul by 1/length, no zero check), round (floor(v + 0.5) each axis), tostring (`x,y,z`).
- Metamethods: `__add`, `__sub`, `__mul` (vector * scalar), `__unm` (times -1), `__tostring`.
- Source bug to decide on in the port: `add`, `sub` and `cross` call `vector.new`, but the local table `vector` has no `new` key (`new` is a separate global). As written they raise a call-on-nil error. Other methods are fine.

### gps
- `CHANNEL_GPS` = 65534.
- `locate(timeout, debug)`: timeout default 2. debug prints `"Finding position..."` first.
  - Finds the first modem side in `rs.getSides()`. None: return nil (no message).
  - Opens channel `getComputerID()` if not open (closes it again at the end if it opened it).
  - Sends `transmit(65534, computerID, "PING")`.
  - Waits for `modem_message` on that side, on our id, reply channel 65534. Message unserialised; must be a table of length 3 (x, y, z). Each fix = position + distance. debug prints `"<distance> metres from <x,y,z>"`.
  - At 3 fixes: first time `trilaterate(f1, f2, last)` (two candidate points or one); later `narrow(pos1, pos2, last)`. Stops when exactly one position remains.
  - Timer event matching the timeout: stop.
  - Result: two candidates: debug `"Ambiguous position"` and `"Could be x,y,z or x,y,z"`, return nil. One: debug `"Position is x,y,z"`, return x, y, z. None: debug `"Could not determine position"`, return nil.
- `narrow(p1, p2, fix)`: compares each candidate's distance error to fix.distance. If the two errors differ by less than 0.05: keep both. Else keep the closer one, rounded.
- `trilaterate(A, B, C)`: standard three-sphere intersection with the sphere positions in vectors; returns rounded candidates, or nil when the three centres are collinear (dot > 0.999). Two results if the sphere intersection has two points that round apart.

### help
- `path()` / `setPath(p)`: default `"/rom/help"`. Path is split on `:`.
- `lookup(topic)`: first path entry where `fs.combine(entry, topic)` exists and is not a directory. Else nil.
- `topics()`: sorted, de-duplicated file names (not dot-files, not dirs) from all path entries.

### turtle (rom/apis/turtle/turtle)
- Errors `"Cannot load turtle API on computer"` if no `turtle` global.
- `waitForResponse(id)`: waits for `turtle_response` with that id; returns its success.
- Wrapper for each native command: call native; id -1 returns false; else waitForResponse(id).
- Not wrapped (direct): `getItemCount`, `getItemSpace`, `getFuelLevel`.
- `craft` (optional): if a workbench is on `left`, `craft` = `peripheral.call("left", "craft", ...)` plus waitForResponse. Else `right`: same. Neither: the wrapped native stays (UNSURE whether the native exists).

## Global function list after boot (for the port's API surface)

Lua globals added by bios: `write`, `print`, `printError`, `read`, `sleep`, `loadfile`, `dofile`, `getmetatable`, `setmetatable` (wrapped), `os.version`, `os.pullEvent`, `os.pullEventRaw`, `os.run`, `os.loadAPI`, `os.unloadAPI`, `os.sleep`, `os.shutdown`, `os.reboot`, `http.get`, `http.post` (if http), `peripheral.wrap`. Plus the API globals above.

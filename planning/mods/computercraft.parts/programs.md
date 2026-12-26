# ComputerCraft 1.5: rom/startup, shell and programs

Source: `assets/extracted/computercraft_lua/lua/rom/` (startup, programs/*, programs/turtle/*, programs/computer/*, programs/http/*, programs/color/*, programs/secret/*). Behaviour only; write our own Lua. `chat` is NOT in rom/programs (no such file in the extract). `rom/help` text not read (skipped as asked). Games read in part (see end).

## Start-up order

1. bios.lua runs `rom/programs/shell` in a shared coroutine with rednet.run (see bios_apis.md).
2. Shell (top level) prints `os.version()` in the prompt colour (yellow on colour, white otherwise), white text after.
3. Runs `/rom/startup` if it resolves.
4. Runs `/startup` if it resolves; else the first disk (scanned over `redstone.getSides()`, in pairs order) that is present with data and has `startup` in its mount path. Disk startup wins over root startup when found (the loop overwrites the choice and breaks).
5. Any command-line args to the shell run once.
6. Prompt loop until `shell.exit`.
7. On exit: runs `shutdown` if it resolves, then `os.shutdown()`.

## rom/startup

- Path = `.:/rom/programs` + `:/rom/programs/turtle` (turtle) or `:/rom/programs/computer` (computer) + `:/rom/programs/http` (if http) + `:/rom/programs/color` (if colour terminal).
- `help.setPath("/rom/help")`.
- Aliases: `ls` -> `list`, `dir` -> `list`, `cp` -> `copy`, `mv` -> `move`, `rm` -> `delete`.
- Runs every non-dot, non-directory file in `/rom/autorun` (sorted) if the folder exists. Each via `shell.run("/rom/autorun/<file>")`.

## rom/programs/shell (the shell)

- Prompt: `<dir>> ` written in prompt colour (yellow on colour, white otherwise), then text white. Background black. Dir starts as `""` (so prompt is `> `).
- Reads the line with `read(nil, history)`. Every line (including empty) goes into history.
- Line split on spaces and tabs. First word = command, rest = args. Empty line: nothing.
- Run: resolve the program. Found: push on a stack, `os.run(env, path, args...)`, pop, return result. Not found: printError `"No such program"`, return false.
- Exposed shell API (passed to child programs as the global `shell`): `run(...)` (args joined by spaces, then as a line), `exit()`, `dir()`, `setDir(d)`, `path()`, `setPath(p)`, `resolve(p)` (leading `/` or `\` = absolute, else relative to dir), `resolveProgram(cmd)`, `programs(includeHidden)` (sorted file names on the path, dot-files only if flag), `getRunningProgram()`, `setAlias(name, prog)`, `clearAlias(name)`, `aliases()` (copy).
- `resolveProgram(cmd)`: alias substitution first (replaces the command word only, no splitting). Absolute path: must exist and not be a directory. Else each path entry (split on `:`), resolved against the shell dir, then `combine(entry, cmd)`; first existing non-directory file wins. No match: nil.
- Search path order is set by rom/startup (see above). Relative path entries like `.` resolve against the shell dir.

## Aliases and search paths (summary)

- Aliases: ls, dir (list), cp (copy), mv (move), rm (delete). Set in rom/startup.
- Path: `.` then `/rom/programs`, then `/rom/programs/computer` or `/rom/programs/turtle`, then `/rom/programs/http` if http, then `/rom/programs/color` if colour.
- Name clash: `gps` exists as both a program (`rom/programs/gps`) and an API (`rom/apis/gps`). The program wins on the command line.
- Programs not on the path: `rom/programs/secret/alongtimeago` (only by path); `rom/programs/color/paint` (colour only); `rom/programs/http/pastebin` (http only); turtle programs only on turtles.

## Top-level programs (rom/programs)

- **alias** `alias [name] [program]`
  - More than 2 args: `Usage: alias <alias> <program>`.
  - 2 args: set alias. 1 arg: clear alias. 0 args: list alias names only (sorted), `textutils.pagedTabulate`.
- **apis**: lists every global table name (plus `shell`), sorted, `pagedTabulate`. No args.
- **cd** `cd <path>`: no args: `Usage: cd <path>`. Not a directory: `Not a directory`. Else sets dir. No output on success. (The `term.clear` / cursor (1,1) lines at the end of the file belong to the `clear` program.)
- **clear**: `term.clear()` then cursor to (1, 1).
- **copy** (cp) `copy <src> <dest>`: fewer than 2 args: `Usage: cp <source> <destination>`. Dest is an existing directory: copy into it under the source name. `fs.copy`. No output.
- **delete** (rm) `delete <path>`: no args: `Usage: rm <path>`. `fs.delete`. No output.
- **dj** `dj play [side]` / `dj stop`:
  - More than 2 args, or unknown command: `Usages:` / `dj play` / `dj play <side>` / `dj stop` (lines).
  - `stop`: `disk.stopAudio()` (all drives).
  - `play` / no command: with a side, if disk present and has audio: `Playing <title>` and playAudio. Else `No Music Disc in <side> disk drive`. No side: random one of the drives with audio; none: `No Music Discs in attached disk drives`.
- **drive** `drive [path]`: default current dir. Exists: prints `fs.getDrive(path)`. Else `No such path`.
- **eject** `eject <side>`: no args: `Usage: eject <drive>`. Nothing: `Nothing in <side> drive`. Else `disk.eject`, then `shell.exit()` (ends the running shell; at top level that leads to the shutdown path).
- **exit**: `shell.exit()`.
- **gps** `gps host` / `gps host <x> <y> <z>` / `gps locate`:
  - No args or other: usage lines `Usages:`, `gps host`, `gps host <x> <y> <z>`, `gps locate`.
  - `locate`: `gps.locate(2, true)` (prints the debug lines from the API).
  - `host`: first modem side; none: `No modem attached`. Opens GPS channel 65534 if not open (`Opening GPS channel on <side> modem`; closed at the end with `Closing GPS channel`).
    - With 3 numeric args (4 words total): position is those (non-numbers: usage). Prints `Position is x,y,z`.
    - Else `gps.locate(2, true)`. Nil: `Run "gps host <x> <y> <z>" to set position manually`, close channel, return.
    - `Serving GPS requests. Press Q to quit`. Each PING on channel 65534 gets a reply with the serialised position. Count line `<n> GPS Requests served`; after the first, cursor is moved up a line and the line rewritten.
    - Q key: then waits for the next `char` event, then stops.
- **help** `help [topic]`: default topic `intro`. `index`: `Help topics availiable:` (typo in source) then paged list of topics, return. Else lookup: found: prints each line through `pagedPrint` with (height - 3) free lines. Missing: `No help available`.
- **id** `id [side]`: no side: `This is computer #<id>`, and if labelled: `This computer is labelled "<label>"`. Side: no data: `No disk in <side> disk drive`. Else `The disk is #<diskID>` and, if labelled, `The disk is labelled "<label>"`.
- **label** `label get|set|clear [drive] [text]`:
  - No args or unknown command: usage lines `Usages:`, `label get`, `label set <text>`, `label clear`, `label get <drive>`, `label set <drive> <text>`, `label clear <drive>`.
  - 2+ args: 2nd arg is a drive only if it is a valid side (`rs.getSides()`); else computer.
  - Drive with no disk data: `No disk in <drive> drive`.
  - `get`: drive: `Disk label is "<label>"` or `No Disk label`. Computer: `Computer label is "<label>"` or `No Computer label`.
  - `set` / `clear`: set text = remaining words, each followed by a space (trailing space kept). Clear or no text: nil.
    - Drive: set/clear label; `Disk label set to "<label>"` or `Disk label cleared`.
    - Computer: `os.setComputerLabel`; `Computer label set to "<label>"` or `Computer label cleared`.
- **list** (ls, dir) `list [path]`: default current dir. Dot-files hidden. Dirs first then files, each sorted. Colour: dirs in lime, files in white (via `pagedTabulate(colors.lime, dirs, colours.white, files)`). Mono: plain `pagedTabulate(dirs, files)`.
- **lua** `lua`:
  - Any arg: `This is an interactive Lua prompt.` / `To run a lua program, just type its name.` and return.
  - Else: header (yellow on colour) `Interactive Lua prompt.` and `Call exit() to exit.`, white text.
  - Prompt `lua> ` (default colour), read with history.
  - Expression first: if `return <line>` compiles, it is used and its results are printed (one per line, `tostring`). Statements (no expression) run without printing results.
  - Env: `exit` function (stops the loop); reads globals from the program env.
  - Runtime error: printError(message). Compile error: printError(compile error).
- **mkdir** `mkdir <path>`: no args: `Usage: mkdir <path>`. `fs.makeDir`. No output.
- **monitor** `monitor <side> <program> [args]`:
  - Fewer than 2 args: `Usage: monitor <side> <program> <arguments>`.
  - Side not a monitor: `No monitor on <side> side`. Program not found: `No such program: <name>`.
  - Prints `Running <program> on <side> monitor`. Redirects term to the monitor. Runs the program in a coroutine.
  - Monitor touch on that side is passed to the program as a `mouse_click` (button 1, x, y).
  - Errors: printError. Always `term.restore()` at the end.
- **move** (mv) `move <src> <dest>`: fewer than 2 args: `Usage: mv <source> <destination>`. Dest is a dir: move into it. `fs.move`.
- **programs** `programs [all]`: lists program names on the path (sorted); `all` includes dot-files. `pagedTabulate`.
- **reboot**: yellow `Goodbye` (colour), white text, sleep 1, `os.reboot()`.
- **shutdown**: yellow `Goodbye`, white, sleep 1, `os.shutdown()`. (Shutdown runs at the end of the top-level shell too.)
- **redprobe**:
  - `Redstone inputs: ` (trailing space). Lists active sides separated by `, ` then `.`; none: `None.`
  - If any side has bundled input > 0: blank line, `Bundled inputs:`, then per side: `<side> = <value> (` then each colour name (from `colors`, in pairs order: UNSURE) that is set, joined by ` + ` in its colour (on colour), then `)`.
- **redpulse** `redpulse <side> [count] [period]`: no side: `Usage: redpulse <side> <count> <period>`. Count default 1; period default 0.5 s. Each pulse: output on, sleep period/2, output off, sleep period/2.
- **redset** `redset <side> <true/false>` / `<number>` / `<colour> <true/false>`:
  - 0 or more than 3 args, or 1 arg: usage lines `Usages:`, `redset <side> <true/false>`, `redset <side> <number>`, `redset <side> <color> <true/false>`.
  - 2 args: number: bundled output = number. true/false: plain output. Else `Value must be a number or true/false`.
  - 3 args: colour name (`colors` or `colours`) that is a number, else `No such color`. Value true: OR into bundled output; false: AND NOT. Else `Value must be true/false`.
- **rename**: `shell.run("move", args...)`.
- **time**: `The time is <formatTime(os.time(), false)> on Day <os.day()>`.
- **type** `type <path>`: no args: `Usage: type <path>`. Missing: `No such path`. Dir: `directory`. Else `file`.

## Program details for the rebuild

### edit `edit <path>`

- No arg: `Usage: edit <path>`. Path is a directory: `Cannot edit a directory.` and return.
- Read-only = `fs.isReadOnly(path)`.
- Colours (colour): background black, text white, highlight yellow, keyword yellow, comment lime, string red. Mono: all white.
- Text area: rows 1 to h-1, full width. Status row = h.
- Load: file lines into a table; missing file or empty file: one empty line.
- Save: creates missing parent dir; writes each line followed by `\n`. Errors: returns false, status shows error.
- Syntax highlight (per line, left to right):
  - `--[[ ... ]]` comment; `--` to end of line comment (lime).
  - `"..."` and `'...'` strings (red, with `\` escape skipping).
  - `[[ ... ]]` string.
  - identifiers `[%w_]+`: keyword colour if in the list, else text colour.
  - Keywords: and, break, do, else, elseif, end, false, for, function, if, in, local, nil, not, or, repeat, return, then, true, until, while.
  - Any other single char: text colour.
- Status row (menu closed): `Press Ctrl to access menu` in highlight colour. Right side: `Ln <y>` (highlight) and the number (text colour).
- Menu (Ctrl, left or right): status row shows ` Save  Exit  Print ` in lightGrey background. Selected item wrapped in `[` `]` (highlight). Keys: left / right move the selection (wrapping); Enter activates; first letter (s, e, p, any case) activates directly; Ctrl again hides the menu (cursor blink back on).
- Menu actions:
  - Save: read-only: `Access denied`. Ok: `Saved to <path>`. Fail: `Error saving to <path>`.
  - Exit: quit (clears screen, cursor blink off, cursor (1, 1)).
  - Print: no printer on any side: `No printer attached`. Ink < 1: `Printer out of ink`. Paper < 1: `Printer out of paper`. Pages: page title = file name (page n after the first). Full output tray / ink / paper while printing: `Printer output tray full, please empty`, `Printer out of ink, please refill`, `Printer out of paper, please refill`; retry every 0.5 s. Done: `Printed 1 Page` or `Printed <n> Pages`.
- Editing keys (not in menu):
  - up / down: move line (clamped), cursor column clamped to line length + 1.
  - left / right: move within line; at line ends wrap to previous/next line.
  - home / end: start / end of line.
  - pageUp / pageDown: jump by (terminal height - 1) lines.
  - tab: prepends two spaces to the current line (not at cursor), cursor +2.
  - enter: splits line at cursor; the new line gets the same leading spaces as the current line.
  - backspace: delete char before cursor; at column 1 joins with the previous line.
  - delete: delete char at cursor; at line end joins with the next line.
  - char: insert at cursor.
- Mouse: left click (button 1) moves cursor inside the text area. Scroll wheel scrolls the view one line (no cursor move). Scrolling is kept so the cursor stays visible.
- Quirks in source: `setLeftStatus` is an empty function; `stringColour` is a global.

### paint `paint <path>` (colour computers only)

- Mono: `Requires an Advanced Computer` and return.
- No arg: `Usage: paint <path>`. Directory: `Cannot edit a directory.`.
- Canvas: width w-2 columns, rows 1..h-1. Footer row h, background lightGrey, text white, shows `Press Ctrl to access menu` (then status messages).
- Palette sidebar: columns w-1 and w.
  - Rows 1-16: one colour each (2^(row-1)), 2 chars wide. Row 17 `XX` (clear / transparent). Row 18: left colour (column w-1) and right colour (column w); a colour not set shows `X`.
  - Rows 20 to h-1: lightGrey padding.
- Defaults: left colour black (32768), right colour white (1). Canvas background white.
- Mouse:
  - Click or drag in palette (rows 1-17, columns w-1 and up): click only (not drag). Button 1 sets left colour, button 2 right colour; row 17 sets that to nil (transparent).
  - Click or drag on canvas (columns < w-1, row <= h-1): paints with left colour (button 1) or right colour (button 2); nil paints transparent.
- Cell draw: colour set = background colour, one space. Transparent = white background; lightGrey `-` if either selected colour is nil, else a space.
- Ctrl (left or right) opens the menu: row h, lightGrey background, text ` Save  Exit ` with the selected item in `[ ]` (yellow). Keys: `s` = Save, `e` = Exit, left/right move selection (right wraps; left stops at first), Enter selects. Left Ctrl closes the menu (source checks `keys == keys.rightCtrl`, a bug, so right Ctrl does not close).
- Menu actions:
  - Save: read-only: footer `Access Denied`, menu closes. Ok: `Saved to <path>`; fail: `Error saving to <path>`. Menu closes.
  - Exit: program ends; screen cleared, black background, white text, cursor (1, 1).
- File format (save): one row per canvas row (h-1 rows, w-2 chars each), each row ends in `\n`. Colour cell = hex digit `0`-`9`, `a`-`f` (the index of the power of 2, 1-based); nil or invalid = space. Directory created if missing.
- Load: each file line's chars (up to w-2) map back: hex digit = colour; any other char = transparent. Rows padded to h-1 with empty rows.

### lua — see the `lua` entry above (interactive prompt).

### excavate `excavate <diameter>` (turtle)

- Args not exactly 1: `Usage: excavate <diameter>`. Diameter < 1: `Excavate diameter must be positive`.
- Start: fuel check (refuel to at least 1 + x + z + depth). Fail: `Out of Fuel` and return. Prints `Excavating...`.
- Start: select slot 1; if digDown works, remember to reseal the hole at the end.
- Pattern: serpentine quarry, `size` columns by `size` rows per layer, then one step down. Turns alternate; for even size always turn right at row end, for odd size alternate left/right by layer.
- Moves: forward (dig or attack blocks in the way, sleep 0.5 when nothing works), down (dig down or attack down, sleep 0.5).
- Tracks x, z (relative to start) and depth; direction changes on turns.
- Messages:
  - `Unloading items...` (drops all slots except the first fuel stack it keeps).
  - `Returning to surface...` (goTo origin; also before `Resuming mining...`).
  - `Waiting for fuel`, then loops refuel with sleep 1 until fuel.
  - `Resuming mining...`.
  - `Not enough Fuel` (then return to surface).
  - `No empty slots left.` (when all 16 slots are non-empty; then return to surface).
  - `Mined <n> items.` each time total (collected + unloaded) is a multiple of 50.
  - `Descended <n> metres.` each 10 blocks down.
- Done: `Returning to surface...`, go to origin, unload all, go back to (0,0,0) facing away from start, place the reseal block below if needed, then `Mined <n> items total.`.
- Refuel: take fuel items from any slot, one at a time, until fuel >= needed. Fuel "unlimited" = always ok.
- Reseal: `turtle.placeDown()`.

### tunnel `tunnel <length>` (turtle)

- Not exactly 1 arg: `Usage: tunnel <length>`. Length < 1: `Tunnel length must be positive`.
- Prints `Tunnelling...`.
- Per step (length times): place a block below (placeDown), dig up (and wait while blocks above), turn left, dig, go up (dig up), dig, turn right twice, dig, go down (dig down), dig, turn left. Then if not the last step: dig, move forward (failure: `Aborting Tunnel.` and stop). Last step: `Tunnel complete.`.
- After the loop (always): `Tunnel complete.` again and `Mined <n> items total.`.
- Mining message: `Mined <n> items.` each time collected is a multiple of 25 (collect on every dig / attack).
- Fuel: before each move, if fuel is 0 (not unlimited): tries each slot with refuel(1). None: `Add more fuel to continue.` wait (sleep 1) until fuel, then `Resuming Tunnel.`.
- Digging: while a block is there, dig; each dig collects and sleeps 0.5. Dig failure stops that move.

### go `go <dir> [dist] ...` (turtle)

- No args: `Usage: go <direction> <distance>`.
- Directions (case-insensitive): fd / forward / forwards (forward), bk / back (back), up, dn / down, lt / left (turn left), rt / right (turn right). Distance default 1; a number after a direction is its distance; several direction pairs in one call allowed.
- Each step: repeat until done. On fail: if fuel is 0 `Out of fuel` and stop; else sleep 0.5 and retry (blocked moves retry forever).
- Unknown direction: `No such direction: <word>`, then `Try: forward, back, up, down`, stop.

### turn `turn <lt|rt|left|right> [n] ...` (turtle)

- No args: `Usage: turn <direction> <turns>`.
- Only left/right (aliases lt/rt). Repeats the turn n times (default 1).
- Unknown: `No such direction: <word>`, `Try: left, right`, stop.

### refuel `refuel [number|all]` (turtle)

- More than one arg: `Usage: refuel [number]`.
- Amount default 1; `all` = 1024 (64 x 16); a number = that amount (non-number: nil amount, source would error).
- Not unlimited: goes through slots; a stack of at least the amount is refuelled by the amount and stops; a smaller stack is used whole and the remaining amount drops.
- Prints `Fuel level is <level>`.

### craft [number] (turtle; needs crafty turtle)

- Needs `turtle.craft`; else `Requires a Crafty Turtle`.
- No arg: `Usage: craft [number]`.
- Picks the first empty slot (1-16), selects it, crafts up to the number. Success: `<n> items crafted` (count in that slot). Else `No items crafted`. Selects slot 1 at the end.

### dance (turtle; game)

- `textutils.slowWrite("Preparing to get down")`, `slowPrint("...", 1)`.
- First drive with audio plays; `Jamming to <title>`.
- `Press any key to stop the groove`.
- Random dance from 9 move sets while a key event (not escape) ends it. Stops audio at the end.
- Moves (each set as written): 1 up/down. 2 up, turn left x4, down. 3 up, turn right x4, down. 4 turn left x4. 5 turn right x4. 6 left, back, back, right, right, back, back, left. 7 right, back, back, left, left, back, back, right. 8 back, left (x4 pairs). 9 back, right (x4 pairs).

### computer/hello

- Colour: text colour random 2^(0..15). `textutils.slowPrint("Hello World!")`. White.

### computer/worm (game, brief)

- Snake: start screen with a centred title, yellow heading, lime worm, red fruit (colour) / white mono. Random fruit characters from A-Z, a-z, 0-9 and `@ $ % # & ! ? + * ~`. Difficulty and speed from settings (not read: NOT READ beyond first 60 lines).

### computer/adventure (game, brief)

- Text adventure. Biomes (7 used, 1 commented out): "in a forest", "in a pine forest", "knee deep in a swamp", "in a mountain range", "in a desert", "in a grassy plain", "in frozen tundra". Tree biomes 1-3; stone biome 4; rivers not in 3 and 5 (source has a typo in one name). Item table with `desc`, `heavy`, `creature`, `droppable`, `drops`, `aliases`, `hitDrops`. NOT READ beyond first 50 lines.

### http/pastebin (needs http)

- Usage (fewer than 2 args or unknown command): `Usages:`, `pastebin put <filename>`, `pastebin get <code> <filename>`.
- No http: `Pastebin requires http API`, `Set enableAPI_http to 1 in mod_ComputerCraft.cfg`, return.
- put: file missing or dir: `No such file`. Else `Connecting to pastebin.com... ` (no newline yet), then POST to the Pastebin API (form body: option paste, a hard-coded developer key (not reproduced here), format lua, name urlencoded, code urlencoded).
  - Success: `Success.`, `Uploaded as <response>`, `Run "pastebin get <code>" to download anywhere` (code = text after last `/`).
  - Failure: `Failed.`.
- get <code> <file>: fewer than 3 args: usage. File exists: `File already exists`. Else connect message, GET `raw.php?i=<urlencoded code>`. Success: `Success.`, write file, `Downloaded as <file>`. Failure: `Failed.`.

### secret/alongtimeago (game/film, NOT READ)

- Lua file, 2.1 MB, a long string literal (an ASCII film). Not read beyond its header; treat as UNSURE and skip for the port's first pass.

### color/paint — see the `paint` entry.

## Turtle-only and computer-only split

- Turtle (`rom/programs/turtle`): craft, dance, excavate, go, refuel, tunnel, turn.
- Computer (`rom/programs/computer`): adventure, hello, worm.
- Both: the top-level list above (`rom/programs`); `rom/programs/color` (paint) only when colour; `rom/programs/http` (pastebin) only when http.

## NOT READ / UNSURE

- NOT READ: rom/help topic text; worm and adventure beyond their first 50-60 lines; secret/alongtimeago contents.
- Not present in the extract: `chat` (no rom/programs/chat, nothing named chat in rom/programs or subfolders).
- UNSURE: order of `fs.list` (boot API load order); `pairs` order in redprobe and dj/dance side loops; whether the native turtle `craft` exists when no workbench is attached; whether `shell.exit` in eject shuts down the top-level computer (source reads as yes).

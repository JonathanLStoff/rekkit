-- Start-up for the computer: defines the base functions, loads the APIs, runs the shell.

local nativeSetMetatable = setmetatable
local nativeGetMetatable = getmetatable

-- Metatables with a table __index or __newindex are turned into functions, as the scripts expect.
function setmetatable(t, mt)
    if type(mt) == "table" then
        if type(mt.__index) == "table" then
            local index = mt.__index
            mt.__index = function(_, key) return index[key] end
        end
        if type(mt.__newindex) == "table" then
            local newIndex = mt.__newindex
            mt.__newindex = function(_, key, value) newIndex[key] = value end
        end
    end
    return nativeSetMetatable(t, mt)
end

function getmetatable(x)
    if type(x) == "string" then
        error("Attempt to access string metatable", 2)
    end
    return nativeGetMetatable(x)
end

function os.version()
    if turtle then
        return "TurtleOS 1.5"
    end
    return "CraftOS 1.5"
end

function os.pullEventRaw(filter)
    return coroutine.yield(filter)
end

function os.pullEvent(filter)
    local event = { os.pullEventRaw(filter) }
    if event[1] == "terminate" then
        error("Terminated", 0)
    end
    return unpack(event)
end

function sleep(time)
    local timer = os.startTimer(time or 0)
    repeat
        local _, param = os.pullEvent("timer")
    until param == timer
end

-- Word-wraps text at the terminal width; returns how many lines it moved down.
function write(text)
    local width, height = term.getSize()
    local lines = 0

    local function newLine()
        local _, y = term.getCursorPos()
        if y < height then
            term.setCursorPos(1, y + 1)
        else
            term.setCursorPos(1, height)
            term.scroll(1)
        end
        lines = lines + 1
    end

    text = tostring(text)
    local pos = 1
    while pos <= #text do
        local ch = text:sub(pos, pos)
        local word = text:match("^[^ \t\n]+", pos)
        if ch == "\n" then
            newLine()
            pos = pos + 1
        elseif word then
            if #word > width then
                -- A word longer than the screen is cut into pieces, one per line.
                local i = 1
                while i <= #word do
                    local x = term.getCursorPos()
                    if x > width then
                        newLine()
                        x = 1
                    end
                    local chunk = word:sub(i, i + (width - x))
                    term.write(chunk)
                    i = i + #chunk
                end
            else
                local x = term.getCursorPos()
                if x + #word - 1 > width then
                    newLine()
                end
                term.write(word)
            end
            pos = pos + #word
        else
            local spaces = text:match("^[ \t]+", pos)
            term.write(spaces)
            pos = pos + #spaces
        end
    end
    return lines
end

function print(...)
    local lines = 0
    for i = 1, select("#", ...) do
        lines = lines + write(tostring((select(i, ...))))
    end
    return lines + write("\n")
end

-- Colours are written as numbers: bios runs before the colors API exists.
function printError(...)
    local colour = term.isColour()
    if colour then
        term.setTextColour(16384) -- red
    end
    print(...)
    if colour then
        term.setTextColour(1) -- white
    end
end

local KEY_ENTER = 28
local KEY_BACKSPACE = 14
local KEY_HOME = 199
local KEY_UP = 200
local KEY_LEFT = 203
local KEY_RIGHT = 205
local KEY_END = 207
local KEY_DOWN = 208
local KEY_DELETE = 211

-- Line editor. history (optional) is a list of earlier lines, browsed with up and down.
function read(replaceChar, history)
    local replace = replaceChar and tostring(replaceChar):sub(1, 1)
    local width = term.getSize()
    local startX, startY = term.getCursorPos()
    local available = width - startX
    local line = ""
    local pos = 0
    local scroll = 0
    local historyPos = nil

    local function fixScroll()
        if pos - scroll > available then
            scroll = pos - available
        elseif pos < scroll then
            scroll = pos
        end
    end

    local function redraw()
        local visible = line:sub(scroll + 1, scroll + available + 1)
        if replace then
            visible = string.rep(replace, #visible)
        end
        term.setCursorPos(startX, startY)
        term.write(visible .. string.rep(" ", available + 1 - #visible))
        term.setCursorPos(startX + pos - scroll, startY)
    end

    term.setCursorBlink(true)
    redraw()
    while true do
        local event, param = os.pullEvent()
        if event == "char" then
            line = line:sub(1, pos) .. param .. line:sub(pos + 1)
            pos = pos + 1
        elseif event == "key" then
            if param == KEY_ENTER then
                break
            elseif param == KEY_LEFT then
                if pos > 0 then pos = pos - 1 end
            elseif param == KEY_RIGHT then
                if pos < #line then pos = pos + 1 end
            elseif (param == KEY_UP or param == KEY_DOWN) and history and #history > 0 then
                if param == KEY_UP then
                    if historyPos == nil then
                        historyPos = #history
                    elseif historyPos > 1 then
                        historyPos = historyPos - 1
                    end
                elseif historyPos ~= nil then
                    if historyPos < #history then
                        historyPos = historyPos + 1
                    else
                        historyPos = nil
                    end
                end
                if historyPos then
                    line = history[historyPos]
                else
                    line = ""
                end
                pos = #line
            elseif param == KEY_BACKSPACE then
                if pos > 0 then
                    line = line:sub(1, pos - 1) .. line:sub(pos + 1)
                    pos = pos - 1
                end
            elseif param == KEY_HOME then
                pos = 0
            elseif param == KEY_END then
                pos = #line
            elseif param == KEY_DELETE then
                line = line:sub(1, pos) .. line:sub(pos + 2)
            end
        end
        fixScroll()
        redraw()
    end

    term.setCursorBlink(false)
    term.setCursorPos(width + 1, startY)
    print()
    return line
end

function loadfile(path)
    local file = fs.open(path, "r")
    if not file then
        return nil, "File not found"
    end
    local text = file.readAll()
    file.close()
    return loadstring(text, fs.getName(path))
end

function dofile(path)
    local fn, err = loadfile(path)
    if not fn then
        error(err, 2)
    end
    setfenv(fn, getfenv(2))
    return fn()
end

function os.run(env, path, ...)
    local fn, err = loadfile(path)
    if not fn then
        if err and err ~= "" then printError(err) end
        return false
    end
    setmetatable(env, { __index = _G })
    setfenv(fn, env)
    local ok, runErr = pcall(fn, ...)
    if not ok then
        if runErr and runErr ~= "" then printError(runErr) end
        return false
    end
    return true
end

local apiLoading = {}

function os.loadAPI(path)
    local name = fs.getName(path)
    if apiLoading[name] then
        printError("API " .. name .. " is already being loaded")
        return false
    end
    local fn, err = loadfile(path)
    if not fn then
        printError(err)
        return false
    end

    apiLoading[name] = true
    local env = setmetatable({}, { __index = _G })
    setfenv(fn, env)
    -- Cleared even on a runtime error, so the name can be loaded again.
    local ok, runErr = pcall(fn)
    apiLoading[name] = nil
    if not ok then
        error(runErr, 0)
    end

    local api = {}
    for key, value in pairs(env) do
        api[key] = value
    end
    _G[name] = api
    return true
end

function os.unloadAPI(name)
    if name ~= "_G" and type(_G[name]) == "table" then
        _G[name] = nil
    end
end

function os.sleep(time)
    sleep(time)
end

local nativeShutdown = os.shutdown
function os.shutdown()
    nativeShutdown()
    while true do
        coroutine.yield()
    end
end

local nativeReboot = os.reboot
function os.reboot()
    nativeReboot()
    while true do
        coroutine.yield()
    end
end

function peripheral.wrap(side)
    if not peripheral.isPresent(side) then
        return nil
    end
    local methods = peripheral.getMethods(side)
    if not methods then
        return nil
    end
    local wrapped = {}
    for _, method in ipairs(methods) do
        wrapped[method] = function(...)
            return peripheral.call(side, method, ...)
        end
    end
    return wrapped
end

-- Each file in rom/apis becomes a global table named after the file.
local function loadAPIFolder(folder)
    for _, name in ipairs(fs.list(folder)) do
        local path = fs.combine(folder, name)
        if string.sub(name, 1, 1) ~= "." and not fs.isDir(path) then
            os.loadAPI(path)
        end
    end
end

loadAPIFolder("rom/apis")
if turtle then
    loadAPIFolder("rom/apis/turtle")
end

local ok, err = pcall(function()
    parallel.waitForAny(
        function() os.run({}, "rom/programs/shell") end,
        rednet.run
    )
end)
if not ok then
    printError(err)
end

term.setCursorBlink(false)
print("Press any key to continue")
os.pullEvent("key")
os.shutdown()

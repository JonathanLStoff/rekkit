-- sensorsUI: text drawing, menus and the saved dashboard for the ccSensors
-- programs. Everything goes through `term`, so a program sent to a monitor with
-- `term.redirect` draws there.

local FOLDER = "/localdata/ccSensors"
local DASHBOARD = FOLDER .. "/dash.state"
local KEY_UP, KEY_DOWN, KEY_ENTER, KEY_SPACE = 200, 208, 28, 57
local BAR_COLUMN = 16

local function waitKey(...)
    while true do
        local _, code = os.pullEvent("key")
        for _, wanted in ipairs({ ... }) do
            if code == wanted then
                return code
            end
        end
    end
end

-- The parts of a bar: how full (0 or more, 1 is full) `value` of `max` is.
local function part(value, max)
    value, max = tonumber(value) or 0, tonumber(max) or 0
    if max <= 0 or value <= 0 then
        return 0
    end
    return value / max
end

function round(value, decimals)
    local scale = 10 ^ (decimals or 0)
    return math.floor(value * scale + 0.5) / scale
end

function split(text, separators)
    local parts = {}
    local set = string.gsub(separators or ":", "%W", "%%%0")
    for piece in string.gmatch(text, "[^" .. set .. "]+") do
        table.insert(parts, piece)
    end
    return parts
end

function writeAt(x, y, text)
    term.setCursorPos(x, y)
    term.write(tostring(text))
end

local function writeRow(text, y, pos)
    text = tostring(text)
    local width = term.getSize()
    local x = 1
    if pos == 2 then
        x = math.floor((width - #text) / 2) + 1
    elseif pos == 3 then
        x = width - #text + 1
    end
    writeAt(math.max(x, 1), y, text)
end

-- pos: 1 left, 2 middle, 3 right.
function writeTop(text, pos)
    writeRow(text, 1, pos)
end

function writeBottom(text, pos)
    local _, height = term.getSize()
    writeRow(text, height, pos)
end

function writeMid(text, y)
    writeRow(text, y, 2)
end

function clearArea(x1, y1, x2, y2)
    local blank = string.rep(" ", x2 - x1 + 1)
    for y = y1, y2 do
        writeAt(x1, y, blank)
    end
end

function vr(x, y, size)
    for row = y, y + size - 1 do
        writeAt(x, row, "|")
    end
end

function hr(y)
    local width = term.getSize()
    writeAt(1, y, string.rep("-", width))
end

function pause(text)
    term.write(text or "Press any key to continue")
    return os.pullEvent()
end

function pausePaged(text)
    local _, height = term.getSize()
    local _, y = term.getCursorPos()
    if y < height - 1 then
        return
    end
    writeAt(1, height, text or "Space: next page, Enter: next line")
    if waitKey(KEY_SPACE, KEY_ENTER) == KEY_SPACE then
        term.clear()
        term.setCursorPos(1, 1)
    else
        term.clearLine()
        term.scroll(1)
        term.setCursorPos(1, y - 1)
    end
end

function printPaged(text)
    print(text)
    pausePaged()
end

function selectOpt(options, title)
    if #options == 0 then
        return nil
    end
    local _, height = term.getSize()
    local rows = math.max(height - 8, 1)
    local current = 1
    while true do
        term.clear()
        writeAt(1, 5, "MENU:" .. tostring(title or ""))
        -- A list longer than the screen moves up under the current line.
        local skipped = math.max(current - rows, 0)
        for row = 1, math.min(rows, #options) do
            local index = row + skipped
            local text = tostring(options[index])
            if index == current then
                writeAt(1, 7 + row, "<- " .. text .. " ->")
            else
                writeAt(4, 7 + row, text)
            end
        end
        local key = waitKey(KEY_UP, KEY_DOWN, KEY_ENTER, KEY_SPACE)
        if key == KEY_UP then
            current = current > 1 and current - 1 or #options
        elseif key == KEY_DOWN then
            current = current < #options and current + 1 or 1
        else
            term.clear()
            term.setCursorPos(1, 1)
            return options[current], current
        end
    end
end

-- `monitor` is a side or a handle of getMonitor, or "none" for this screen.
function printm(monitor, text)
    if monitor == nil or monitor == "none" then
        print(text)
        return
    end
    if type(monitor) == "string" then
        monitor = peripheral.wrap(monitor)
    end
    term.redirect(monitor)
    print(text)
    term.restore()
end

function checkbox(x, y, label, value)
    writeAt(x, y, (value and "[x] " or "[ ] ") .. label)
end

local function same(option, value)
    return tostring(option) == tostring(value)
end

local function choice(option, value)
    if same(option, value) then
        return "[" .. tostring(option) .. "]"
    end
    return " " .. tostring(option) .. " "
end

function hRadio(x, y, label, value, choices)
    local text = label .. " : "
    for _, option in ipairs(choices) do
        local shown = same(option, value) and choice(option, value) or tostring(option)
        text = text .. shown .. " "
    end
    writeAt(x, y, text)
end

function vRadio(x, y, label, value, choices)
    writeAt(x, y, label)
    for i, option in ipairs(choices) do
        writeAt(x, y + i, choice(option, value))
    end
end

function hBar(x, y, size, label, value, max)
    local full = part(value, max)
    local filled = math.min(full, 1) * size
    local whole = math.floor(filled)
    local bar = string.rep("#", whole)
    if filled > whole then
        bar = bar .. "."
    end
    bar = bar .. string.rep(" ", size - #bar)
    label = string.sub(label, 1, BAR_COLUMN)
    label = label .. string.rep(" ", BAR_COLUMN - #label)
    -- The blanks wipe a longer percent of the last draw.
    writeAt(x, y, label .. "[" .. bar .. "] " .. string.format("%.1f", full * 100) .. "%  ")
end

-- The label stands in row y with a base line over it; a cell is a row, and the
-- top full one shows the percent.
function vBar(x, y, size, label, value, max)
    size = math.min(size, y - 3)
    local full = part(value, max)
    local level = math.floor(math.min(full, 1) * size)
    writeAt(x, y, string.format("%6s", label))
    writeAt(x, y - 1, "------")
    for cell = 1, size do
        local text = cell == level and "== " .. round(full * 100, 1) .. "%" or "||"
        writeAt(x + 1, y - 1 - cell, text .. string.rep(" ", 7 - #text))
    end
end

function getMonitor()
    for _, side in ipairs({ "top", "bottom", "front", "back", "right", "left" }) do
        if peripheral.getType(side) == "monitor" then
            return side, peripheral.wrap(side)
        end
    end
    return "none", "none"
end

function mkDataDir()
    if not fs.isDir(FOLDER) then
        fs.makeDir(FOLDER)
    end
end

local function save(path, text)
    mkDataDir()
    local file = fs.open(path, "w")
    if file then
        file.write(text)
        file.close()
    end
end

local function lockPath(name)
    return FOLDER .. "/" .. name .. ".lock"
end

function isLock(name)
    return fs.exists(lockPath(name))
end

function setLock(name)
    save(lockPath(name), name)
end

function unsetLock(name)
    if isLock(name) then
        fs.delete(lockPath(name))
    end
end

-- Sensor, probe and target.
function saveDashboard(a, b, c)
    save(DASHBOARD, tostring(a or "none") .. "\n" .. tostring(b or "none") .. "\n" .. tostring(c or "none"))
end

function loadDashboard()
    local file = fs.exists(DASHBOARD) and fs.open(DASHBOARD, "r")
    if not file then
        return "Sensor", "none", "none"
    end
    local a, b, c = file.readLine(), file.readLine(), file.readLine()
    file.close()
    return a or "Sensor", b or "none", c or "none"
end

-- Runs two functions at once, each on the monitor at its side ("none": this
-- screen), until both have ended.
function dualRun(f1, f2, side1, side2)
    local tasks = {}
    for i, body in ipairs({ f1, f2 }) do
        local side = ({ side1 or "none", side2 or "none" })[i]
        local screen = side ~= "none" and peripheral.wrap(side) or nil
        tasks[i] = { thread = coroutine.create(body), screen = screen }
    end
    local event = {}
    while true do
        local alive = false
        for _, task in ipairs(tasks) do
            local wanted = task.filter == nil or task.filter == event[1] or event[1] == "terminate"
            if wanted and coroutine.status(task.thread) ~= "dead" then
                if task.screen then
                    term.redirect(task.screen)
                end
                local ok, filter = coroutine.resume(task.thread, unpack(event))
                if task.screen then
                    term.restore()
                end
                if not ok then
                    error(filter, 0)
                end
                task.filter = filter
            end
            alive = alive or coroutine.status(task.thread) ~= "dead"
        end
        if not alive then
            return
        end
        event = { os.pullEventRaw() }
    end
end

-- Shows the saved sensor's reading every second for as long as the lock `dash` is there.
function dashboard()
    while isLock("dash") do
        local sensor, probe, target = loadDashboard()
        local controller = sensors.getController()
        term.clear()
        writeAt(1, 1, sensor .. " " .. probe)
        term.setCursorPos(1, 2)
        if controller == "none" then
            print("Can't find attached SensorController.")
        else
            local reading = sensors.getSensorReadingAsTable(
                controller,
                sensor,
                target ~= "none" and target or nil,
                probe ~= "none" and probe or nil
            )
            if #reading == 1 then
                print(reading[1])
            end
            local _, height = term.getSize()
            for i = 1, math.min(#reading - 1, 2 * (height - 2)), 2 do
                print(tostring(reading[i]) .. ": " .. tostring(reading[i + 1]))
            end
        end
        sleep(1)
    end
end

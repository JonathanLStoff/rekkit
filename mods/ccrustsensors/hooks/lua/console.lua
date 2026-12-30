-- console: choose a sensor, a probe and a target of the attached
-- SensorController and show the reading. Keys only: up, down, Enter, Space.

local ui = sensorsUI
local width, height = term.getSize()
local TITLE = "ccSensors Console Program v3"
local RIGHT = 24
local QUIT = 5
local MENU = {
    { "Select Sensor", "Select a Sensor from connected sensors in range" },
    { "Select Probe", "Select a probe from current sensor" },
    { "Select Target", "Select target for current sensor and probe" },
    { "getReading", "Display readings" },
    { "quit", "exit console" },
}

local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
if #sensors.getSensors(side) == 0 then
    print("No sensors found.")
    return
end

local sensor, probe, target = "none", "none", "none"
local current = 1

local function put(x, y, text, room)
    ui.writeAt(x, y, string.sub(tostring(text), 1, room or width - x + 1))
end

local function box(top, bottom)
    local edge = string.rep("-", 19)
    put(1, top, "/" .. edge .. "\\")
    for y = top + 1, bottom - 1 do
        put(1, y, "|" .. string.rep(" ", 19) .. "|")
    end
    put(1, bottom, "\\" .. edge .. "/")
end

local function clearRight()
    ui.clearArea(RIGHT, 2, width, height - 1)
end

local function status(text)
    ui.clearArea(1, height, width, height)
    put(1, height, text)
end

local function showState()
    put(2, 14, "Sensor:" .. string.sub(sensor, 1, 12))
    put(2, 15, "Probe :" .. string.sub(probe, 1, 12))
    put(2, 16, "Target:" .. string.sub(target, 1, 12))
end

local function save()
    ui.clearArea(2, 14, 20, 16)
    showState()
    ui.saveDashboard(sensor, probe, target)
end

local function marker(sign)
    put(3, 3 + current, sign)
end

-- Returns the chosen entry, or nil when there is nothing to choose.
local function choose(title, list)
    clearRight()
    put(RIGHT, 3, title .. ":" .. #list)
    if #list == 0 then
        return nil
    end
    local rows = height - 5
    local at = 1
    while true do
        local skipped = math.max(at - rows, 0)
        for row = 1, rows do
            local entry = list[row + skipped]
            ui.clearArea(RIGHT, 3 + row, width, 3 + row)
            if entry then
                put(RIGHT, 3 + row, (row + skipped == at and "*" or " ") .. tostring(entry))
            end
        end
        local _, key = os.pullEvent("key")
        if key == 200 then
            at = at > 1 and at - 1 or #list
        elseif key == 208 then
            at = at < #list and at + 1 or 1
        elseif key == 28 or key == 57 then
            clearRight()
            return list[at]
        end
    end
end

-- A list of one line may be a failure sentence in place of names.
local function names(list)
    local first = list[1]
    if #list == 1 and (first == "Sensor Not Found." or first == "no results" or first == "No Available Targets."
        or first == "No Sensor Selected or no targets found") then
        return {}, first
    end
    return list
end

local function showReading()
    -- A nil target or probe leaves the sensor's own as it is.
    local reading = sensors.getSensorReadingAsTable(side, sensor,
        target ~= "none" and target or nil, probe ~= "none" and probe or nil)
    clearRight()
    put(RIGHT, 3, "Readings:")
    if #reading == 1 then
        put(RIGHT, 4, reading[1])
    end
    local y = 4
    for key, value in sensors.rIterator(reading) do
        if value == nil or y >= height then
            break
        end
        put(RIGHT, y, tostring(key) .. ":" .. tostring(value))
        y = y + 1
    end
end

local actions = {
    function()
        local list, failure = names(sensors.getSensors(side))
        local picked = choose("Available Sensors", list)
        if picked then
            sensor, probe, target = picked, "none", "none"
            save()
            return true
        end
        put(RIGHT, 4, failure or "")
    end,
    function()
        local picked = choose("Available Probes", sensors.getProbes(side, sensor))
        if picked then
            probe, target = picked, "none"
            save()
            return true
        end
    end,
    function()
        local list = names(sensors.getAvailableTargetsforProbe(side, sensor, probe))
        if #list == 0 then
            clearRight()
            put(RIGHT, 3, "No Relevant targets found!")
            return
        end
        local picked = choose("Available Targets", list)
        if picked then
            target = picked
            save()
            return true
        end
    end,
    showReading,
}

local function ready(item)
    return item == 1 or item == QUIT
        or (item == 2 and sensor ~= "none")
        or (item > 2 and probe ~= "none")
end

term.clear()
ui.writeMid(TITLE, 1)
box(2, 11)
box(13, 18)
put(8, 2, " Menu ")
put(8, 13, " State ")
for i, item in ipairs(MENU) do
    put(5, 3 + i, item[1])
end

local a, b, c = ui.loadDashboard()
if a ~= "none" and b ~= "none" and c ~= "none" then
    sensor, probe, target = a, b, c
    save()
else
    showState()
end

while true do
    marker("*")
    status(MENU[current][2])
    local _, key = os.pullEvent("key")
    marker(" ")
    if key == 200 or key == 208 then
        local step = key == 200 and -1 or 1
        repeat
            current = (current - 1 + step) % #MENU + 1
        until ready(current)
    elseif key == 28 or key == 57 then
        if current == QUIT then
            break
        end
        marker("*")
        if actions[current]() then
            marker(" ")
            current = current + 1
        end
    end
end

term.setCursorPos(1, height)
term.clearLine()

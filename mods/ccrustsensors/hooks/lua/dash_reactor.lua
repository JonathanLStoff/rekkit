-- dash_reactor [sensor]: the first nuclear reactor a sensor sees, its parts, and the EU storages around it.

local TITLE = "Reactor Dashboard"
local REFRESH = 2
local SPINNER = { "-", "\\", "|", "/" }
local PART_LIFE = 10000
local PARTS = {
    "Coolant Cell",
    "Integrated Heat Disperser",
    "Integrated Reactor Plating",
    "Uranium Cell",
    "Water Bucket",
    "Ice",
}

local sensor = ... or "Sensor"
local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end

-- A failure is one line of text; only a target has commas.
local function find(probe)
    local targets = sensors.getAvailableTargetsforProbe(side, sensor, probe)
    if targets[1] and string.find(targets[1], ",", 1, true) then
        return targets
    end
    return {}
end

local target = find("Reactor")[1]
if not target then
    print("No Reactor found by sensor " .. sensor .. ".")
    return
end
local storages = find("EUStorage")

local width, height = term.getSize()
local fields = sensorsData.getProbe("ic2", "reactor")
local storage = sensorsData.getProbe("ic2", "eustorage").storage
local turn = 0
local before = {}

local function drawStock(y, label, name, count)
    local change = count - (before[name] or count)
    before[name] = count
    sensorsUI.writeAt(1, y, label .. count .. " [" .. change .. "/" .. REFRESH .. "sec]")
end

local function draw()
    local reactor = sensors.getSensorReadingAsDict(side, sensor, target, "Reactor")
    local content = sensors.getSensorReadingAsDict(side, sensor, target, "ReactorContent")
    local items = sensors.getItemsInfo(PARTS, content)
    local chambers = tonumber(reactor[fields.size.val]) or 0
    local function partBar(kind, x, y, size, label, name)
        local life = items[name].qty * PART_LIFE
        kind(x, y, size, label, life - items[name].dmg, life)
    end

    turn = turn % #SPINNER + 1
    term.clear()
    sensorsUI.writeAt(1, 1, TITLE .. " " .. SPINNER[turn])
    sensorsUI.hRadio(width - 23, 1, fields.size.label, chambers, { 1, 2, 3, 4, 5, 6 })
    sensorsUI.hr(2)
    sensorsUI.writeAt(1, 3, fields.energy.label .. " : " .. tostring(reactor[fields.energy.val] or 0))
    sensorsUI.hBar(1, 4, 10, fields.heat.label, reactor[fields.heat.val], chambers * 1000 + 10000)
    sensorsUI.writeAt(1, 6, "Reactor Components")
    partBar(sensorsUI.hBar, 1, 7, 10, "Coolant Cells", "Coolant Cell")
    partBar(sensorsUI.hBar, 1, 8, 10, "Heat Dispersers", "Integrated Heat Disperser")
    partBar(sensorsUI.hBar, 1, 9, 10, "Reactor Plating", "Integrated Reactor Plating")
    drawStock(10, "Water       :", "Water Bucket", items["Water Bucket"].qty)
    drawStock(11, "Ice         :", "Ice", items["Ice"].qty)
    sensorsUI.writeAt(1, 14, storage.label)
    -- The last row is for the exit text.
    for i = 1, math.min(#storages, height - 15) do
        local reading = sensors.getSensorReadingAsDict(side, sensor, storages[i], "EUStorage")
        sensorsUI.hBar(1, 14 + i, 10, "MFSU-" .. i, reading[storage.val], reading[storage.maxval])
    end
    partBar(sensorsUI.vBar, width - 8, height - 1, 12, "Fuel", "Uranium Cell")
    sensorsUI.writeBottom("Press Spacebar to exit", 1)
end

draw()
local timer = os.startTimer(REFRESH)
while true do
    local event, value = os.pullEvent()
    -- The controller may be broken while the dashboard runs.
    if sensors.getController() ~= side or event == "key" and (value == 28 or value == 57) then
        break
    elseif event == "timer" and value == timer then
        draw()
        timer = os.startTimer(REFRESH)
    end
end
term.setCursorPos(1, height)
term.clearLine()

-- dash_bcengine [sensor]: shows the first combustion engine a sensor sees.

local PROBE = "CombustionEngine"
local TITLE = "Combustion Engine Console"
local REFRESH = 2
local SPINNER = { "-", "\\", "|", "/" }

local sensor = ... or "Sensor"
local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
-- A failure is one line of text; only a target has commas.
local target = sensors.getAvailableTargetsforProbe(side, sensor, PROBE)[1]
if not target or not string.find(target, ",", 1, true) then
    print("No " .. PROBE .. " found by sensor " .. sensor .. ".")
    return
end

local width, height = term.getSize()
local fields = sensorsData.getProbe("bc", PROBE)
local turn = 0

local function draw()
    local engine = sensors.getSensorReadingAsDict(side, sensor, target, PROBE)
    local function bar(kind, x, y, size, entry)
        kind(x, y, size, entry.label, engine[entry.val], engine[entry.maxval])
    end
    turn = turn % #SPINNER + 1
    term.clear()
    sensorsUI.writeAt(1, 1, TITLE .. " " .. SPINNER[turn])
    sensorsUI.checkbox(width - #fields.active.label - 3, 1, fields.active.label, engine[fields.active.val])
    sensorsUI.hr(2)
    bar(sensorsUI.hBar, 1, 4, 10, fields.energy)
    bar(sensorsUI.hBar, 1, 5, 10, fields.heat)
    bar(sensorsUI.hBar, 1, 6, 10, fields.burn)
    sensorsUI.hRadio(1, 10, fields.stage.label, engine[fields.stage.val], fields.stage.values)
    bar(sensorsUI.vBar, width - 14, 15, 10, fields.coolant)
    bar(sensorsUI.vBar, width - 6, 15, 10, fields.fuel)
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

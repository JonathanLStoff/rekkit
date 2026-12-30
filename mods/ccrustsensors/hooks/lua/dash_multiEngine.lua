-- dash_multiEngine: an energy bar for each combustion engine the sensor "Sensor" sees.

local SENSOR = "Sensor"
local PROBE = "CombustionEngine"
local TITLE = "MultiEngine Dashboard: " .. PROBE
local REFRESH = 2
local SPINNER = { "-", "\\", "|", "/" }

local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end
local targets = sensors.getAvailableTargetsforProbe(side, SENSOR, PROBE)
-- A failure is one line of text; only a target has commas.
if not targets[1] or not string.find(targets[1], ",", 1, true) then
    print("No " .. PROBE .. " found by sensor " .. SENSOR .. ".")
    return
end

local width, height = term.getSize()
local energy = sensorsData.bc(PROBE, "energy")
local turn = 0

local function draw()
    turn = turn % #SPINNER + 1
    term.clear()
    sensorsUI.writeAt(1, 1, TITLE .. " " .. SPINNER[turn])
    sensorsUI.hr(2)
    for i, target in ipairs(targets) do
        local x = i * 7 - 6
        if x > width then
            break
        end
        local engine = sensors.getSensorReadingAsDict(side, SENSOR, target, PROBE)
        sensorsUI.vBar(x, 10, 5, energy.label, engine[energy.val], engine[energy.maxval])
    end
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

-- console_OLD: the sensor console that asks one question at a time, with the
-- Big Screen switch that keeps a dashboard running on a monitor.

local ui = sensorsUI

local side = sensors.getController()
if side == "none" then
    print("Can't find attached SensorController.")
    return
end

-- One line of these is the controller saying no, not something to choose.
local FAILURES = {
    ["Sensor Not Found."] = true,
    ["no results"] = true,
    ["No Available Targets."] = true,
    ["No Sensor Selected or no targets found"] = true,
    ["No Readings found"] = true,
}

local function failed(list)
    return #list == 0 or (#list == 1 and FAILURES[list[1]])
end

if failed(sensors.getSensors(side)) then
    print("No sensors found.")
    return
end

-- nil for what is not chosen yet.
local sensor, probe, target
local big, quit = false, false

do
    local a, b, c = ui.loadDashboard()
    -- With nothing saved it answers ("Sensor", "none", "none"), and "Sensor" can be a real name.
    if a ~= "none" and b ~= "none" then
        sensor, probe = a, b
        target = c ~= "none" and c or nil
    end
end

local function save()
    ui.saveDashboard(sensor or "none", probe or "none", target or "none")
end

-- Not sensorsUI.pause: the char that follows Space would end it at once.
local function pause()
    term.write("Press any key to continue")
    os.pullEvent("key")
end

local function say(text)
    print(text)
    pause()
end

-- nil, and a word on why, when there is nothing to choose.
local function choose(list, title)
    if failed(list) then
        say(list[1] or "no results")
        return nil
    end
    return (ui.selectOpt(list, title))
end

local actions = {}

actions["Select Sensor"] = function()
    local chosen = choose(sensors.getSensors(side), "Select Sensor")
    if not chosen then
        return
    end
    if chosen ~= sensor then
        sensor, probe, target = chosen, nil, nil
    end
    local info = sensors.getSensorInfo(side, sensor)
    print("Sensor Information")
    print("Name:" .. tostring(info.Name or sensor))
    print("Type:" .. tostring(info.cardType or "?"))
    print("Distance:" .. tostring(info.Distance or "?"))
    print("Range:" .. tostring(info.SensorRange or "?"))
    print()
    pause()
end

local function pickProbe(list, title, report)
    local chosen = choose(list, title)
    if not chosen then
        return
    end
    if chosen ~= probe then
        probe, target = chosen, nil
    end
    local answer = sensors.setActiveReading(side, sensor, probe)
    if report and answer[1] ~= nil then
        say(tostring(answer[1]))
    end
end

actions["Select Probe"] = function()
    local probes = sensors.getProbes(side, sensor)
    if #probes == 0 then
        say("Can't find probes for sensor:" .. sensor)
        return
    end
    pickProbe(probes, "Select Probe")
end

actions["Select Sensor Reading"] = function()
    pickProbe(sensors.getAvailableReadings(side, sensor), "Select Sensor Reading", true)
end

actions["Select Sensor Target"] = function()
    -- The controller gives no targets unless the probe is named.
    if not probe then
        say("Select a probe first.")
        return
    end
    local chosen = choose(sensors.getAvailableTargetsforProbe(side, sensor, probe), "Select Sensor Target")
    if chosen then
        target = chosen
        sensors.setTarget(side, sensor, target)
        print()
        say("Target set to:" .. target)
    end
end

actions["getReading"] = function()
    local reading = sensors.getSensorReadingAsTable(side, sensor, target, probe)
    if #reading < 2 then
        say(tostring(reading[1] or "no results"))
        return
    end
    for key, value in sensors.rIterator(reading) do
        ui.printPaged(tostring(key) .. ":" .. tostring(value))
    end
    pause()
end

-- Not selectOpt: it clears the screen, and the corners must stay beside this menu.
local current = 1
local function mainMenu()
    local options = {
        "Select Sensor", "Select Probe", "Select Sensor Target", "Select Sensor Reading", "getReading",
        "Big Screen: " .. (big and "Enabled" or "Disabled"), "Save state", "quit",
    }
    while true do
        term.clear()
        ui.writeTop("Attached:" .. side, 1)
        ui.writeTop("Sensor:" .. (sensor or "none"), 3)
        ui.writeBottom("target:" .. (target or "none"), 1)
        ui.writeBottom("Active Reading:" .. (probe or "none"), 3)
        ui.writeAt(1, 5, "MENU:Available Actions:")
        for i, text in ipairs(options) do
            if i == current then
                ui.writeAt(1, 7 + i, "<- " .. text .. " ->")
            else
                ui.writeAt(4, 7 + i, text)
            end
        end
        local _, key = os.pullEvent("key")
        if key == 200 then
            current = (current - 2) % #options + 1
        elseif key == 208 then
            current = current % #options + 1
        elseif key == 28 or key == 57 then
            term.clear()
            term.setCursorPos(1, 1)
            return current, options[current]
        end
    end
end

-- Returns on quit and when Big Screen is switched, so the caller can start or
-- drop the dashboard beside it.
local function console()
    while true do
        local index, action = mainMenu()
        if action == "quit" then
            quit = true
            ui.unsetLock("dash")
            return
        elseif index == 6 then
            if big then
                big = false
                ui.unsetLock("dash")
                return
            elseif ui.getMonitor() == "none" then
                say("No monitor attached.")
            else
                big = true
                save()
                return
            end
        elseif action == "Save state" then
            save()
        elseif action ~= "Select Sensor" and not sensor then
            say("Select a sensor first.")
        else
            actions[action]()
        end
    end
end

while not quit do
    local monitor = ui.getMonitor()
    if big and monitor ~= "none" then
        ui.setLock("dash")
        ui.dualRun(console, ui.dashboard, "none", monitor)
    else
        big = false
        console()
    end
end
term.clear()
term.setCursorPos(1, 1)

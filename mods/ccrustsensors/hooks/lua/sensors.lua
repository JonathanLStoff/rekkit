-- sensors: reads the sensors of a ccSensors controller next to this computer.
-- `side` is the controller's side, `sensor` a sensor's name. The controller
-- answers flat lists (key, value, key, value) or one line that says what failed.

local SIDES = { "left", "right", "back", "front", "bottom", "top" }

-- What the reactor's parts are called here and the items they are in this port.
local PARTS = {
    ["Coolant Cell"] = "inrustrialcraft_2:10k_coolant_cell",
    ["Integrated Heat Disperser"] = "inrustrialcraft_2:heat_exchanger",
    ["Integrated Reactor Plating"] = "inrustrialcraft_2:reactor_plating",
    ["Uranium Cell"] = "inrustrialcraft_2:uranium_cell",
    ["Ice"] = "minecraft:ice",
    ["Water Bucket"] = "minecraft:water_bucket",
    ["Bucket"] = "minecraft:bucket",
}

local function ask(side, method, ...)
    return { peripheral.call(side, method, ...) }
end

-- "5*minecraft:stone@0" gives 5, "minecraft:stone", 0; any other value nothing.
local function readItem(value)
    if type(value) ~= "string" then
        return nil
    end
    local count, name, damage = string.match(value, "^(%d+)%*(.+)@(%d+)$")
    return tonumber(count or ""), name, tonumber(damage or "")
end

function getVersion()
    return "0.2"
end

function getPeripherals()
    local found = {}
    for _, side in ipairs(SIDES) do
        local kind = peripheral.getType(side)
        if kind == "SensorController" then
            found.sensor = side
        elseif kind == "monitor" then
            found.monitor = side
            found.mon = side
        elseif kind then
            found[kind] = side
        end
    end
    return found
end

function getController()
    return getPeripherals().sensor or "none"
end

-- Walks a flat list by pairs: for key, value in rIterator(list) do ... end
function rIterator(list)
    local at = -1
    return function()
        at = at + 2
        return list[at], list[at + 1]
    end
end

function tabtodict(list)
    local map = {}
    for key, value in rIterator(list) do
        map[key] = value
    end
    return map
end

function getSensors(side)
    return ask(side, "getSensorNames")
end

function getSensorInfoAsTable(side, sensor, ...)
    return ask(side, "getSensorInfo", sensor, ...)
end

function getSensorInfo(side, sensor, ...)
    return tabtodict(getSensorInfoAsTable(side, sensor, ...))
end

function getProbes(side, sensor)
    local names = {}
    local probes = getSensorInfo(side, sensor, "probes").probes
    if probes == "no card in slot" then
        return names
    end
    for name in string.gmatch(probes or "", "[^,]+") do
        table.insert(names, name)
    end
    return names
end

function getAvailableReadings(side, sensor)
    return ask(side, "getAvailableReadings", sensor)
end

function getAvailableTargets(side, sensor)
    return ask(side, "getAvailableTargets", sensor)
end

function getAvailableTargetsforProbe(side, sensor, probe)
    return ask(side, "getAvailableTargets", sensor, probe)
end

function getAvailableTargetsforProbe2(side, sensor, probe)
    local targets = getAvailableTargetsforProbe(side, sensor, probe)
    for i, target in ipairs(targets) do
        targets[i] = string.match(target, "%a+") or target
    end
    return targets
end

function getReadingAsTable(side, sensor, ...)
    return ask(side, "getSensorReading", sensor, ...)
end

function getReading(side, sensor, ...)
    return tabtodict(getReadingAsTable(side, sensor, ...))
end

function getReading2(side, sensor, probe, target, ...)
    return tabtodict(ask(side, "getSensorReading2", sensor, probe, target, ...))
end

getSensorReadingAsDict2 = getReading2

function setTarget(side, sensor, target)
    return peripheral.call(side, "setTarget", sensor, target)
end

function setSensorRange(side, sensor, range)
    return peripheral.call(side, "setSensorRange", sensor, range)
end

function setActiveReading(side, sensor, reading)
    return ask(side, "setReading", sensor, reading)
end

-- Mind the order: the target comes before the probe. Nil leaves either as it is.
function getSensorReadingAsTable(side, sensor, target, reading, ...)
    if target ~= nil then
        setTarget(side, sensor, target)
    end
    if reading ~= nil then
        setActiveReading(side, sensor, reading)
    end
    return getReadingAsTable(side, sensor, ...)
end

function getSensorReadingAsDict(side, sensor, target, reading, ...)
    return tabtodict(getSensorReadingAsTable(side, sensor, target, reading, ...))
end

-- `content` is an InventoryContent or ReactorContent reading, as a list or a map.
function getItemsInfo(names, content)
    local info = { total = 0 }
    local byId = {}
    for _, name in pairs(names) do
        info[name] = { qty = 0, dmg = 0 }
        byId[PARTS[name] or name] = info[name]
    end
    for _, value in pairs(content or {}) do
        local count, id, damage = readItem(value)
        if count then
            info.total = info.total + 1
            local entry = byId[id]
            if entry then
                entry.qty = entry.qty + count
                entry.dmg = entry.dmg + damage
            end
        end
    end
    return info
end

function getItemInfo(name, content)
    local entry = getItemsInfo({ name }, content)[name]
    return entry.qty, entry.dmg
end

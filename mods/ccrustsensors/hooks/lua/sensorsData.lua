-- sensorsData: what the fields of a probe's reading mean. An entry has a `label`,
-- `val` (its key in the reading) and, for a field with a limit, `maxval` (the key
-- of that limit) or `max` (a limit that is always the same). `info` is the key
-- of a related field, or the list of the answers a field can give; `val2` is a
-- second key. A few entries name their other keys `using`, `pulling`, `sending`,
-- `progress` or `display`.

local function field(label, val, maxval, info)
    return { label = label, val = val, maxval = maxval, info = info }
end

local function stage()
    local entry = field("Status", "engine.energyStage")
    entry.info = { "Blue", "Green", "Yellow", "Red" }
    return entry
end

local function limited(label, val, max)
    local entry = field(label, val)
    entry.max = max
    return entry
end

-- What every machine of Equivalent Exchange carries, and the fields of one of them.
local function exchange(own)
    own.owner = field("Owner", "player")
    return own
end

local modules = {
    bc = {
        CombustionEngine = {
            active = field("Active", "isRedstonePowered"),
            startdelay = field("Start delay", "engine.penatlyCooling"),
            stage = stage(),
            energy = field("Energy", "engine.energy", "engine.maxEnergy", "engine.maxEnergyExtracted"),
            heat = field("Heat", "engine.heat", "engine.MAX_HEAT", "engine.energyStage"),
            fuel = field("Fuel", "engine.liquidQty", "engine.MAX_LIQUID", "engine.liquidId"),
            coolant = field("Coolant", "engine.coolantQty", "engine.MAX_LIQUID", "engine.coolantId"),
            burn = field("Burn Progress", "engine.burnTime", "totalBurnTime"),
        },
        SteamEngine = {
            active = field("Active", "isRedstonePowered"),
            stage = stage(),
            energy = field("Energy", "engine.energy", "engine.maxEnergy", "engine.maxEnergyExtracted"),
            burn = field("Burn Progress", "engine.burnTime", "engine.totalBurnTime"),
        },
        RedstoneEngine = {
            active = field("Active", "isRedstonePowered"),
            stage = stage(),
            energy = field("Energy", "engine.energy", "engine.maxEnergy", "engine.maxEnergyExtracted"),
        },
    },
    ic2 = {
        reactor = {
            heat = field("Hull Temperature", "heat", "maxheat"),
            energy = field("EU output", "output"),
            connected = field("Connected", "addedToEnergyNet"),
            size = limited("Chambers", "size", 6),
        },
        eustorage = {
            storage = field("EU Storage", "energy", "maxStorage", "output"),
            energy = field("Redstone mode", "redstoneMode"),
            connected = field("Connected", "addedToEnergyNet"),
        },
    },
    rp2 = {
        batterybox = {
            energy = { label = "Energy", val = "Charge", val2 = "Storage" },
            isPowered = field("Powered", "Powered"),
        },
        furnace = {
            burn = field("Burn Progress", "burntime", "totalburn", "cooktime"),
            active = field("Active", "Active"),
        },
    },
    forestry = {
        engine = {
            energy = field("Energy", "engine.storedEnergy", "engine.maxEnergy", "engine.maxEnergyExtracted"),
            heat = field("Heat", "engine.heat", "engine.maxHeat"),
            progress = field("Progress", "engine.progress"),
        },
        engineCopper = {
            fuel = field("Fuel", "engine.burnTime", nil, "engine.fuelItemId"),
            ash = field("Ash", "engine.ashProduction", "engine.ashForItem"),
        },
        engineTin = {
            isConnected = field("Connected", "engine.isAddedToEnergyNet"),
            EUenergy = field("EU Storage", "engine.energyStored"),
        },
        engineBronze = {
            burn = field("Burn Progress", "engine.burnTime", "engine.totalTime"),
            isShutdown = field("Shut down", "engine.shutdown"),
            fuel = field("Fuel", "engine.fuelTank.quantity", "engine.fuelTank.capacity", "engine.fuelTank.liquidId"),
            heating = field("Heating", "engine.heatingTank.quantity", "engine.heatingTank.capacity", "engine.heatingTank.liquidId"),
        },
    },
    ee = {
        collector = exchange({
            woft = field("Watch bonus", "woftFactor"),
            sun = field("Sun", "collectorSunTime", nil, "currentSunStatus"),
            accumulate = field("Accumulated", "accumulate"),
            power = { label = "Power", using = "isUsingPower", pulling = "pullingPower" },
            progress = field("Fuel progress", "currentFuelProgress"),
            klein = { label = "Klein points", val = "kleinPoints", progress = "kleinProgressScaled" },
        }),
        furnace = exchange({
            woft = field("Watch bonus", "woftFactor"),
            power = field("Pulling power", "pullingPower"),
            burn = field("Burn Progress", "furnaceBurnTime", "currentItemBurnTime", "furnaceCookTime"),
        }),
        relay = exchange({
            woft = field("Watch bonus", "woftFactor"),
            power = { label = "Power", pulling = "pullingPower", sending = "isSending" },
            klein = field("Klein star", "klein"),
            energy = field("Energy", "relayEnergyScaled", nil, "in"),
            accumulate = field("Accumulated", "accumulate"),
            burn = { label = "Burn time", val = "burnTimeRemainingScaled", val2 = "cookProgressScaled" },
        }),
        condenser = exchange({
            energy = { label = "Energy", val = "scaledEnergy", display = "displayEnergy" },
            power = { label = "Power", pulling = "pullingPower" },
            progress = field("Item progress", "currentItemProgress"),
            eternalDensity = field("Eternal Density", "eternalDensity"),
            condenseOn = field("Condensing", "condenseOn"),
            initialized = field("Initialized", "initialized"),
            attractionOn = field("Attraction", "attractionOn"),
        }),
    },
}

function get(module)
    return modules[module]
end

function getProbe(module, probe)
    return modules[module] and modules[module][probe]
end

-- One field of a Buildcraft probe, or all of them without `reading`.
function bc(probe, reading)
    local fields = modules.bc[probe]
    if fields and reading then
        return fields[reading]
    end
    return fields
end

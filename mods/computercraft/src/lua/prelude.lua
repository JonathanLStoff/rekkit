-- The standard functions that are easier in Lua. `gmatch_step` finds the next match from a place.
local create, resume, throw, step = coroutine.create, coroutine.resume, error, ...

local function pass(ok, ...)
    if ok then
        return ...
    end
    throw((...), 0)
end

function coroutine.wrap(body)
    local thread = create(body)
    return function(...)
        return pass(resume(thread, ...))
    end
end

function string.gmatch(text, pattern)
    local at = 1
    local function go(next, ...)
        if next then
            at = next
            return ...
        end
    end
    return function()
        return go(step(text, pattern, at))
    end
end

function table.foreach(t, each)
    for k, v in pairs(t) do
        local result = each(k, v)
        if result ~= nil then
            return result
        end
    end
end

function table.foreachi(t, each)
    for i = 1, #t do
        local result = each(i, t[i])
        if result ~= nil then
            return result
        end
    end
end

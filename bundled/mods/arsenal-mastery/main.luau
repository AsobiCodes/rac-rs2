--!nonstrict
-- Arsenal Mastery for Ratchet & Clank 2 (Going Commando in the USA): loads the modules, calls their setup, and dispatches
-- on_frame / events / draw to each of them. A module that is missing or fails is skipped with one log line.
-- The weapon levels come from the weapon XP the game itself keeps and saves, so the mod needs no save storage of its own.
local omni = omni

-- Log lines: written at once while the mod loads; once it runs they are queued and written one per tick (two when many wait).
local running = false
local queue, qhead, qtail = {}, 1, 0
local QUEUE_MAX = 400

local function log(msg)
	if not running then
		omni.log("[am] " .. msg)
	elseif qtail - qhead < QUEUE_MAX then
		qtail += 1
		queue[qtail] = msg
	end
end

local function flush_log()
	if qhead > qtail then return end
	local n = (qtail - qhead >= 20) and 2 or 1
	for _ = 1, n do
		if qhead > qtail then break end
		local msg = queue[qhead]
		queue[qhead] = nil
		qhead += 1
		omni.log("[am] " .. msg)
	end
	if qhead > qtail then qhead, qtail = 1, 0 end
end

if omni == nil or type(omni.has) ~= "function" or not omni.has("omni.events") then
	local a = omni or openrac -- compat: a loader of the same format names its table `openrac`
	if a ~= nil then a.log("[am] this port has no omni extension (events): Arsenal Mastery does nothing here") end
	return
end

-- Settings: read through one table so a test copy can pin values (test.luau, not shipped).
local pinned = {}
local api = {
	setting = function(key)
		local v = pinned[key]
		if v ~= nil then return v end
		return omni.setting(key)
	end,
	log = log,
}

local game = require("game")
local okg, errg = pcall(game.setup, log)
if not okg then
	log("this binding has no weapon fields (" .. string.sub(tostring(errg), 1, 100) .. "): Arsenal Mastery does nothing here")
	return
end

local files = { "tiers", "power", "panel", "test" }
local modules = {}
for _, name in ipairs(files) do
	local ok, m = pcall(require, name)
	if not ok then
		if name ~= "test" then log(name .. ": not loaded (" .. string.sub(tostring(m), 1, 100) .. ")") end
	elseif type(m) == "table" then
		if m.pin ~= nil then m.pin(pinned) end
		local oks, err = pcall(m.setup, api)
		if oks then
			table.insert(modules, { name = name, mod = m, fl = {} })
		else
			log(name .. ": setup failed (" .. string.sub(tostring(err), 1, 100) .. "), skipped")
		end
	end
end

-- A call that errors is logged (the first three times); a module whose same call errors MAX_FAILS times in a row is dropped.
local MAX_FAILS = 8

local function failed_call(i, e, what, err)
	local n = (e.fl[what] or 0) + 1
	e.fl[what] = n
	if n <= 3 then log(e.name .. "." .. what .. " failed (" .. string.sub(tostring(err), 1, 100) .. ")") end
	if n >= MAX_FAILS then
		log(e.name .. "." .. what .. " failed " .. n .. " times in a row, module dropped")
		table.remove(modules, i)
		return true
	end
	return false
end

local function dispatch(method, what, a, b, c)
	local i = 1
	while i <= #modules do
		local e = modules[i]
		local f = e.mod[method]
		local dropped = false
		if f ~= nil then
			local ok, err
			if method == "on_event" then ok, err = pcall(f, a, b, c) else ok, err = pcall(f, a, b) end
			if not ok then
				dropped = failed_call(i, e, what, err)
			elseif e.fl[what] ~= nil and e.fl[what] ~= 0 then
				e.fl[what] = 0
			end
		end
		if not dropped then i += 1 end
	end
end

for _, name in ipairs({ "level_loaded", "level_unloading", "mode", "setting", "saving", "save_loaded", "new_game" }) do
	omni.on(name, function(a, b) dispatch("on_event", "on_event(" .. name .. ")", name, a, b) end)
end

local tick = 0
omni.on_frame(function()
	tick += 1
	dispatch("on_frame", "on_frame", tick)
	dispatch("draw", "draw")
	flush_log()
end)

local names = {}
for _, e in ipairs(modules) do table.insert(names, e.name) end
log(string.format("ready: %s (%d weapons, %d ticks/s)", table.concat(names, " "), #game.list, game.tps))
running = true

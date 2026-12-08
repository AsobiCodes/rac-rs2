--!nonstrict
-- Arsenal Mastery for R&C2: levelled weapons hit harder, enemies take less the further the story is.
-- mult = level power x "Weapon damage" / enemy rebalance. Two ways to apply it, per weapon (one each):
--  (a) the default: the weapon's ITEM RECORDS (b79 D3 [C]: a shot copies item +0x70 direct / +0x74 area damage into its hit at every
--      hit, before the enemy's health is lowered, so the bonus can make the killing blow). Every form of the weapon's chain gets
--      retail x its factor, written from the retail table damage_data.luau (never the record's own value x factor: a quick save made
--      with the mod on holds scaled records). The level's item table reloads at every level load: the pass every ITEM_EVERY ticks
--      rewrites what differs (level load, quick load, level-up, evolve / Mega, settings).
--  (b) for the weapons in DELTA (empty: kept in case a weapon is found whose shots do not read the record): a look every 2 ticks at the
--      enemies near Ratchet: the health an enemy lost since the last look, when its damage record names that weapon as the last
--      attacker, is scaled (x2 = the same drop taken off once more). It can never make the killing blow. Their records stay retail.
local omni = omni
local game = require("game")
local tiers = require("tiers")
local DMG = require("damage_data")

-- slot -> true: this weapon's damage goes through (b) instead of its item records. Empty by default.
local DELTA = {}

local M = {}
local api = nil

-- Level power per level. Evolving weapons: V1-V2 on the base form, V3 = the evolved form's own damage again, V4-V8 on it.
-- Weapons that keep their form: one curve.
local MULT_EVO = { 1.00, 1.25, 1.00, 1.25, 1.55, 1.90, 2.35, 3.00 }
local MULT_FLAT = { 1.00, 1.25, 1.50, 1.80, 2.15, 2.60, 3.10, 3.75 }

-- "No worse weapon": slot -> factor for an evolved form whose retail damage (direct + area) is below its base form's at V2; filled in
-- setup from damage_data (Lava Gun and Hoverbomb Gun x1.25: their evolved forms have the base's damage). Only the evolved form (fi 1).
local FORM_FLOOR = {}

-- Story position of each level (0 Aranos .. 20 Yeedil); side levels take the nearest story planet [I].
local ORDER = { [0] = 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 12, 10, 12, 2, 1, 2 }


-- Damage record layout [C] (b78 package D, FUN_002abc58): moby +0x34 u16 flags (0x20 = has a damage record), the word at
-- moby +0x68 = the record: +0x00 f32 health, +0x04 i16 starting health, +0x17 u8 slot of the last attacker (0xff none).
-- The binding's names are used when it has them (struct `damage`, moby fields `flags` / `damage_block`).
local L = { flags = 0x34, block = 0x68, health = 0x00, max_health = 0x04, slot = 0x17 }

-- The query is nearest first; up to a dozen effect mobys sit right at Ratchet, so the list must be long enough to reach the enemies
-- (b78 M4: with 32 / 60 the Maktar arena boss at 14..80 units was in the list only now and then).
local RADIUS = 150.0
local MAX_MOBYS = 256
local skip_pass = true      -- the first pass after a level load only records health
local have_struct = nil   -- the binding has struct damage + moby.flags / damage_block
local path = "off"
local seen = {}           -- damage record -> { hp, t }
local tick = 0
local hits_logged = 0
local S = {}

local function log(s) api.log(s) end

local function read_settings()
	S.power = api.setting("level_power") ~= false
	S.dmg = tonumber(api.setting("weapon_damage")) or 1.0
	S.reb = api.setting("rebalance") or "standard"
end

local function rebalance()
	if S.reb == "off" then return 1.0 end
	local lvl = game.level()
	local p = (lvl ~= nil and ORDER[lvl] or 0) / 20
	local r = (S.reb == "hard") and (1 + 0.6 * p) or (1 + 0.25 * p)
	if game.challenge() then r *= 1.25 end
	return r
end

-- Level power of weapon wp at level t in form fi (the panel shows it too).
function M.power_at(wp, t, fi)
	if t < 1 then t = 1 elseif t > 8 then t = 8 end
	local m
	if wp.kind == "evo" or wp.kind == "evo2" then
		if fi == 0 and t >= 3 then m = MULT_EVO[2] else m = MULT_EVO[t] end
		if fi == 1 and FORM_FLOOR[wp.slot] ~= nil then m *= FORM_FLOOR[wp.slot] end
	else
		m = MULT_FLAT[t]
	end
	return m
end

-- Level power of a weapon slot now (1 for anything that is not one of the weapons).
function M.level_power(slot)
	local wp = game.by_slot[slot]
	if wp == nil then return 1.0 end
	local t, fi = tiers.level_of(slot)
	return M.power_at(wp, t, fi)
end

function M.power_on() return S.power end

function M.mult(slot)
	local m = S.power and M.level_power(slot) or 1.0
	return m * S.dmg / rebalance()
end

-- (b) health deltas ----------------------------------------------------------------------------------------------------------------
local function record_of(m)
	local flags, blk
	if have_struct then
		local mo = omni.struct("moby", m)
		flags, blk = mo.flags, mo.damage_block
	else
		flags, blk = omni.read("u16", m + L.flags), omni.read("u32", m + L.block)
	end
	if flags == nil or (flags // 0x20) % 2 == 0 or blk == nil or blk < 0x100000 or blk >= 0x2000000 then return nil end
	local rec = omni.read("u32", blk)
	if rec == nil or rec < 0x100000 or rec >= 0x2000000 then return nil end
	return rec
end

local function read_rec(rec)
	if have_struct then
		local d = omni.struct("damage", rec)
		return d.health, d.last_slot, d.max_health
	end
	return omni.read("f32", rec + L.health), omni.read("u8", rec + L.slot), omni.read("i16", rec + L.max_health)
end

-- The pass reads only the health (one read per record); the rest only when it dropped.
local function read_health(rec)
	return omni.read("f32", rec + L.health)
end

local function write_health(rec, v)
	if have_struct then omni.struct_set("damage", rec, "health", v) else omni.write("f32", rec + L.health, v) end
end

-- Levels whose code never fills the record's last-attacker slot (no copy of FUN_002aa108, or one that is never called: Dobbo).
local NO_RESOLVER = { [5] = true, [9] = true, [10] = true, [21] = true, [24] = true, [25] = true }

local function tracked(slot)
	local wp = game.by_slot[slot]
	if wp == nil then return false end
	if wp.kind == "wrench" then return true end
	local ok, owned = pcall(function() return wp.f.owned end)
	return ok and owned ~= 0
end

-- The weapon that made a drop: the record's last-attacker slot, which the game rewrites at every hit (turrets and other helpers name
-- their own slot); nil (no change) for anything else, 0xff = not one of Ratchet's weapons (barrels, falls, enemies; review B-M4).
-- Only on the levels that never fill the slot: the weapon in Ratchet's hand.
local function attacker(slot)
	local lvl = game.level()
	if lvl ~= nil and NO_RESOLVER[lvl] then
		local h = game.held()
		if tracked(h) then return h end
		return nil
	end
	if type(slot) == "number" and tracked(slot) then return slot end
	return nil
end

local function hero_moby()
	local ok, v = pcall(function() return omni.fields.rac2.hero.moby end)
	if ok and type(v) == "number" then return v end
	ok, v = pcall(function() return omni.fields.omni.hero.moby end)
	if ok and type(v) == "number" then return v end
	return 0
end

-- Test copies only (never set by the shipped mod): log every drop, the kills and the pass's cost.
M.debug = false
M.killed = {}             -- test copies: { m, rec, t } of the enemies the extra left at FLOOR
local dbg = { n = 0, ms_sum = 0, ms_max = 0, passes = 0, kills = 0, extra_kills = 0 }

-- The sweep (every SWEEP ticks) finds the damage records near Ratchet; the pass (every 2 ticks) only reads their health. A drop is
-- acted on only after the moby is checked to still own the record, so a freed record is never written.
local SWEEP = 16
local FLOOR = 0.01        -- the least health the extra damage leaves (see delta_pass)
local watch = {}          -- { m = moby, rec = record }
local need_sweep = true

local function sweep()
	need_sweep = false
	local x, y, z = game.hero_pos()
	if x == nil then
		watch = {}
		return
	end
	local ok, list = pcall(omni.mobys, { near = { x, y, z }, radius = RADIUS, max = MAX_MOBYS })
	if not ok or type(list) ~= "table" then return end
	local hero = hero_moby()
	local w = {}
	for _, m in ipairs(list) do
		if m ~= hero then
			local okr, rec = pcall(record_of, m)
			if okr and rec ~= nil then
				-- a dead record cannot drop any more; a respawn that refills it is found by the next sweep
				local hp = read_health(rec)
				if type(hp) == "number" and hp > 0 then table.insert(w, { m = m, rec = rec }) end
			end
		end
	end
	watch = w
end

local function owns(m, rec)
	local okr, r = pcall(record_of, m)
	return okr and r == rec
end

local function delta_pass()
	local first = skip_pass
	skip_pass = false
	for _, e in ipairs(watch) do
		local m, rec = e.m, e.rec
		local hp = read_health(rec)
		local prev = seen[rec]
		if prev ~= nil and prev.m ~= m then prev = nil end
		local slot, mx = nil, nil
		if type(hp) == "number" and (prev == nil or hp < prev.hp) then
			local _
			_, slot, mx = read_rec(rec)
			-- a record that now belongs to another kind of enemy starts fresh (no drop across a reuse)
			if prev ~= nil and prev.mx ~= mx then prev = nil end
		elseif prev ~= nil then
			slot, mx = prev.slot, prev.mx
		end
		if type(hp) == "number" and type(mx) == "number" and mx > 0 then
			if not first and prev ~= nil and hp < prev.hp and prev.hp > 0 and owns(m, rec) then
				local drop = prev.hp - hp
				local who = attacker(slot)
				if who ~= nil and not DELTA[who] then who = nil end -- (a) scales this weapon already
				local mult = (who ~= nil) and M.mult(who) or 1.0
				local nhp = hp
				-- Only hits the enemy survived are scaled. The enemy's own code decides death right where it subtracts the hit, so health
				-- the mod takes below 0 afterwards leaves a "dead" enemy that never dies (b78 M4, Maktar 0058: no death, no bolts); the
				-- extra stops at FLOOR and the next hit kills through the game's own path. A killing hit is never given health back.
				if hp > 0 then
					if mult > 1.001 then
						nhp = math.max(hp - drop * (mult - 1.0), math.min(hp, FLOOR))
					elseif mult < 0.999 then
						nhp = math.min(hp + drop * (1.0 - mult), mx)
					end
				end
				if nhp ~= hp then
					write_health(rec, nhp)
					nhp = read_health(rec) or nhp -- the f32 RAM keeps (0.01 is stored as 0.0099999998: no false drop next pass)
				end
				if M.debug or (nhp ~= hp and hits_logged < 12) then
					if hits_logged < 120 then
						hits_logged += 1
						log(string.format("hit rec 0x%x by %s slot17 %s: health %.2f -> %.2f, x%.2f -> %.2f%s", rec,
							who and game.by_slot[who].name or "?", tostring(slot), prev.hp, hp, mult, nhp,
							(hp > 0 and nhp <= FLOOR) and " LEFT AT THE FLOOR" or ""))
					end
				end
				if hp <= 0 then dbg.kills += 1 end
				if hp > 0 and nhp <= FLOOR then
					dbg.extra_kills += 1
					if M.debug then table.insert(M.killed, { m = m, rec = rec, t = tick }) end
				end
				hp = nhp
			end
			if prev ~= nil then
				prev.hp, prev.t, prev.slot = hp, tick, slot
			else
				seen[rec] = { hp = hp, t = tick, slot = slot, m = m, mx = mx }
			end
		end
	end
end

-- (a) item records ------------------------------------------------------------------------------------------------------------------
local ITEM_SIZE = 0xe0
local OFF_D, OFF_A = 0x70, 0x74
local ITEM_EVERY = 10     -- ticks between two passes over the records (all 84: about 170 reads)
local item_warned = {}    -- item id -> true: its record held a value no factor of retail explains (logged once per level)
local writes_logged = 0
M.item_writes = 0         -- test copies: records written so far

local function near(a, b) return math.abs(a - b) <= 1e-5 * math.max(1.0, math.abs(b)) end

-- The record's value is retail, or retail x one factor in 0.05..25 on both words (this mod's own earlier write, also out of a quick
-- save made with the mod on). Anything else is not touched: another table, another disc revision or another mod's write.
local function plausible(cd, ca, rd_, ra)
	if type(cd) ~= "number" or type(ca) ~= "number" or cd ~= cd or ca ~= ca then return false end
	local k = nil
	for _, p in ipairs({ { cd, rd_ }, { ca, ra } }) do
		local cur, ret = p[1], p[2]
		if ret == 0 then
			if cur ~= 0 then return false end
		else
			local r = cur / ret
			if r < 0.05 or r > 25 then return false end
			if k ~= nil and not near(r, k) then return false end
			k = r
		end
	end
	return true
end

local function put_item(b, wp, id, f)
	local d = DMG.items[id]
	if d == nil then return end
	local a = b + ITEM_SIZE * id
	local cd, ca = omni.read("f32", a + OFF_D), omni.read("f32", a + OFF_A)
	local wd, wa = d[1] * f, d[2] * f
	if type(cd) == "number" and type(ca) == "number" and near(cd, wd) and near(ca, wa) then return end
	if not plausible(cd, ca, d[1], d[2]) then
		if not item_warned[id] then
			item_warned[id] = true
			log(string.format("item 0x%02x (%s) holds %s / %s, retail %g / %g: not written", id, wp.name, tostring(cd), tostring(ca), d[1], d[2]))
		end
		return
	end
	if d[1] ~= 0 then omni.write("f32", a + OFF_D, wd) end
	if d[2] ~= 0 then omni.write("f32", a + OFF_A, wa) end
	M.item_writes += 1
	if M.debug or writes_logged < 40 then
		writes_logged += 1
		log(string.format("damage %s item 0x%02x: %g / %g -> %g / %g (x%.3f)", wp.name, id, cd, ca, wd, wa, f))
	end
end

-- The factor of one form fi of a weapon at level t (1 for a weapon of DELTA: its records stay retail).
local function form_factor(wp, t, fi, rest)
	if DELTA[wp.slot] then return 1.0 end
	local m = S.power and M.power_at(wp, t, fi) or 1.0
	return m * rest
end

local function item_pass()
	local b = game.items_base()
	if b == nil then return end
	local rest = S.dmg / rebalance()
	for _, wp in ipairs(game.list) do
		local c = DMG.chains[wp.slot]
		if c ~= nil and tiers.level_known(wp.slot) then
			local t = tiers.level_of(wp.slot)
			for i, id in ipairs(c) do
				put_item(b, wp, id, form_factor(wp, t, i - 1, rest))
			end
		end
	end
end

-- Test copies: the factor the records of slot `slot`'s form `fi` should hold now.
function M.item_factor(slot, fi)
	local wp = game.by_slot[slot]
	if wp == nil then return 1.0 end
	local t = tiers.level_of(slot)
	return form_factor(wp, t, fi or 0, S.dmg / rebalance())
end

local function floors()
	for slot, c in pairs(DMG.chains) do
		local wp = game.by_slot[slot]
		if wp ~= nil and (wp.kind == "evo" or wp.kind == "evo2") and #c >= 2 then
			local bd, ed = DMG.items[c[1]], DMG.items[c[2]]
			local sb, se = bd[1] + bd[2], ed[1] + ed[2]
			if se > 0 and sb * MULT_EVO[2] > se * 1.001 then FORM_FLOOR[slot] = sb * MULT_EVO[2] / se end
		end
	end
end

function M.setup(a)
	api = a
	read_settings()
	floors()
	local okc, okd = pcall(function()
		local probe = omni.struct("damage", 0x100000)
		local _ = probe.health
		local mo = omni.struct("moby", 0x100000)
		local _ = mo.flags
		local _ = mo.damage_block
		return true
	end)
	have_struct = okc and okd == true
	path = "item records"
	if next(DELTA) ~= nil then
		if omni.has("omni.mobys") then
			path ..= " + health deltas for some weapons"
		else
			log("no moby table: the weapons of the health-delta list stay retail")
		end
	end
	log("damage: " .. path .. (have_struct and " (binding structs)" or " (record layout of the mod)"))
end

function M.on_event(name)
	if name == "level_loaded" then
		seen = {}
		watch = {}
		need_sweep = true
		skip_pass = true
		item_warned = {}
	elseif name == "setting" then
		read_settings()
	end
end

local epoch = 0

function M.on_frame(t)
	tick = t
	-- a load (game.epoch): health seen before it is not a drop
	if game.epoch ~= epoch then
		epoch = game.epoch
		seen, watch, need_sweep, skip_pass = {}, {}, true, true
	end
	if t % 50 == 0 then read_settings() end
	if t % ITEM_EVERY == 0 then
		if not M.debug then
			item_pass()
		else
			local c0 = os.clock()
			item_pass()
			local ms = (os.clock() - c0) * 1000
			dbg.ip = (dbg.ip or 0) + 1
			dbg.ip_sum = (dbg.ip_sum or 0) + ms
			if ms > (dbg.ip_max or 0) then dbg.ip_max = ms end
			if dbg.ip % 100 == 0 then
				log(string.format("item pass cost: mean %.3f ms, max %.3f ms over %d passes; records written %d", dbg.ip_sum / dbg.ip,
					dbg.ip_max, dbg.ip, M.item_writes))
			end
		end
	end
	if next(DELTA) == nil or t % 2 ~= 0 then return end
	if t % 250 == 0 then
		for r, v in pairs(seen) do
			if t - v.t > 250 then seen[r] = nil end
		end
	end
	local do_sweep = need_sweep or t % SWEEP == 0
	if not M.debug then
		if do_sweep then sweep() end
		delta_pass()
		return
	end
	local c0 = os.clock()
	if do_sweep then sweep() end
	local c1 = os.clock()
	delta_pass()
	local ms = (os.clock() - c0) * 1000
	dbg.passes += 1
	dbg.ms_sum += ms
	if ms > dbg.ms_max then dbg.ms_max = ms end
	if do_sweep then
		dbg.sweeps = (dbg.sweeps or 0) + 1
		dbg.sw_sum = (dbg.sw_sum or 0) + (c1 - c0) * 1000
	end
	if dbg.passes % 100 == 0 then
		log(string.format("pass cost: mean %.3f ms (sweeps %d, mean %.3f ms), max %.3f ms over %d passes; watched %d; kills %d (left at the floor %d)",
			dbg.ms_sum / dbg.passes, dbg.sweeps or 0, (dbg.sw_sum or 0) / math.max(1, dbg.sweeps or 0), dbg.ms_max, dbg.passes, #watch,
			dbg.kills, dbg.extra_kills))
	end
end

-- Test copies: the retail table and the DELTA list (a test may put a slot in it).
M.DMG = DMG
M.DELTA = DELTA

return M

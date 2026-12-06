--!nonstrict
-- Arsenal Mastery for R&C2: weapon levels V1..V8 from each weapon's own retail XP (saved on the card by the game itself).
-- Per slot: the level from tiers_data, the XP rate, the item threshold that drives retail's own level-up check and HUD bar,
-- the form the level asks for (evolved at V3, Mega / Ultra by the Mega setting), retail's upgrade scene for every level-up,
-- the pause-page badges, and the XP retail's Mega purchase takes away.
local omni = omni
local game = require("game")

local M = {}
local api = nil

local PER_TICK = 5        -- slots looked at per tick (25 weapons = a whole pass every 5 ticks)
local SCENE_GAP = 150     -- ticks between two upgrade scenes
local LOAD_CALM = 100     -- ticks after a level load before the mod starts a scene
local XP_JUMP = 20000     -- a larger XP change between two looks is a load, not a kill (no XP rate on it)

local st = {}             -- slot -> { xp, fi, tier, shown, acc, badge, prog }
local cursor = 1
local tick = 0
local mode = "unknown"
local level_tick = 0
local last_scene = -10000
local forced = {}         -- slot -> true while the mod calls evolve itself
local quiet = {}          -- slot -> true: the evolve was skipped, so retail's upgrade message after it is not shown
local epoch = 0           -- game.epoch seen last (quick-load guess)
local jumps_logged = 0
local evolve_fn, scene_fn = nil, nil
local listeners = {}
local S = {}              -- settings of this pass

local function log(s) api.log(s) end

local function read_settings()
	S.cap = api.setting("level_cap") or "standard"
	S.mega = api.setting("mega") or "keep"
	S.scene = api.setting("scene") or "every"
	S.rate = tonumber(api.setting("xp_rate")) or 1.0
	S.badges = api.setting("xp_display") ~= false
	local sl = api.setting("start_level")
	S.floor = 1
	if type(sl) == "string" and sl ~= "off" then S.floor = tonumber(string.sub(sl, 2)) or 1 end
	S.cm = game.challenge()
end

local function cap_now()
	if S.cap == "all8" or S.cm then return 8 end
	return 5
end

-- XP a weapon needs for level n (2..8). "All 8 in the first game" squeezes V4..V8 towards V3.
local function need(wp, n)
	local v = wp.xp[n - 1]
	if n >= 4 and S.cap == "all8" then
		local v3 = wp.xp[2]
		v = v3 + (v - v3) / 2.5
	end
	return math.floor(v)
end

local function tier_of(wp, xp)
	local cap = cap_now()
	local t = 1
	for n = 2, cap do
		if xp >= need(wp, n) then t = n else break end
	end
	if S.floor > t then t = math.min(S.floor, 8) end
	return t
end

local function progress(wp, xp, t)
	if t >= cap_now() then return 255 end
	local lo = (t >= 2) and need(wp, t) or 0
	local hi = need(wp, t + 1)
	if xp <= lo or hi <= lo then return 0 end
	return math.min(255, math.floor((xp - lo) * 255 / (hi - lo)))
end

-- The form index level t asks for (never below the current one: the mod never takes a form away).
local function desired(wp, t, cur, len)
	local k = wp.kind
	local d = 0
	if k == "evo" or k == "evo2" then
		if t >= 3 then d = 1 end
		if k == "evo" and S.cm then
			if S.mega == "level" and t >= 6 then d = 2 end
			if t >= 8 and (cur >= 2 or S.mega == "level") then d = 3 end
		end
	elseif k == "two" then
		if S.cm and S.mega == "level" and t >= 6 then d = 1 end
	end
	if d < cur then d = cur end
	if d > len - 1 then d = len - 1 end
	return d
end

-- The threshold (XP / 32) for the current item: retail's per-frame check starts the upgrade scene when the weapon in hand reaches it,
-- and retail's HUD bar fills towards it. 0 = no check (full bar).
local function want_threshold(wp, xp, t, cur, len)
	local cap = cap_now()
	if S.scene == "v3" then
		for n = t + 1, cap do
			if desired(wp, n, cur, len) > cur then return math.ceil(need(wp, n) / 32) end
		end
		return 0
	end
	if t >= cap then return 0 end
	return math.ceil(need(wp, t + 1) / 32)
end

local function emit(wp, old, new, fi)
	for _, f in ipairs(listeners) do pcall(f, wp, old, new, fi) end
end

-- Writes the current item's threshold for this slot when it differs (also right after a hook, else retail's check fires again).
-- Only while the evolve hook is bound: without it retail's own evolve would act on the mod's thresholds (review B-m1).
local function put_threshold(wp, xp, t, cur, len)
	if wp.kind == "wrench" or evolve_fn == nil then return end
	local c = game.chain(wp)
	if c == nil then return end
	local id = c[cur + 1]
	local want = want_threshold(wp, xp, t, cur, len)
	local it = game.item(id)
	if it == nil then return end
	if it.threshold ~= want then game.set_threshold(id, want) end
end

-- Current words of one slot: xp, form index, chain length (nil when the slot cannot be read now).
local function look(wp)
	local xp, form, owned = game.read(wp)
	-- the OmniWrench's owned byte stays 0 (it is always there; review B-M1)
	if type(xp) ~= "number" or (owned == 0 and wp.kind ~= "wrench") then return nil end
	local fi, len = game.form_index(wp, form)
	if fi == nil then return nil end
	return xp, fi, len
end

-- A scene ends with retail's evolve: without the evolve hook it would evolve the weapon on (Heavy Lancer -> Mega).
local function scene_ok(wp) return wp.kind ~= "wrench" and scene_fn ~= nil and evolve_fn ~= nil end

-- Does retail's own per-frame check test this item at all (tier-0 items; in Challenge Mode also the later ones but Ultra)?
local function retail_tests(wp, cur)
	local c = game.chain(wp)
	if c == nil then return false end
	local it = game.item(c[cur + 1])
	if it == nil then return false end
	return it.tier == 0 or (S.cm and #c ~= 1 and it.tier ~= 3)
end

-- Can retail's own check start the scene for this slot now (it then needs no help from the mod)?
local function retail_fires(wp, xp, cur)
	local c = game.chain(wp)
	if c == nil then return false end
	local it = game.item(c[cur + 1])
	if it == nil then return false end
	local thr = it.threshold
	if thr <= 0 or (xp // 32) < thr then return false end
	return retail_tests(wp, cur)
end

local function call_evolve(wp, xp, cur)
	local c = game.chain(wp)
	game.set_threshold(c[cur + 1], xp // 32) -- evolve raises the XP to threshold * 32 when below it: keep it where it is
	forced[wp.slot] = true
	local ok, err = pcall(evolve_fn, wp.slot)
	forced[wp.slot] = nil
	if not ok then log("evolve call failed: " .. string.sub(tostring(err), 1, 80)) end
	return ok
end

local function step(wp)
	local s = st[wp.slot]
	local xp, fi, len = look(wp)
	if xp == nil then return end
	if s == nil then
		s = { acc = 0 }
		st[wp.slot] = s
	end
	-- Retail's Mega purchase sets the XP to exactly 0: put it back (the level stays). (A load that brings a higher form and less XP
	-- is not a purchase: review B-m3.)
	if s.xp ~= nil and s.fi ~= nil and fi > s.fi and xp == 0 and s.xp > 0
		and ((wp.kind == "evo" and fi == 2) or (wp.kind == "two" and fi == 1)) then
		game.write_xp(wp, s.xp)
		log(string.format("%s: Mega bought, XP %d kept", wp.name, s.xp))
		xp = s.xp
	elseif s.xp ~= nil and s.fi == fi and S.rate ~= 1.0 then
		local d = xp - s.xp
		if d > 0 and d < XP_JUMP then
			s.acc += d * (S.rate - 1.0)
			local n = (s.acc >= 0) and math.floor(s.acc) or -math.floor(-s.acc)
			if n ~= 0 then
				s.acc -= n
				xp = math.max(0, xp + n)
				game.write_xp(wp, xp)
			end
		end
	end
	s.xp, s.fi = xp, fi
	local t = tier_of(wp, xp)
	if s.tier == nil then
		-- levels reached before this session (or before this load) get no scene; one that still waited for its scene before a travel
		-- keeps waiting when the XP is the same (review B-m4)
		s.tier, s.shown = t, t
		if s.keep_xp ~= nil and s.keep_xp == xp and s.keep_shown ~= nil then s.shown = math.min(s.keep_shown, t) end
		s.keep_xp, s.keep_shown = nil, nil
	elseif t > s.tier then
		local old = s.tier
		s.tier = t
		log(string.format("%s: V%d -> V%d (XP %d, %s)", wp.name, old, t, xp, game.form_name(wp, fi)))
		emit(wp, old, t, fi)
	elseif t < s.tier then
		s.tier = t
		if s.shown > t then s.shown = t end
	end
	put_threshold(wp, xp, t, fi, len)
	-- The form the level asks for.
	local d = desired(wp, t, fi, len)
	local held = game.held()
	if d > fi and evolve_fn ~= nil and mode == "gameplay" and (S.scene == "off" or not scene_ok(wp)) then
		if call_evolve(wp, xp, fi) then
			log(string.format("%s: form %d -> %d without a scene", wp.name, fi, d))
			s.shown = t
		end
	elseif s.tier > s.shown or d > fi then
		-- A level-up waits for its scene ("every"); a form change always gets one (it ends with retail's evolve).
		local wants = (S.scene == "every" and s.tier > s.shown) or (S.scene ~= "off" and d > fi)
		if not wants or not scene_ok(wp) then
			s.shown = s.tier
		elseif mode == "gameplay" and held == wp.slot and tick - last_scene > SCENE_GAP and tick - level_tick > LOAD_CALM
			and not retail_fires(wp, xp, fi) and not game.hand_ok(wp.slot) then
			if s.waits ~= s.tier then
				s.waits = s.tier
				log(string.format("%s: the V%d scene waits until Ratchet stands with the weapon (%s)", wp.name, s.tier, game.hero_words()))
			end
		elseif mode == "gameplay" and held == wp.slot and tick - last_scene > SCENE_GAP and tick - level_tick > LOAD_CALM
			and not retail_fires(wp, xp, fi) then
			local c = game.chain(wp)
			last_scene = tick
			if retail_tests(wp, fi) then
				-- Retail's own check tests this item: let it start the scene, with its own in-hand tests (review B-M2). The threshold
				-- goes back to the mod's value on this slot's next look (5 ticks) or in the hooks; retail's not-in-hand path evolves
				-- instead (on_evolve decides as always) and the mod asks again after SCENE_GAP.
				game.set_threshold(c[fi + 1], math.max(1, xp // 32))
				if s.armed ~= s.tier then
					s.armed = s.tier
					log(string.format("%s: the game's check starts the upgrade scene for V%d", wp.name, s.tier))
				end
			else
				local it = game.item(c[fi + 1])
				local nx = it and it.next or 0
				s.shown = s.tier
				local ok, err = pcall(scene_fn, wp.slot, nx)
				log(string.format("%s: mod starts the upgrade scene for V%d (ok=%s%s)", wp.name, s.tier, tostring(ok),
					ok and "" or (" " .. string.sub(tostring(err), 1, 60))))
			end
		end
	end
	-- Pause Weapons page: "V<n>" and the bar inside the level.
	local b, p = 0, 0
	if S.badges then b, p = t, progress(wp, xp, t) end
	if s.badge ~= b then wp.f.badge = b; s.badge = b end
	if s.prog ~= p then wp.f.badge_progress = p; s.prog = p end
end

-- Hooks ------------------------------------------------------------------------------------------------------------------------
local function on_evolve(original, slot)
	local wp = game.by_slot[slot]
	if wp == nil or wp.kind == "wrench" or forced[slot] then
		original(slot)
		return
	end
	local ok, xp, fi, len = pcall(look, wp)
	if not ok or xp == nil then
		-- Right after a load the mod has not found the level's item table yet, so retail's own thresholds act (in Challenge Mode a Mega
		-- weapon would turn Ultra early, review B-M3): the evolve waits until the table is known (retail asks again every frame).
		if game.items_base() == nil then
			quiet[slot] = true
			return
		end
		original(slot)
		return
	end
	read_settings()
	local t = tier_of(wp, xp)
	local d = desired(wp, t, fi, len)
	local s = st[slot]
	if d > fi then
		game.set_threshold(game.chain(wp)[fi + 1], xp // 32)
		original(slot)
		local ok2, xp2, fi2, len2 = pcall(look, wp)
		if ok2 and xp2 ~= nil then
			if s ~= nil then s.xp, s.fi = xp2, fi2 end
			pcall(put_threshold, wp, xp2, tier_of(wp, xp2), fi2, len2)
			log(string.format("%s: evolve allowed at V%d: %s", wp.name, t, game.form_name(wp, fi2)))
		end
	else
		pcall(put_threshold, wp, xp, t, fi, len)
		quiet[slot] = true
		log(string.format("%s: evolve skipped at V%d (stays %s)", wp.name, t, game.form_name(wp, fi)))
	end
end

-- Retail's message box right after evolve ("X upgraded to Y!"): not shown after a skipped evolve (it would name the old pair).
local function on_message(original, slot)
	if quiet[slot] then
		quiet[slot] = nil
		return
	end
	original(slot)
end

local function on_scene(original, slot, next_item)
	local wp = game.by_slot[slot]
	if wp == nil or wp.kind == "wrench" then
		original(slot, next_item)
		return
	end
	local s = st[slot]
	local ok, xp, fi, len = pcall(look, wp)
	-- No scene from retail's own thresholds before the mod knows the level's item table (review B-M3; "no original = no scene").
	if (not ok or xp == nil) and game.items_base() == nil and evolve_fn ~= nil then return end
	last_scene = tick
	if ok and xp ~= nil then
		read_settings()
		local t = tier_of(wp, xp)
		if s ~= nil then
			if t > (s.tier or 0) then
				local old = s.tier or t
				s.tier = t
				if old < t then
					log(string.format("%s: V%d -> V%d (XP %d, %s; the game's own check)", wp.name, old, t, xp, game.form_name(wp, fi)))
					emit(wp, old, t, fi)
				end
			end
			s.shown = math.max(s.shown or 0, t)
		end
		pcall(put_threshold, wp, xp, t, fi, len)
	end
	if S.scene == "off" then
		log(wp.name .. ": upgrade scene skipped (setting)")
		return
	end
	original(slot, next_item)
end

-- Module interface -------------------------------------------------------------------------------------------------------------
function M.on_level(f) table.insert(listeners, f) end

-- Level and form index of a slot as the mod sees them now (1, 0 when unknown).
function M.level_of(slot)
	local s = st[slot]
	if s == nil or s.tier == nil then return 1, 0 end
	return s.tier, s.fi or 0
end

-- True once the slot's level has been worked out since the last load (power writes no damage for a slot before that).
function M.level_known(slot)
	local s = st[slot]
	return s ~= nil and s.tier ~= nil
end

-- A level-up whose scene has not played yet (the panel waits for it while the weapon is in hand).
function M.scene_pending(slot)
	local s = st[slot]
	return s ~= nil and s.tier ~= nil and s.shown ~= nil and s.tier > s.shown and S.scene ~= "off"
end

function M.setup(a)
	api = a
	read_settings()
	local okm, m = pcall(function() return omni.mode() end)
	if okm and type(m) == "string" then mode = m end
	local he = omni.has("rac2.omni.weapon.evolve")
	local hs = omni.has("rac2.omni.weapon.scene_start")
	if he then
		omni.hook("rac2.omni.weapon.evolve", on_evolve)
		evolve_fn = omni.fn("rac2.omni.weapon.evolve")
	else
		log("no hook rac2.omni.weapon.evolve: levels count, but no weapon evolves by level (retail evolving stays)")
	end
	if hs then
		omni.hook("rac2.omni.weapon.scene_start", on_scene)
		scene_fn = omni.fn("rac2.omni.weapon.scene_start")
	else
		log("no hook rac2.omni.weapon.scene_start: no upgrade scenes for the mod's levels")
	end
	if omni.has("rac2.omni.weapon.upgrade_message") then omni.hook("rac2.omni.weapon.upgrade_message", on_message) end
end

-- After a load: every slot is looked at again from its words (a level-up still waiting for its scene is remembered, see step).
local function forget()
	level_tick = tick
	quiet = {}
	for _, s in pairs(st) do
		if s.tier ~= nil then s.keep_xp, s.keep_shown = s.xp, s.shown end
		s.xp, s.fi, s.tier, s.shown, s.badge, s.prog, s.armed = nil, nil, nil, nil, nil, nil, nil
	end
end

function M.on_event(name, a)
	if name == "level_loaded" then
		game.reset_level()
		game.set_in_level(true)
		forget()
	elseif name == "level_unloading" then
		game.set_in_level(false)
	elseif name == "saving" or name == "save_loaded" or name == "new_game" then
		game.card_event(name)
	elseif name == "mode" then
		mode = a
	elseif name == "setting" then
		read_settings()
		for _, s in pairs(st) do s.badge, s.prog = nil, nil end
	end
end

function M.on_frame(t)
	tick = t
	game.poll_load()
	if game.epoch ~= epoch then
		epoch = game.epoch
		forget()
		if jumps_logged < 20 then
			jumps_logged += 1
			log("a load (card event, or the hero jumped / the bolts went down: a quick load or a respawn): the weapons are looked at again")
		end
	end
	if not game.tick() then return end
	if cursor == 1 then read_settings() end
	local list = game.list
	for _ = 1, PER_TICK do
		local wp = list[cursor]
		cursor += 1
		if cursor > #list then cursor = 1 end
		local ok, err = pcall(step, wp)
		if not ok then
			-- One weapon that cannot be read must not stop the others: log it twice, then keep quiet about it.
			wp.fails = (wp.fails or 0) + 1
			if wp.fails <= 2 then log(wp.name .. ": " .. string.sub(tostring(err), 1, 100)) end
		end
	end
end

M.need = need
M.cap_now = cap_now
return M

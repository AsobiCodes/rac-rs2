--!nonstrict
-- Arsenal Mastery for R&C2: a level-up panel (Ratchet: Deadlocked style) in the game's font: the weapon's icon, its name and the new
-- level, and the damage bonus counting up from the old level's value (or "Evolved from ..." when the form changed).
-- Shown in play only (it waits through the upgrade scene and pauses while a menu is open), one at a time.
local omni = omni
local game = require("game")
local tiers = require("tiers")
local power = require("power")

local M = {}
local api = nil

local SECONDS, COUNT_S, FADE_S = 3.5, 1.0, 0.25
local CALM = 15               -- ticks of play before a panel starts
local X, Y, W, H = 146, 292, 220, 54
local ICON = 36
local COLOR = { 0xFFFFFFFF, 0xFFFFFFFF, 0x8FDcFFFF, 0x8FDCFFFF, 0xFFD24AFF, 0xFF8AF0FF, 0xFF8AF0FF, 0xFF6A4AFF }

-- Icons of the evolved forms (package A names); other forms draw the base weapon's picture.
local EVOLVED_ICON = {
	lancer = "heavy_lancer", blitz_gun = "blitz_cannon", minirocket_tube = "megarocket_cannon", hoverbomb_gun = "tetrabomb_gun",
	gravity_bomb = "mini_nuke", bouncer = "heavy_bouncer",
}

local queue = {}
local mode = "unknown"
local calm = 0
local tps = 50
local icon_ok = {}
local can_draw = false

local function with_alpha(c, a)
	a = math.floor(math.max(0, math.min(255, a)))
	return c - (c % 256) + math.floor((c % 256) * a / 255)
end

local function icon_name(wp, fi)
	if fi ~= nil and fi >= 1 and EVOLVED_ICON[wp.name] ~= nil then
		local n = "weapon." .. EVOLVED_ICON[wp.name]
		if icon_ok[n] then return n end
	end
	local n = "weapon." .. wp.name
	if icon_ok[n] then return n end
	return nil
end

local function push(wp, old, new, fi)
	if api.setting("panel") == false then return end
	for _, p in ipairs(queue) do
		if p.wp == wp and not p.started then
			p.new = new
			return
		end
	end
	table.insert(queue, { wp = wp, old = old, new = new, fi0 = fi, age = 0, started = false })
	if #queue > 6 then table.remove(queue, 1) end
end

function M.setup(a)
	api = a
	if not omni.has("omni.draw") then
		api.log("panel: this host cannot draw, level-up panel off")
		return
	end
	can_draw = true
	tps = game.tps
	local oki, names = pcall(omni.draw.icons)
	if oki and type(names) == "table" then
		for _, n in ipairs(names) do icon_ok[n] = true end
	end
	tiers.on_level(push)
end

function M.on_event(name, a)
	if name == "mode" then
		mode = a
		if a ~= "gameplay" then calm = 0 end
	elseif name == "level_loaded" then
		-- a panel that has not started yet still shows in the next level (review B-m4)
		local q = {}
		for _, p in ipairs(queue) do
			if not p.started then table.insert(q, p) end
		end
		queue = q
	end
end

function M.on_frame()
	if mode == "gameplay" then calm += 1 end
end

local function draw_one(d, p)
	local wp = p.wp
	local life, fade = SECONDS * tps, FADE_S * tps
	local a = 255
	if p.age < fade then a = 255 * p.age / fade elseif p.age > life - fade then a = 255 * (life - p.age) / fade end
	local t, fi = tiers.level_of(wp.slot)
	if t < p.new then t = p.new end
	local col = with_alpha(COLOR[math.min(t, 8)] or 0xFFFFFFFF, a)
	local shadow = with_alpha(0x000000FF, a)
	d.rect(X, Y, W, H, with_alpha(0x0A1428FF, a * 0.75), { layer = "hud" })
	d.rect(X, Y, W, 2, with_alpha(col, a), { layer = "hud" })
	local tx = X + 10
	local iname = icon_name(wp, fi)
	if iname ~= nil then
		pcall(d.icon, X + 8, Y + (H - ICON) / 2, ICON, ICON, iname, { tint = with_alpha(0xFFFFFFFF, a), layer = "hud" })
		tx = X + 8 + ICON + 8
	end
	d.text(tx, Y + 8, string.format("%s  V%d", game.form_name(wp, fi), t), { size = 0.9, color = col, shadow = shadow, layer = "hud" })
	local line
	if p.fi_start ~= nil and fi > p.fi_start then
		line = "Evolved from " .. game.form_name(wp, p.fi_start)
	elseif power.power_on() then
		-- The game font has no "%": the damage factor is shown as "x1.25".
		local from = power.power_at(wp, p.old, p.fi_start or fi)
		local to = power.power_at(wp, t, fi)
		local k = math.min(1, p.age / (COUNT_S * tps))
		local now = from + (to - from) * k
		line = string.format("Damage x%.2f  ->  x%.2f", from, now)
	else
		line = "Level up"
	end
	d.text(tx, Y + 30, line, { size = 0.7, color = with_alpha(0xE8F0FFFF, a), shadow = shadow, layer = "hud" })
end

function M.draw()
	if not can_draw or #queue == 0 or mode ~= "gameplay" then return end
	local p = queue[1]
	if not p.started then
		if calm < CALM then return end
		-- Wait while the weapon is in hand and its upgrade scene is about to start.
		if tiers.scene_pending(p.wp.slot) and game.held() == p.wp.slot then return end
		p.started = true
		local _, fi = tiers.level_of(p.wp.slot)
		p.fi_start = math.min(p.fi0 or fi, fi)
	end
	p.age += 1
	if p.age >= SECONDS * tps then
		table.remove(queue, 1)
		return
	end
	draw_one(omni.draw, p)
end

return M

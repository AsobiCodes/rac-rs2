--!nonstrict
-- Arsenal Mastery for R&C2: everything the mod reads or writes in the game goes through here.
-- Only names of the binding are used (fields rac2.weapon.<name>.*, rac2.level, rac2.challenge, rac2.weapon.slot, hero.position.*,
-- the struct `item`, the moby table). The level's item table sits at another address in every level image; the binding's window
-- `rac2.items` cannot be read by omni.read / omni.struct (they take game memory addresses only), so the table's game address comes
-- from the field rac2.item_table (build 79 on) or, on older exes, is found here by the same content rule as the host's (records
-- 22 / 26 / 39: name text ids, price 5000; the ids of both discs), a few thousand words per tick after each level load; either way it
-- is checked again on every use.
local omni = omni
local DATA = require("tiers_data")

local M = {}

local ITEM_SIZE = 0xe0
local SCAN_LO, SCAN_HI = 0x100000, 0x500000 - 40 * 0xe0
local SCAN_PER_TICK = 8000 -- candidates per tick (one or two 0.15 us reads each: about 1.5 ms)
local SCAN_WAIT = 50       -- ticks before a scan that found nothing runs again (title, ship menus, loading)
local NAME22 = { [0xa78] = true, [0x32e2] = true } -- record 22's name text id, PAL / USA (same run: 26 = +2, 39 = +0x1e)

local base = nil           -- the item table's address in this level, nil while not found
local in_level = true      -- false between level_unloading and level_loaded: no table to look for (review B-m5)
local glog = function(_) end
local scan_ticks = 0
local scan = { pos = SCAN_LO, step = 16, wait = 0, found_at = nil }

M.list = {}     -- the weapons of tiers_data that the binding has fields for, in table order
M.by_slot = {}  -- slot -> weapon
M.tps = 50      -- logic ticks per second (PAL 50, USA 60)

local F = nil
local chains = {} -- slot -> item ids of the slot's chain (base, evolved, Mega, Ultra); per level (the item table reloads)

function M.setup(log)
	glog = log
	F = omni.fields
	local okw, w = pcall(function() return F.rac2.weapon end)
	if not okw or w == nil then error("the binding has no rac2.weapon.<name> fields") end
	local missing = {}
	for _, d in ipairs(DATA) do
		local okp, p = pcall(function()
			local f = w[d.name]
			local _ = f.xp
			local _ = f.form
			return f
		end)
		if okp and p ~= nil then
			local wp = { slot = d.slot, name = d.name, kind = d.kind, xp = d.xp, forms = d.forms, f = p }
			table.insert(M.list, wp)
			M.by_slot[d.slot] = wp
		else
			table.insert(missing, d.name)
		end
	end
	if #missing > 0 then log("no binding fields for: " .. table.concat(missing, " ") .. " (those weapons stay retail)") end
	if #M.list == 0 then error("no weapon fields found") end
	local okf, f = pcall(function() return omni.ticks_per_second end)
	if okf and type(f) == "function" then
		local ok2, v = pcall(f)
		if ok2 and type(v) == "number" and v > 0 then M.tps = v end
	end
end

-- Global words (nil when the binding cannot read them now).
function M.level()
	local ok, v = pcall(function() return F.rac2.level end)
	if ok and type(v) == "number" then return v end
	return nil
end

function M.challenge()
	local ok, v = pcall(function() return F.rac2.challenge end)
	return ok and type(v) == "number" and v ~= 0
end

function M.held()
	local ok, v = pcall(function() return F.rac2.weapon.slot end)
	if ok and type(v) == "number" then return v end
	return -1
end

function M.hero_pos()
	local ok, x, y, z = pcall(function() return F.hero.position.x, F.hero.position.y, F.hero.position.z end)
	if ok then return x, y, z end
	return nil
end

local function field(get)
	local ok, v = pcall(get)
	if ok and type(v) == "number" then return v end
	return nil
end

-- Retail's own in-hand test (b79 D3 [C], the words the upgrade trigger reads before it starts the scene, game mode 8): the held slot
-- word == slot, the hero weapon word ~= 0 and the model class table's entry for the weapon's scene class == slot. Build 79 on, the
-- binding computes that test itself: field rac2.hero.in_hand_slot (the slot in hand, -1 when none). Without it, the fields
-- rac2.hero.held_slot / rac2.hero.weapon_word (no class-table check: the mod reads no raw address); older exes: the state-group test below.
local inhand = nil -- "slot": rac2.hero.in_hand_slot; "words": held_slot + weapon_word; false: neither

local function retail_hand(slot)
	if inhand == nil then
		if omni.has("rac2.hero.in_hand_slot") == true then
			inhand = "slot"
		elseif omni.has("rac2.hero.held_slot") == true and omni.has("rac2.hero.weapon_word") == true then
			inhand = "words"
		else
			inhand = false
		end
	end
	if not inhand then return nil end
	if inhand == "slot" then
		local s = field(function() return F.rac2.hero.in_hand_slot end)
		if s == nil then return nil end
		if s ~= slot then return false end
	else
		local hs = field(function() return F.rac2.hero.held_slot end)
		local ww = field(function() return F.rac2.hero.weapon_word end)
		if hs == nil or ww == nil then return nil end
		if hs ~= slot or ww == 0 then return false end
	end
	local hp = field(function() return F.rac2.hero.health end)
	return hp == nil or hp > 0
end

-- Fallback for a binding without retail's words: Ratchet himself, alive, with the weapon in hand and on his feet: state group 0
-- (standing idle, aiming / firing) or 1 (stand / walk / run); not swimming, in the air, on a rail or ledge, in a ship or dying.
-- The only moments the mod starts an upgrade scene itself (review B-M2). A word that cannot be read does not block (USA: no class word).
function M.hand_ok(slot)
	if M.held() ~= slot then return false end
	local r = retail_hand(slot)
	if r ~= nil then return r end
	local cls = field(function() return F.rac2.hero.class end)
	if cls ~= nil and cls ~= 0 then return false end
	local hp = field(function() return F.rac2.hero.health end)
	if hp ~= nil and hp <= 0 then return false end
	local g = field(function() return F.rac2.hero.group end)
	if g ~= nil and g ~= 0 and g ~= 1 then return false end
	return true
end

-- The words hand_ok reads, for the log.
function M.hero_words()
	local s = string.format("class %s health %s group %s state %s", tostring(field(function() return F.rac2.hero.class end)),
		tostring(field(function() return F.rac2.hero.health end)), tostring(field(function() return F.rac2.hero.group end)),
		tostring(field(function() return F.hero.state end)))
	if inhand == "slot" then
		s ..= string.format(" in hand %s", tostring(field(function() return F.rac2.hero.in_hand_slot end)))
	elseif inhand then
		s ..= string.format(" held %s weapon word %s", tostring(field(function() return F.rac2.hero.held_slot end)),
			tostring(field(function() return F.rac2.hero.weapon_word end)))
	end
	return s
end

-- `epoch` counts the loads the mod has to look at the weapons again after. From build 79 the binding sends the card events
-- (`saving`, `save_loaded`, `new_game`): save_loaded / new_game count one (M.card_event). Older exes send none (review B-m3): there a
-- load is guessed when the lifetime bolts go down (they only rise in the game) or the hero jumps more than 25 units in one tick (also a
-- respawn or a teleport: the tracking then starts again from the words as they are, which keeps a level-up still waiting for its
-- scene). The guess stays on with card events: an F9 quick load sends none (build 79 review B M1).
M.epoch = 0
local lx, ly, lz, lbolts = nil, nil, nil, nil
local card_seen = false

function M.card_event(name)
	if not card_seen then glog("card events arrive (" .. name .. "): loads counted from them, quick loads still by the bolts / position guess") end
	card_seen = true
	if name == "save_loaded" or name == "new_game" then
		M.epoch += 1
		lx, lbolts = nil, nil
	end
end

function M.poll_load()
	-- [b79 review B M1] the guess stays on with card events: an F9 quick load sends none
	if not in_level then
		lx, lbolts = nil, nil
		return false
	end
	local jump = false
	local b = field(function() return F.rac2.bolts_total end)
	if b ~= nil then
		if lbolts ~= nil and b < lbolts then jump = true end
		lbolts = b
	end
	local x, y, z = M.hero_pos()
	if type(x) == "number" and type(y) == "number" and type(z) == "number" then
		if lx ~= nil then
			local dx, dy, dz = x - lx, y - ly, z - lz
			if dx * dx + dy * dy + dz * dz > 625 then jump = true end
		end
		lx, ly, lz = x, y, z
	else
		lx = nil
	end
	if jump then M.epoch += 1 end
	return jump
end

-- Item table ----------------------------------------------------------------------------------------------------------------
local rd = nil

local function table_at(a)
	local n = rd("u16", a + 22 * ITEM_SIZE + 8)
	return NAME22[n] == true and rd("i32", a + 22 * ITEM_SIZE + 0x80) == 5000 and rd("u16", a + 26 * ITEM_SIZE + 8) == n + 2
		and rd("u16", a + 39 * ITEM_SIZE + 8) == n + 0x1e
end

-- One slice of the scan: 16-byte steps first (every table seen so far), then the other 4-byte offsets.
local function scan_step()
	if scan.wait > 0 then
		scan.wait -= 1
		return
	end
	scan_ticks += 1
	local a, step = scan.pos, scan.step
	for _ = 1, SCAN_PER_TICK do
		if a >= SCAN_HI then
			if step == 16 then
				step, a = 4, SCAN_LO + 4
			else
				step, a = 16, SCAN_LO
				scan.wait = SCAN_WAIT
				break
			end
		end
		if NAME22[rd("u16", a + 22 * ITEM_SIZE + 8)] and table_at(a) then
			base = a
			glog(string.format("item table at 0x%x (level %s, scan of %d ticks)", a, tostring(M.level()), scan_ticks + 1))
			scan_ticks = 0
			step, a = 16, SCAN_LO
			break
		end
		a += step
		if step == 4 and a % 16 == 0 then a += 4 end
	end
	scan.pos, scan.step = a, step
end

-- The binding field rac2.item_table (build 79 on: the host's own find, 0 while unknown) replaces the scan (review B-m5); an exe without
-- the field keeps the scan. The field's address is checked by the same content rule before use.
local has_tf = nil
local tf_bad = 0

local function from_field()
	if has_tf == nil then has_tf = omni.has("rac2.item_table") == true end
	if not has_tf then return false end
	local a = field(function() return F.rac2.item_table end)
	if a ~= nil and a ~= 0 then
		if table_at(a) then
			base = a
			glog(string.format("item table at 0x%x (level %s, binding field)", a, tostring(M.level())))
		elseif tf_bad < 3 then
			tf_bad += 1
			glog(string.format("rac2.item_table = 0x%x fails the content check", a))
		end
	end
	return true
end

-- Called once per tick (tiers.on_frame): keeps the table's address current. True when the table is known.
function M.tick()
	if rd == nil then rd = omni.read end
	if base ~= nil and not table_at(base) then
		base = nil
		chains = {}
	end
	if base == nil and in_level and not from_field() then scan_step() end
	return base ~= nil
end

function M.items_base() return base end

-- level_unloading: the table goes away with the level, nothing to scan until level_loaded.
function M.set_in_level(v)
	in_level = v
	if not v then
		base = nil
		chains = {}
	end
end

-- Item records: nil while the table is not known.
function M.item(id)
	if base == nil then return nil end
	return omni.struct("item", base + ITEM_SIZE * id)
end

function M.set_threshold(id, v)
	if base == nil then return end
	omni.struct_set("item", base + ITEM_SIZE * id, "threshold", v)
end

function M.reset_level()
	chains = {}
	base = nil
	scan.pos, scan.step, scan.wait = SCAN_LO, 16, 0
	scan_ticks = 0
	lx = nil
end

-- The slot's chain of item ids, or nil while the item window has no table (right after a load).
function M.chain(wp)
	local c = chains[wp.slot]
	if c ~= nil then return c end
	if wp.kind == "none" then
		c = { wp.slot }
	else
		c = { wp.slot }
		local id = wp.slot
		if base == nil then return nil end
		-- the OmniWrench's slot moves along its own upgrades, 10 -> 74 -> 75 -> 111 -> 112 -> 113 (review B-M1)
		local n = (wp.kind == "wrench") and 8 or #wp.forms
		for _ = 2, n do
			local it = M.item(id)
			if it == nil then return nil end
			local nx = it.next
			if type(nx) ~= "number" or nx <= 0 or nx >= 0x80 then break end
			local seen = false
			for _, v in ipairs(c) do if v == nx then seen = true end end
			if seen then break end
			table.insert(c, nx)
			id = nx
		end
		if #c < 2 then return nil end -- every evolving / Mega weapon has a next item: the table is not there yet
	end
	chains[wp.slot] = c
	return c
end

-- Form index 0 base, 1 evolved (or Mega for the two-form weapons), 2 Mega, 3 Ultra; nil when unknown.
function M.form_index(wp, id)
	local c = M.chain(wp)
	if c == nil then return nil end
	for i, v in ipairs(c) do
		if v == id then return i - 1, #c end
	end
	return nil
end

-- One slot's words: xp, current item id, owned.
function M.read(wp)
	local f = wp.f
	return f.xp, f.form, f.owned
end

function M.write_xp(wp, v) wp.f.xp = v end

function M.form_name(wp, fi)
	return wp.forms[(fi or 0) + 1] or wp.forms[1]
end

return M

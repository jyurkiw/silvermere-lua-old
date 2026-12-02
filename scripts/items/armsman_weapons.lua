-- The Armsman's weapons (design/Armsman.md, "New Weapons"): the throwing weapons and the
-- shops that sell them, the stock weapons made for throwing, the Black Steel Chakram, and
-- the two limited weapons built for THROW, Mjolnir and the Incineration Gavel.
--
-- Every item here is tagged 'thrown', which the Armsman's THROW looks for.

local DAGGER, MACE, HATCHET, BRONZE_CHAKRAM = 68, 87, 75, 1203

local function throwing(t)
  t.tags = t.tags or {}
  t.tags[#t.tags + 1] = 'thrown'
  local abilities = t.abilities or {}
  if t.level then abilities[#abilities + 1] = { name = 'MinLevel', value = t.level } end
  if t.bs_min then abilities[#abilities + 1] = { name = 'BackstabMin', value = t.bs_min } end
  if t.bs_max then abilities[#abilities + 1] = { name = 'BackstabMax', value = t.bs_max } end
  if t.magical then abilities[#abilities + 1] = { name = 'Magical', value = t.magical } end
  sm.define.item{
    id = t.id, like = t.like, name = t.name, desc = t.desc,
    weapon_type = t.type, mindmg = t.min, maxdmg = t.max, speed = t.speed,
    strreq = t.str, accuracy = t.acc, weight = t.enc, limit = t.limit,
    abilities = abilities, tags = t.tags,
  }
end

-- name, template, type, damage, speed, strength, accuracy, weight, level, specials
throwing{ id = 'throwing_dagger', name = 'throwing dagger', like = DAGGER, type = 'OneHandSharp',
  min = 1, max = 5, speed = 800, str = 10, acc = 5, enc = 40, bs_min = -15,
  desc = { 'A short, heavy-bladed dagger balanced for throwing.' } }
throwing{ id = 'throwing_hammer', name = 'throwing hammer', like = MACE, type = 'OneHandBlunt',
  min = 3, max = 11, speed = 1300, str = 50, acc = 0, enc = 120, bs_min = -15,
  desc = { 'A short-hafted hammer with a weighted head, made to be thrown.' } }
throwing{ id = 'throwing_axe', name = 'throwing axe', like = HATCHET, type = 'OneHandSharp',
  min = 2, max = 10, speed = 1050, str = 40, acc = 0, enc = 75, bs_min = -15,
  desc = { 'A light axe with a curved haft, balanced to spin true.' } }
throwing{ id = 'glowing_throwing_dagger', name = 'glowing throwing dagger', like = DAGGER,
  type = 'OneHandSharp', min = 3, max = 9, speed = 900, str = 10, acc = 5, enc = 40, level = 10,
  magical = 1, bs_min = -10, desc = { 'A throwing dagger whose blade gives off a faint light.' } }
throwing{ id = 'glowing_throwing_axe', name = 'glowing throwing axe', like = HATCHET,
  type = 'OneHandSharp', min = 3, max = 12, speed = 1150, str = 40, acc = 3, enc = 75, level = 10,
  magical = 1, bs_min = -15, desc = { 'A throwing axe whose head glows softly.' } }
throwing{ id = 'glowing_throwing_hammer', name = 'glowing throwing hammer', like = MACE,
  type = 'OneHandBlunt', min = 5, max = 13, speed = 1350, str = 50, acc = 3, enc = 120, level = 10,
  magical = 1, bs_min = -15, desc = { 'A throwing hammer that hums faintly with light.' } }
throwing{ id = 'mithril_throwing_spike', name = 'mithril throwing spike', like = DAGGER,
  type = 'OneHandSharp', min = 4, max = 11, speed = 1200, str = 40, acc = 10, enc = 55, level = 12,
  bs_min = -5, desc = { 'A slender spike of bright mithril, flighted at the tail.' } }
throwing{ id = 'dwarven_throwing_axe', name = 'dwarven throwing axe', like = HATCHET,
  type = 'OneHandSharp', min = 5, max = 16, speed = 1350, str = 55, acc = 10, enc = 120, level = 15,
  bs_min = -20, bs_max = -25, desc = { 'A broad dwarven axe, its haft wrapped for a throwing grip.' } }
throwing{ id = 'mithril_throwing_hammer', name = 'mithril throwing hammer', like = MACE,
  type = 'OneHandBlunt', min = 7, max = 19, speed = 1450, str = 65, acc = 5, enc = 120, level = 20,
  bs_min = -20, bs_max = -30, desc = { 'A mithril-headed hammer that flies true and hits hard.' } }

-- the Black Steel Chakram: a chakram for around level 25, with a poison proc (12%, spider poison)
throwing{ id = 'black_steel_chakram', name = 'black steel chakram', like = BRONZE_CHAKRAM,
  type = 'OneHandSharp', min = 7, max = 23, speed = 2100, str = 70, acc = 3, enc = 150, level = 25,
  magical = 2,
  abilities = {
    { name = 'BackstabAv', value = -20 },
    { name = 'AutoUse', value = 12 },
    { name = 'OneTimeCast', value = 761 },
  },
  desc = { 'A ring of blackened steel, its edge beaded with something dark and wet.' } }

-- the two limited weapons built for THROW
throwing{ id = 'mjolnir', name = 'Mjolnir', like = MACE, type = 'OneHandBlunt',
  min = 12, max = 28, speed = 2400, str = 80, acc = 5, enc = 150, level = 50, limit = 1,
  magical = 5, tags = { 'mjolnir' },
  desc = { 'A short-hafted war hammer of storm-grey metal. Thunder mutters in it.' } }
throwing{ id = 'incineration_gavel', name = 'Incineration Gavel', like = MACE, type = 'OneHandBlunt',
  min = 10, max = 24, speed = 2300, str = 70, acc = 5, enc = 130, level = 40, limit = 2,
  magical = 4, tags = { 'gavel' },
  desc = { "A judge's gavel of black iron, hot to the touch, its face scorched." } }

-- the shops (design/Armsman.md): each sells its weapons as well as its stock
local function sell(shop, ids)
  local items = {}
  for i, id in ipairs(ids) do items[i] = sm.id.item(id) end
  sm.define.shop{ change = shop, items = items }
end
sell(5, { 'throwing_dagger' })                                   -- Helfgrim's Blades
sell(18, { 'throwing_hammer' })                                  -- Colin's Maces
sell(10, { 'throwing_axe' })                                     -- Thuluk's Marvelous Axes
sell(167, { 'glowing_throwing_dagger', 'glowing_throwing_axe', 'mithril_throwing_spike' })
sell(72, { 'glowing_throwing_hammer' })                          -- Jorah's Tower, 1h Blunt
sell(100, { 'dwarven_throwing_axe' })                            -- Axe of Fury
sell(101, { 'mithril_throwing_hammer' })                         -- Drotha's Deadly Weaponry
sell(67, { 'black_steel_chakram' })                              -- the Slum Store
sell(81, { 'black_steel_chakram' })                              -- Rhudaur Missile Weapons

-- stock weapons that are already made for throwing, by name or by their description
for _, n in ipairs({ 926, 1467, 1202, 1203, 1204, 798, 1586, 1190, 1191, 1082, 1252 }) do
  sm.define.item{ change = n, tags = { 'thrown' } }
end

-- the Incineration Gavel in the high-level chests' two top weapon tables, at 1% each. The
-- stock tables stay as they are but for one band: a line that hands off to Lua.
sm.define.text{ replace = 9467, text = table.concat({
  '10:message 1434:giveitem 1436',
  '15:message 1434:giveitem 1448',
  '18:message 1434:giveitem 1475:failitem 1475:giveitem 1448',
  '25:message 1434:giveitem 873',
  '30:message 1434:giveitem 1514',
  '40:message 1434:giveitem 1503',
  '41:message 1434:lua gavel_or_potion',
  '50:message 1429:giveitem 1658',
  '60:message 1429:giveitem 1659',
  '70:message 1429:giveitem 1660',
  '80:message 1429:giveitem 1661',
  '85:message 1429:giveitem 1662',
  '90:message 1429:giveitem 1663',
  '100:message 1429:giveitem 1664',
}, '\n') .. '\n' }
sm.define.text{ replace = 9468, text = table.concat({
  '19:price 0',
  '20:message 1434:lua gavel_or_nothing',
  '30:message 1434:giveitem 1445',
  '40:message 1434:giveitem 1454',
  '50:message 1434:giveitem 1473',
  '55:message 1434:giveitem 1474',
  '60:message 1434:giveitem 1476',
  '65:message 1434:giveitem 1478',
  '70:message 1434:giveitem 1480',
  '80:message 1434:giveitem 1651',
  '90:message 1434:giveitem 1652',
  '100:message 1434:giveitem 1653',
}, '\n') .. '\n' }

-- once both Gavels exist, 9467's band gives the yellow potion it came from and 9468's nothing
sm.clause('gavel_or_potion', function(p)
  if p:give(sm.id.item('incineration_gavel')) == 'none' then
    p:give(1658)
  end
end)
sm.clause('gavel_or_nothing', function(p)
  p:give(sm.id.item('incineration_gavel'))
end)

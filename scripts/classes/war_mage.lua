-- The War Mage: the Battle-Mage corps' soldiers who drive a spell through the weapon in hand
-- instead of keeping a hand free to throw it (design/war-mage.md).
--
--   * class 16: 5-9 HP a level, 220% experience, Mage-1, fighting 4, any weapon, chainmail
--   * no shield
--   * Spellstrike: armed, a single-target attack spell in auto-combat against a monster is
--     cast first, in place of the round's first blow, then the round's blows follow

local M = {}

-- Spellstrike's numbers: the cast costs one blow's energy, less this much (percent)
M.SUCCESS_OFF = 10
M.FAIL_OFF = 70
-- the cast chance never goes past this
M.CAST_CAP = 98

sm.define.class{
  id = 'war_mage', number = 16, name = 'War Mage',
  hp = '5-9', exp = 220, magic = 'Mage-1', fighting = 4,
  weapons = 'All', armour = 'Chainmail',
  abilities = { { name = 'Bash', value = 0 } },
  titles = {
    { from = 1, title = 'Apprentice Recruit' },
    { from = 2, title = 'Apprentice Soldat' },
    { from = 5, title = 'Arcane Brigadier' },
    { from = 10, title = 'Runic Brigadier' },
    { from = 15, title = 'Runic Corporal' },
    { from = 20, title = 'Arcane Sergeant' },
    { from = 25, title = 'Chief Sergeant' },
    { from = 30, title = 'Arcane Adjutant' },
    { from = 35, title = 'Major Artilerist' },
    { from = 40, title = 'Arcane Aspirant' },
    { from = 45, title = 'Sub-Lieutenant' },
    { from = 50, title = 'Lieutenant' },
    { from = 55, title = 'Arcane Captain' },
    { from = 60, title = 'Commandant' },
    { from = 65, title = 'Colonel Arcane' },
    { from = 70, title = 'Arch-Colonel' },
  },
}

sm.define.help{
  words = 'War Mages',
  text = table.concat({
    'War Mages',
    '',
    'The King\'s Battle-Mage corps has two halves. Warlocks keep a hand free to throw',
    'their spells; War Mages hold a blade, or a greatsword in both hands, and drive the',
    'spell through it at close range. They can\'t carry a shield, and their magic is',
    'weaker than a warlock\'s, but they fight as well as any soldier.',
    '',
    'HP/Level: 5-9  Magic: Mage-1  Combat: Good  Weapons: Any  Armour: Chain',
    'Abilities: Spellstrike.',
    '',
    'Spellstrike: wielding a weapon, cast a single-target attack spell at a monster in',
    'combat and it goes first, in place of your first blow, costing about one blow\'s',
    'energy; the rest of the round you swing as usual.',
  }, '\n'),
}

local function is_war_mage(p)
  return p.class == sm.id.class('war_mage')
end

-- what one blow costs as a cast: a success 90% of it, a failure 30%, rounded down
function M.cast_cost(blow, success)
  local off = success and M.SUCCESS_OFF or M.FAIL_OFF
  return blow * (100 - off) // 100
end

-- a fast blow's critical bonus goes to the cast first, up to the cap; the blows keep the rest
function M.split_bonus(chance, bonus)
  local room = math.max(0, M.CAST_CAP - chance)
  local to_cast = math.min(bonus, room)
  return to_cast, bonus - to_cast
end

local SINGLE = { Single = true, Monster = true, MonsterOrSingle = true }

function M.is_spellstrike_spell(s)
  return s.name ~= nil and s.type == 'Autocombat' and SINGLE[s.target] and s.energy > 0
    and s.damages
end

-- no shield
sm.on('can_use', function(p, item, how)
  if how == 'wear' and is_war_mage(p) and sm.item(item).worn == 'OffHand' then
    return false
  end
end)

-- out of mana, the fight stays melee until the player casts again
sm.command{
  word = 'cast', min = 1,
  allow = function(p)
    if is_war_mage(p) then sm.session(p).melee_only = nil end
    return false
  end,
  run = function() return false end,
}

-- the round's blows don't keep the part of the fast-blow bonus the cast took
sm.on('fighter', function(att, def, a, d, mv)
  local cut = att.class ~= nil and sm.session(att).crit_cut
  if cut then a.crit = math.max(0, a.crit - cut) end
end)

sm.on('autocombat_round', function(p, m, spell)
  if spell == nil or not is_war_mage(p) or p.weapon == 0 then return false end
  if p.energy < p.maxenergy then return false end
  local s = sm.spell(spell)
  if not M.is_spellstrike_spell(s) then return false end
  local st = sm.session(p)
  if st.melee_only then
    p:attack_round{ target = m }
    return true
  end
  if p.mana < s.mana then
    p:tell('You do not have enough mana to cast that spell.')
    st.melee_only = true
    p:attack_round{ target = m }
    return true
  end

  local blow = p:blow_preview()
  local to_cast = M.split_bonus(p.spellcast + s.diff, blow.fast_bonus)
  local weapon = sm.item(p.weapon).name or 'weapon'
  p:tell('You channel ' .. s.name .. ' through your ' .. weapon .. '!')
  p:say_room(p.name .. ' channels ' .. s.name .. ' through ' .. p.his .. ' ' .. weapon .. '!')

  local c = p:cast_now{ spell = spell, target = m, chance_add = to_cast }
  if c.outcome ~= 'refused' then
    -- a failed cast is charged half the mana, a success all of it
    local success = s.mana <= 0 or c.mana_spent >= s.mana
    p:spend_energy(M.cast_cost(blow.energy, success))
    if m.hp ~= nil and p.hp > 0 then
      st.crit_cut = to_cast
      p:attack_round{ target = m, no_cast_extra = true }
      st.crit_cut = nil
    end
  end
  return true
end)

return M

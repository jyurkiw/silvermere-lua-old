-- The Armsman: the front-line fighter of the King's Bodyguard and the Royal Army, with ten
-- tactics and five maneuvers (design/Armsman.md, design/armsman-plan.md's decisions).
--
--   * class 21: 6-10 HP a level, 130% experience, no magic, fighting 4, any weapon, any armour
--   * TACTIC: a stance kept with the character, changed at most once every 5 combat rounds
--   * STRIKE, KICK, STOMP, THROW, SWEEP: maneuvers with cooldowns counted in combat rounds

local M = {}

sm.define.class{
  id = 'armsman', number = 21, name = 'Armsman',
  hp = '6-10', exp = 130, magic = 'None', fighting = 4,
  weapons = 'All', armour = 'Platemail',
  abilities = { { name = 'Bash', value = 0 } },
  titles = {
    { from = 1, title = 'Recruit' }, { from = 2, title = 'Levy' },
    { from = 5, title = 'Footman' }, { from = 10, title = 'Man-at-Arms' },
    { from = 15, title = 'Sergeant' }, { from = 20, title = 'Veteran' },
    { from = 25, title = 'Shieldbearer' }, { from = 30, title = 'Lieutenant' },
    { from = 35, title = 'Captain' }, { from = 40, title = 'Knight' },
    { from = 45, title = 'Banneret' }, { from = 50, title = 'Commander' },
    { from = 55, title = 'Marshal' }, { from = 60, title = 'Royal Guard' },
    { from = 65, title = "King's Bodyguard" }, { from = 70, title = 'Armsman' },
  },
}

sm.define.help{
  words = 'Armsmen',
  text = table.concat({
    'Armsmen',
    '',
    'Armsmen are the front-line fighters of any party: any weapon, any armour, good',
    'combat and hit points, and no magic of their own. They fight by stance and by',
    'maneuver, and the best of them guard the King.',
    '',
    'HP/Level: 6-10  Magic: None  Combat: Good  Weapons: Any  Armour: Any',
    'Abilities: Tactics, Maneuvers. (HELP TACTICS, HELP MANEUVERS)',
  }, '\n'),
}

sm.define.help{
  words = 'Tactics',
  text = table.concat({
    'TACTIC shows your stance; TACTIC <name> takes another (once every 5 rounds).',
    '  Balanced (1)      no change',
    '  Aggressive (1)    +20% swing speed, +5 crit, the shield gives no armour but may',
    '                    knock your foe down (10 x its DR + its AC percent a round)',
    '  Defensive (1)     shield needed: its armour counts twice; -10% swing speed, no crits',
    '  Precise (5)       no shield: +50% hit chance, +20% least damage, -10% most damage',
    '  Threatening (8)   foes are likelier to attack you; Stomp recovers a round sooner',
    '  Counter (12)      -5/1 armour; 25% chance to strike back when hit, once a round',
    '  Duck and Cover (15) shield needed: +10 + level resistance to every element',
    '  Tranquil (20)     +5% hit chance, swing speed, damage and crit; +5/1 armour',
    '  Destroyer (25)    +20% hit chance; Strike, Sweep and Throw twice before resting',
    '  Aegis (30)        foes hit 10% less often; Kick and Stomp twice before resting',
  }, '\n'),
}

sm.define.help{
  words = 'Maneuvers',
  text = table.concat({
    'STRIKE (2)  your next blow: harder to land, double damage if it does.  2 rounds',
    'KICK (4)    your foe hits 20% less often next round.                  2 rounds',
    'STOMP (6)   foes are likelier to attack you next round.               3 rounds',
    'THROW (8)   throw your best throwing weapon at your foe, now.         2 rounds',
    'SWEEP (10)  next round, one blow at every foe here instead.           5 rounds',
  }, '\n'),
}

local function armsman_class() return sm.id.class('armsman') end
local function is_armsman(p) return p.class ~= nil and p.class == armsman_class() end

-- ---------------------------------------------------------------- tactics

M.CHANGE_ROUNDS = 5

-- name, the level it opens at, and its shield rule ('need', 'forbid' or nil)
M.TACTICS = {
  { name = 'Balanced', level = 1 },
  { name = 'Aggressive', level = 1 },
  { name = 'Defensive', level = 1, shield = 'need' },
  { name = 'Precise', level = 5, shield = 'forbid' },
  { name = 'Threatening', level = 8 },
  { name = 'Counter Attack', level = 12 },
  { name = 'Duck and Cover', level = 15, shield = 'need' },
  { name = 'Tranquil', level = 20 },
  { name = 'Destroyer', level = 25 },
  { name = 'Aegis', level = 30 },
}
local BY_NAME = {}
for _, t in ipairs(M.TACTICS) do BY_NAME[t.name] = t end

function M.tactic(p) return sm.saved(p).tactic or 'Balanced' end

local function shield_of(p)
  local n = p:wearing('OffHand')
  if n == nil then return nil end
  local s = sm.item(n)
  -- the item's numbers are tenths; the game shows armour and DR as whole points
  return { ac = (s.ac or 0) // 10, dr = (s.dr or 0) // 10, ac_raw = s.ac or 0, dr_raw = s.dr or 0 }
end

local function shield_problem(t, p)
  local has = shield_of(p) ~= nil
  if t.shield == 'need' and not has then
    return 'You must have a shield equipped to use ' .. t.name .. ' Tactics.'
  elseif t.shield == 'forbid' and has then
    return 'You may not have a shield equipped when using ' .. t.name .. ' Tactics.'
  end
end

-- standing numbers a tactic sets (Duck and Cover's resistance)
local function apply_mods(p)
  if M.tactic(p) == 'Duck and Cover' then
    p:set_mod('resist', 10 + p.level)
  else
    p:set_mod('resist', 0)
  end
end

function M.find_tactic(word)
  word = word:lower()
  for _, t in ipairs(M.TACTICS) do
    if t.name:lower():sub(1, #word) == word then return t end
  end
end

-- ---------------------------------------------------------------- maneuvers

-- base cooldown in rounds, the level it opens at, which tactic doubles its charges
M.MANEUVERS = {
  strike = { level = 2, cooldown = 2, double = 'Destroyer' },
  kick = { level = 4, cooldown = 2, double = 'Aegis' },
  stomp = { level = 6, cooldown = 3, double = 'Aegis' },
  throw = { level = 8, cooldown = 2, double = 'Destroyer' },
  sweep = { level = 10, cooldown = 5, double = 'Destroyer' },
}

local function state(p)
  local st = sm.session(p)
  st.cd = st.cd or {}          -- maneuver -> { rounds left for charge 1, charge 2 }
  st.tactic_wait = st.tactic_wait or 0
  return st
end

function M.cooldown(p, which)
  local m = M.MANEUVERS[which]
  local cd = m.cooldown
  if which == 'stomp' and M.tactic(p) == 'Threatening' then cd = cd - 1 end
  return cd
end

-- takes a charge of `which`: the slot it came from, or nil and the rounds left when none
-- is ready
function M.take_charge(p, which)
  local st = state(p)
  local slots = st.cd[which] or { 0, 0 }
  st.cd[which] = slots
  local charges = (M.tactic(p) == M.MANEUVERS[which].double) and 2 or 1
  for i = 1, charges do
    if slots[i] <= 0 then
      slots[i] = M.cooldown(p, which)
      return i
    end
  end
  local least = slots[1]
  if charges == 2 then least = math.min(slots[1], slots[2]) end
  return nil, least
end

-- a second charge still recovering holds the tactic where it is
function M.locked(p)
  local st = state(p)
  for _, slots in pairs(st.cd) do
    if (slots[2] or 0) > 0 then return true end
  end
  return false
end

local function tick(p)
  local st = state(p)
  for _, slots in pairs(st.cd) do
    for i = 1, 2 do if slots[i] > 0 then slots[i] = slots[i] - 1 end end
  end
  if st.tactic_wait > 0 then st.tactic_wait = st.tactic_wait - 1 end
  st.stomp = nil
  st.countered = nil
  st.knocked = nil
end

-- monsters a Kick put off balance: monster id -> rounds left
local kicked = {}

sm.on('round_tick', function()
  for _, p in ipairs(sm.players()) do
    if is_armsman(p) then tick(p) end
  end
  for id, left in pairs(kicked) do
    if left <= 1 then kicked[id] = nil else kicked[id] = left - 1 end
  end
end)

-- ---------------------------------------------------------------- the TACTIC command

sm.command{
  word = 'tactic', min = 3,
  allow = is_armsman,
  run = function(p, words, rest)
    local now = M.tactic(p)
    if rest == '' then
      p:tell('Your tactic: ' .. now .. '.')
      local open = {}
      for _, t in ipairs(M.TACTICS) do
        if p.level >= t.level then open[#open + 1] = t.name end
      end
      p:tell('You know: ' .. table.concat(open, ', ') .. '.')
      return true
    end
    local t = M.find_tactic(rest)
    if t == nil then p:tell('There is no such tactic.') return true end
    if p.level < t.level then p:tell('You have not learned that tactic.') return true end
    if t.name == now then p:tell('You are already fighting ' .. now .. '.') return true end
    local st = state(p)
    if M.locked(p) then
      p:tell('You can\'t change tactics until your maneuvers recover.')
      return true
    end
    if st.tactic_wait > 0 then
      p:tell('You can\'t change tactics for ' .. st.tactic_wait .. ' more rounds.')
      return true
    end
    local why = shield_problem(t, p)
    if why then p:tell(why) return true end
    sm.saved(p).tactic = t.name
    st.tactic_wait = M.CHANGE_ROUNDS
    apply_mods(p)
    p:tell('You take up ' .. t.name .. ' Tactics.')
    p:say_room(p.name .. ' shifts into a ' .. t.name:lower() .. ' stance.')
    return true
  end,
}

-- a shield worn or taken off can break the tactic's rule: back to Balanced
sm.on('equip_changed', function(p)
  if not is_armsman(p) then return end
  local t = BY_NAME[M.tactic(p)]
  if t and shield_problem(t, p) then
    sm.saved(p).tactic = 'Balanced'
    apply_mods(p)
    p:tell('Your gear no longer suits ' .. t.name .. ' Tactics; you fall back to Balanced.')
  end
end)

sm.on('login', function(p)
  if is_armsman(p) then apply_mods(p) end
end)

-- ---------------------------------------------------------------- tactics in the fight

local function speed(a, pct)
  a.energy = math.max(200, a.energy * 100 // (100 + pct))
end

-- the numbers of an Armsman's own blow
local function own_blow(p, a, d)
  local t = M.tactic(p)
  if t == 'Aggressive' then
    speed(a, 20)
    a.crit = a.crit + 5
  elseif t == 'Defensive' then
    speed(a, -10)
    a.crit = 0
  elseif t == 'Precise' then
    a.hit_pct = a.hit_pct + 50
    a.mindmg = a.mindmg * 120 // 100
    a.maxdmg = a.maxdmg * 90 // 100
  elseif t == 'Tranquil' then
    a.hit_pct = a.hit_pct + 5
    speed(a, 5)
    a.mindmg = a.mindmg * 105 // 100
    a.maxdmg = a.maxdmg * 105 // 100
    a.crit = a.crit + 5
  elseif t == 'Destroyer' then
    a.hit_pct = a.hit_pct + 20
  end
  local st = state(p)
  if st.strike then
    a.hit_pct = a.hit_pct - 25 + p.level // 2
  end
end

-- the numbers of a blow against an Armsman
local function against(p, a, d)
  local t = M.tactic(p)
  local sh = shield_of(p)
  if sh then
    if t == 'Defensive' then
      d.dv = d.dv + sh.ac
      d.dr = d.dr + sh.dr_raw
    elseif t == 'Aggressive' then
      d.dv = d.dv - sh.ac
      d.dr = d.dr - sh.dr_raw
    end
  end
  if t == 'Counter Attack' then
    d.dv = d.dv - 5
    d.dr = d.dr - 10
  elseif t == 'Tranquil' then
    d.dv = d.dv + 5
    d.dr = d.dr + 10
  elseif t == 'Aegis' then
    a.hit_pct = a.hit_pct - 10
  end
end

sm.on('fighter', function(att, def, a, d, mv)
  if is_armsman(att) then own_blow(att, a, d) end
  if is_armsman(def) then against(def, a, d) end
  -- a monster a Kick put off balance
  if att.class == nil and att.number ~= nil and kicked[att.id] then
    a.hit_pct = a.hit_pct - 20
  end
end)

sm.on('blow', function(att, def, b, mv)
  if is_armsman(att) then
    local st = state(att)
    if st.strike then
      st.strike = nil
      if b.outcome == 'hit' then
        b.damage = b.damage * 2
        att:tell('Your strike lands with crushing force!')
      end
    end
    -- Aggressive: the shield's weight behind the blows, once a round
    if M.tactic(att) == 'Aggressive' and not st.knocked and def.down == false then
      local sh = shield_of(att)
      if sh then
        st.knocked = true
        if math.random(1, 100) <= 10 * sh.dr + sh.ac then
          def:knock_down(1)
          att:tell('You bowl ' .. def.name .. ' over!')
        end
      end
    end
  end
  if is_armsman(def) and M.tactic(def) == 'Counter Attack' then
    local st = state(def)
    if not st.countered and (b.outcome == 'hit' or b.outcome == 'nodamage')
        and att.class == nil and math.random(1, 100) <= 25 then
      st.countered = true
      def:counter{ target = att, hit_pct = -10, crit_add = def.level }
    end
  end
end)

sm.on('counter', function(p, m, outcome, damage, killed)
  if not is_armsman(p) then return end
  if outcome == 'hit' then
    p:tell('You strike back at ' .. tostring(m.name) .. ' for ' .. damage .. ' damage!')
  else
    p:tell('You strike back at ' .. tostring(m.name) .. ', but miss.')
  end
end)

sm.on('monster_choice', function(m, p)
  if not is_armsman(p) then return 0 end
  local draw = 0
  if M.tactic(p) == 'Threatening' then draw = draw + 10 + p.level // 2 end
  if state(p).stomp then draw = draw + 20 end
  return draw
end)

-- ---------------------------------------------------------------- maneuvers

local function maneuver(word, fn)
  sm.command{
    word = word, min = #word,
    allow = is_armsman,
    run = function(p, words, rest)
      local m = M.MANEUVERS[word]
      if p.level < m.level then
        p:tell('You have not learned to ' .. word .. ' yet.')
        return true
      end
      local slot, left = M.take_charge(p, word)
      if not slot then
        p:tell('You can\'t ' .. word .. ' for ' .. left .. ' more rounds.')
        return true
      end
      local res = fn(p, rest)
      if res == false then
        -- nothing happened: the charge comes back
        state(p).cd[word][slot] = 0
      elseif type(res) == 'number' then
        -- a heavier maneuver (Mjolnir, the Gavel) takes longer to recover from
        state(p).cd[word][slot] = state(p).cd[word][slot] + res
      end
      return true
    end,
  }
end

local function foe(p)
  local t = p.target
  if t == nil then return nil end
  local m = sm.monster(t)
  if m.name == nil then return nil end
  return m
end

maneuver('strike', function(p)
  state(p).strike = true
  p:tell('You set your feet for a crushing strike.')
end)

maneuver('kick', function(p)
  local m = foe(p)
  if not m then p:tell('You aren\'t fighting anything to kick.') return false end
  kicked[m.id] = 1
  p:tell('You kick ' .. m.name .. ', knocking it off balance!')
  p:say_room(p.name .. ' kicks ' .. m.name .. ' off balance!')
end)

maneuver('stomp', function(p)
  state(p).stomp = true
  p:tell('You stomp your foot and roar a challenge!')
  p:say_room(p.name .. ' stomps and roars a challenge!')
end)

-- the best throwing weapon in the pack: the one with the most damage, not the wielded one
function M.best_throw(p)
  local best, best_dmg
  for _, n in ipairs(p:carries()) do
    if n ~= p.weapon then
      local it = sm.item(n)
      if it:has_tag('thrown') and not (it:has_tag('mjolnir') or it:has_tag('gavel')) then
        local dmg = (it.mindmg or 0) + (it.maxdmg or 0)
        if best == nil or dmg > best_dmg then best, best_dmg = n, dmg end
      end
    end
  end
  return best
end

-- a throwing weapon in the pack named by THROW <item>: the first whose name starts with it
function M.named_throw(p, word)
  word = word:lower()
  for _, n in ipairs(p:carries()) do
    if n ~= p.weapon then
      local it = sm.item(n)
      if it:has_tag('thrown') and it.name:lower():sub(1, #word) == word then return n end
    end
  end
  return nil
end

-- Mjolnir and the Incineration Gavel (design/Armsman.md, "Limited throwing weapons"). A
-- plain THROW never picks them; THROW MJOLNIR or THROW INCINERATION does.
M.MJOLNIR_EXTRA, M.GAVEL_EXTRA = 3, 4
M.BURN_ROUNDS = 5

local function landed(r) return r.outcome == 'hit' or r.outcome == 'nodamage' end
local function roll(it, pct) return math.random(it.mindmg, it.maxdmg) * (100 + pct) // 100 end

-- monsters the Gavel set burning: monster id -> { left = rounds, by = the thrower's session }
M.burns = {}

function M.throw_mjolnir(p, m, w)
  local it = sm.item(w)
  p:tell('You hurl Mjolnir, and lightning cracks through the room!')
  p:say_room(p.name .. ' hurls a storm-grey hammer, and lightning cracks through the room!')
  for _, foe_m in ipairs(p:monsters_here()) do
    local name = foe_m.name
    if name ~= nil then
      -- the hammer's blow decides whether it lands; the lightning is the damage
      if landed(p:extra_blow{ target = foe_m, weapon = w, damage_pct = -100 }) then
        local dealt = foe_m:damage{ amount = roll(it, 150), element = 'lightning', by = p }
        p:tell('Lightning strikes ' .. name .. ' for ' .. dealt .. ' damage!')
      end
    end
  end
  if m.name ~= nil then
    m:stun(1)
    p:tell(m.name .. ' reels, stunned!')
  end
  return M.MJOLNIR_EXTRA
end

function M.throw_gavel(p, m, w)
  local it = sm.item(w)
  local name = m.name
  p:tell('You hurl the Incineration Gavel at ' .. name .. '!')
  p:say_room(p.name .. ' hurls a smoking gavel at ' .. name .. '!')
  if landed(p:extra_blow{ target = m, weapon = w, damage_pct = -100 }) then
    local dealt = m:damage{ amount = roll(it, 100), element = 'fire', by = p }
    p:tell('It strikes for ' .. dealt .. ' damage, and ' .. name .. ' bursts into flame!')
    if m.name ~= nil then M.burns[m.id] = { left = M.BURN_ROUNDS, by = p.id } end
  else
    p:tell('It misses.')
  end
  return M.GAVEL_EXTRA
end

sm.on('round_tick', function()
  for id, b in pairs(M.burns) do
    local m = sm.monster(id)
    if m.name == nil then
      M.burns[id] = nil
    else
      local by = sm.player(b.by)
      if by.name == nil then by = nil end
      m:damage{ amount = math.random(15, 25), element = 'fire', by = by }
      b.left = b.left - 1
      if b.left <= 0 then M.burns[id] = nil end
    end
  end
end)

maneuver('throw', function(p, rest)
  local m = foe(p)
  if not m then p:tell('You aren\'t fighting anything to throw at.') return false end
  local w
  if rest ~= nil and rest ~= '' then
    w = M.named_throw(p, rest)
    if w == nil then p:tell('You have no ' .. rest .. ' to throw.') return false end
  else
    w = M.best_throw(p)
    if w == nil then p:tell('You have nothing to throw.') return false end
  end
  local it = sm.item(w)
  if it:has_tag('mjolnir') then return M.throw_mjolnir(p, m, w) end
  if it:has_tag('gavel') then return M.throw_gavel(p, m, w) end
  local name = it.name
  local r = p:extra_blow{ target = m, weapon = w }
  if r.outcome == 'hit' then
    p:tell('You throw your ' .. name .. ' at ' .. m.name .. ' for ' .. r.damage .. ' damage!')
  else
    p:tell('You throw your ' .. name .. ' at ' .. m.name .. ', but miss.')
  end
  p:say_room(p.name .. ' throws ' .. p.his .. ' ' .. name .. ' at ' .. m.name .. '!')
end)

maneuver('sweep', function(p)
  state(p).sweep = true
  p:tell('You ready a sweeping blow.')
end)

-- a readied Sweep takes the next round: one blow at every foe here instead of the round's
sm.on('autocombat_round', function(p, m, spell)
  if spell ~= nil or not is_armsman(p) then return false end
  local st = state(p)
  if not st.sweep or p.energy < p.maxenergy then return false end
  st.sweep = nil
  p:tell('You sweep your weapon through your foes!')
  p:say_room(p.name .. ' sweeps ' .. p.his .. ' weapon through ' .. p.his .. ' foes!')
  for _, foe_m in ipairs(p:monsters_here()) do
    if foe_m.name ~= nil then
      local r = p:extra_blow{ target = foe_m }
      if r.outcome == 'hit' then
        p:tell('' .. foe_m.name .. ' takes ' .. r.damage .. ' damage.')
      end
    end
  end
  p:spend_energy(p.energy)
  return true
end)

return M

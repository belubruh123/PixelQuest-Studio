-- What compiled JavaScript calls (see js.rs): lists, texts and objects that work like in
-- JavaScript, and the objects of the game: player, me, game, find().

local type, getmetatable, setmetatable, rawget, rawset, rawlen, next, pairs, tostring, tonumber, error, select =
  type, getmetatable, setmetatable, rawget, rawset, rawlen, next, pairs, tostring, tonumber, error, select
local table, math, utf8, ipairs, pcall = table, math, utf8, ipairs, pcall   -- a script may use these names itself
local floor, fmod, huge = math.floor, math.fmod, math.huge
local unpack = table.unpack
local luaprint = print

local A, O, TH, PL, GA = {}, {}, {}, {}, {}   -- lists, objects, things on the map, the player, the game
local AM, SM, NM, TM, PM, GM = {}, {}, {}, {}, {}, {}
local LEN = setmetatable({}, {__mode = "k"})   -- lists with empty places: their length
local KEYS = setmetatable({}, {__mode = "k"})  -- objects: their names in the order they came
__SPREAD = {}

-- ---------------------------------------------------------------- lists

local function len(t) return LEN[t] or #t end
local function setlen(t, n) if #t == n then LEN[t] = nil else LEN[t] = n end end
local function arr(t, n)
  setmetatable(t, A)
  if n and #t ~= n then LEN[t] = n elseif n then
    for i = 1, n do if t[i] == nil then LEN[t] = n break end end
  end
  return t
end
__arr = arr
local function isarr(t)
  local mt = getmetatable(t)
  return mt == A or mt == nil and (rawlen(t) > 0 or next(t) == nil)
end
__A = A

local function chars(s)
  local t, n = {}, 0
  for c in s:gmatch("[\0-\127\192-\255][\128-\191]*") do n = n + 1 t[n] = c end
  return t, n
end
local function ascii(s) return not s:find("[\128-\255]") end

-- ---------------------------------------------------------------- values as text

local str
local function num2str(n)
  if n ~= n then return "NaN" end
  if n == huge then return "Infinity" elseif n == -huge then return "-Infinity" end
  if n == floor(n) and n > -1e15 and n < 1e15 then return ("%d"):format(n) end
  return ("%.14g"):format(n)
end
local ESC = {['"'] = '\\"', ["\\"] = "\\\\", ["\n"] = "\\n", ["\t"] = "\\t"}
local function keys_of(o)
  local r, n = {}, 0
  if isarr(o) then
    for i = 1, len(o) do r[i] = i - 1 end
    return r, len(o)
  end
  local seen = {}
  for _, k in ipairs(KEYS[o] or {}) do
    if rawget(o, k) ~= nil and not seen[k] then n = n + 1 r[n] = k seen[k] = true end
  end
  local more = {}
  for k in pairs(o) do
    if not seen[k] and type(k) == "string" and k:sub(1, 2) ~= "__" then more[#more + 1] = k end
  end
  table.sort(more)
  for _, k in ipairs(more) do n = n + 1 r[n] = k end
  return r, n
end
local function json(v, indent, pad, deep)
  local t = type(v)
  if t == "string" then return '"' .. v:gsub('["\\\n\t]', ESC) .. '"' end
  if t ~= "table" then return v == nil and "null" or t == "function" and "function" or str(v) end
  local mt = getmetatable(v)
  if mt == TH or mt == PL or mt == GA then return '"' .. str(v) .. '"' end
  if deep > 8 then return "..." end
  local parts, open, close = {}, "{", "}"
  local inner = indent and pad .. indent or ""
  if isarr(v) then
    open, close = "[", "]"
    for i = 1, len(v) do parts[i] = json(v[i], indent, inner, deep + 1) end
  else
    for i, k in ipairs((keys_of(v))) do
      parts[i] = json(tostring(k), nil, "", 0) .. (indent and ": " or ":") .. json(v[k], indent, inner, deep + 1)
    end
  end
  if #parts == 0 then return open .. close end
  if indent then return open .. "\n" .. inner .. table.concat(parts, ",\n" .. inner) .. "\n" .. pad .. close end
  return open .. table.concat(parts, ",") .. close
end
function str(v)
  local t = type(v)
  if t == "string" then return v end
  if t == "number" then return num2str(v) end
  if t == "nil" then return "undefined" end
  if t == "boolean" then return v and "true" or "false" end
  if t == "table" then
    local mt = getmetatable(v)
    if mt == TH then return __tget(v.__ref, "name") or "" end
    if mt == PL then return "player" end
    if mt == GA then return "game" end
    if rawget(v, "__err") then return "Error: " .. str(v.message) end
    if rawget(v, "__item") then return v.name end
    if isarr(v) then
      local p = {}
      for i = 1, len(v) do p[i] = v[i] == nil and "" or str(v[i]) end
      return table.concat(p, ",")
    end
    return json(v, nil, "", 0)
  end
  return t
end
__str = str

-- ---------------------------------------------------------------- signs

local function t(v) return v ~= nil and v ~= false and v ~= 0 and v ~= "" and v == v end
__t = t
function __and(a, f) if t(a) then return f() end return a end
function __or(a, f) if t(a) then return a end return f() end
function __nn(a, f) if a ~= nil then return a end return f() end
function __pick(c, a, b) if c then return a end return b end
function __if(c, a, b) if c then return a() end return b() end
function __void() end
local function num(v)
  local k = type(v)
  if k == "number" then return v end
  if k == "boolean" then return v and 1 or 0 end
  if k == "string" then
    if not v:find("%S") then return 0 end
    return tonumber(v) or 0 / 0
  end
  if v == nil then return 0 / 0 end
  return 0 / 0
end
__num = num
function __add(a, b)
  local x, y = type(a), type(b)
  if x == "number" and y == "number" then return a + b end
  if x == "string" or y == "string" or x == "table" or y == "table" then return str(a) .. str(b) end
  if a == nil or b == nil then error("one side of + has no value (undefined)", 2) end
  return num(a) + num(b)
end
function __mod(a, b)
  if type(a) ~= "number" or type(b) ~= "number" then a, b = num(a), num(b) end
  if b == 0 then return 0 / 0 end
  local r = fmod(a, b)
  if r == floor(r) then return floor(r) end
  return r
end
local function i32(v)
  v = num(v)
  if v ~= v or v == huge or v == -huge then return 0 end
  v = (v < 0 and -floor(-v) or floor(v)) % 4294967296
  v = floor(v)
  return v >= 2147483648 and v - 4294967296 or v
end
function __bits(op, a, b)
  local x, y = i32(a), i32(b)
  if op == "&" then return i32(x & y) elseif op == "|" then return i32(x | y) elseif op == "^" then return i32(x ~ y)
  elseif op == "~" then return i32(~x) elseif op == "<<" then return i32(x << (y & 31))
  elseif op == ">>" then return floor(x / 2 ^ (y & 31)) end
  return floor((x % 4294967296) / 2 ^ (y & 31))
end
function __typeof(v)
  local k = type(v)
  if k == "nil" then return "undefined" elseif k == "table" then return "object" end
  return k
end

-- ---------------------------------------------------------------- objects

function __obj(...)
  local o, ks, n = setmetatable({}, O), {}, 0
  for i = 1, select("#", ...), 2 do
    local k, v = select(i, ...)
    if k == __SPREAD then
      if type(v) == "table" then
        for _, q in ipairs((keys_of(v))) do
          local val = isarr(v) and v[q + 1] or v[q]
          q = str(q)
          if o[q] == nil then n = n + 1 ks[n] = q end
          o[q] = val
        end
      end
    else
      if type(k) ~= "string" then k = str(k) end
      if o[k] == nil then n = n + 1 ks[n] = k end
      o[k] = v
    end
  end
  KEYS[o] = ks
  return o
end
local this_now
function __take_this() local x = this_now this_now = nil return x end

local function bound(m, o) return function(...) return m(o, ...) end end

local THING = {name = 1, kind = 1, health = 1, hp = 1, maxHealth = 1, maxHp = 1, x = 1, y = 1, facing = 1, visible = 1, solid = 1, frozen = 1, sprite = 1, frame = 1, speed = 1}
local PLAYER = {health = 1, hp = 1, maxHealth = 1, maxHp = 1, gold = 1, attack = 1, defense = 1, speed = 1, level = 1, xp = 1, xpNeeded = 1, x = 1, y = 1, facing = 1, weapon = 1, item = 1, visible = 1, name = 1, carrying = 1, sprite = 1, frozen = 1}
local GAME = {time = 1, map = 1, monsters = 1}

-- The last name that find() didn't find explains most mistakes with something empty.
local function missed()
  return __missed and ". Is there really a \"" .. __missed .. "\" on this map?" or ""
end
function __get(o, k)
  local ty = type(o)
  if ty == "table" then
    local mt = getmetatable(o)
    if mt == O then
      if type(k) == "number" then k = str(k) end
      return o[k]
    elseif mt == A or mt == nil then
      if type(k) == "number" then return o[k + 1] end
      local v = rawget(o, k)
      if v ~= nil then return v end
      if k == "length" then return len(o) end
      if AM[k] and isarr(o) then return bound(AM[k], o) end
      return nil
    elseif mt == TH then
      if THING[k] and not (k == "speed" and rawget(o, k)) then return __tget(o.__ref, k) end
      local v = rawget(o, k)
      if v == nil and TM[k] then return bound(TM[k], o) end
      return v
    elseif mt == PL then
      if PLAYER[k] then return __pget(k) end
      local v = rawget(o, k)
      if v ~= nil then return v end
      if PM[k] then return bound(PM[k], o) end
      return get(k)
    elseif mt == GA then
      if GAME[k] then return __gget(k) end
      local v = rawget(o, k)
      if v ~= nil then return v end
      if GM[k] then return bound(GM[k], o) end
      return get(k)
    end
    return o[k]
  elseif ty == "string" then
    if k == "length" then return ascii(o) and #o or (utf8.len(o) or #o) end
    if type(k) == "number" then return SM.charAt(o, k, true) end
    if SM[k] then return bound(SM[k], o) end
    return nil
  elseif ty == "number" then
    return NM[k] and bound(NM[k], o)
  elseif o == nil then
    error("can't read ." .. str(k) .. " of something that is empty (undefined)" .. missed(), 2)
  end
end
local get_ = __get

local function plain(v)
  local ty = type(v)
  return ty == "nil" or ty == "boolean" or ty == "number" or ty == "string"
end

function __set(o, k, v)
  if type(o) ~= "table" then
    error("can't set ." .. str(k) .. " of " .. (o == nil and "something that is empty (undefined)" .. missed() or "a " .. type(o)), 2)
  end
  local mt = getmetatable(o)
  if mt == O then
    if type(k) ~= "string" then k = str(k) end
    if o[k] == nil and v ~= nil then
      local ks = KEYS[o]
      if not ks then ks = {} KEYS[o] = ks end
      ks[#ks + 1] = k
    end
    o[k] = v
  elseif mt == A or mt == nil and type(k) == "number" then
    if type(k) == "number" then
      local n = len(o)
      o[k + 1] = v
      if k + 1 > n then setlen(o, k + 1) elseif v == nil then LEN[o] = n end
    elseif k == "length" then
      for i = v + 1, len(o) do o[i] = nil end
      setlen(o, v)
    else
      rawset(o, k, v)
    end
  elseif mt == TH then
    if THING[k] and not (k == "speed" and rawget(o, k)) then __tset(o.__ref, k, v) else rawset(o, k, v) end
  elseif mt == PL then
    if PLAYER[k] then __pset(k, v) elseif plain(v) then rawset(o, k, nil) set(k, v) else rawset(o, k, v) end
  elseif mt == GA then
    if GAME[k] then error("game." .. k .. " can't be changed", 2) end
    if plain(v) then rawset(o, k, nil) set(k, v) else rawset(o, k, v) end
  else
    o[k] = v
  end
end

function __call(o, k, ...)
  local ty = type(o)
  if ty == "table" then
    local mt = getmetatable(o)
    local v
    if mt == A then v = AM[k] and not rawget(o, k) and AM[k]
    elseif mt == TH then v = not rawget(o, k) and TM[k]
    elseif mt == PL then v = not rawget(o, k) and PM[k]
    elseif mt == GA then v = not rawget(o, k) and GM[k] end
    if v then return v(o, ...) end
    if type(k) == "number" then v = get_(o, k) else v = rawget(o, k) end
    if type(v) == "function" then
      this_now = o
      return v(...)
    end
    if v == nil and mt == nil and isarr(o) and AM[k] then return AM[k](o, ...) end
    if k == "toString" then return str(o) elseif k == "hasOwnProperty" then return rawget(o, (...)) ~= nil end
    local what = mt == PL and "player" or mt == TH and "a thing on the map" or mt == GA and "game" or mt == A and "a list" or "this object"
    local hint = __near_word(str(k), mt == PL and "player" or mt == TH and "me" or "")
    error(what .. " has no function called \"" .. str(k) .. "\"" .. (hint and ". Did you mean " .. hint .. "()?" or ""), 2)
  elseif ty == "string" then
    if SM[k] then return SM[k](o, ...) end
    error("a text has no function called \"" .. str(k) .. "\"", 2)
  elseif ty == "number" then
    if NM[k] then return NM[k](o, ...) end
    error("a number has no function called \"" .. str(k) .. "\"", 2)
  elseif ty == "function" then
    if k == "call" then this_now = (...) return o(select(2, ...)) end
    error("write the round brackets: a function does nothing without ()", 2)
  elseif ty == "boolean" and k == "toString" then
    return str(o)
  end
  error("can't use ." .. str(k) .. "() on something that is empty (undefined)" .. missed(), 2)
end

function __delete(o, k)
  if type(o) == "table" then
    if getmetatable(o) == A then o[k + 1] = nil else __set(o, k, nil) end
  end
  return true
end
function __in(k, o)
  if type(o) ~= "table" then error("\"in\" needs an object", 2) end
  if type(k) == "number" and isarr(o) then return k >= 0 and k < len(o) end
  return get_(o, k) ~= nil
end
function __without(o, names)
  local r, skip = __obj(), {}
  for _, k in ipairs(names) do skip[k] = true end
  for _, k in ipairs((keys_of(o))) do if not skip[k] then __set(r, k, o[k]) end end
  return r
end
function __nothing(v, name)
  if type(v) == "function" then error(name .. " alone does nothing. Write " .. name .. "()", 2) end
end
function __setting(k, v) end
O.__concat = function(a, b) return str(a) .. str(b) end

local function list_of(o, what)
  if type(o) == "table" and isarr(o) then return o, len(o) end
  if type(o) == "string" then return chars(o) end
  if o == nil then error(what .. " needs a list, but this is empty (undefined)", 3) end
  error(what .. " needs a list. For the names in an object: for (const name in object)", 3)
end
function __of(o)
  local l, n = list_of(o, "for ... of")
  local i = 0
  return function()
    i = i + 1
    if l == o then n = len(o) end
    if i <= n then return i, l[i] end
  end
end
function __keys(o)
  if type(o) ~= "table" then error("for ... in needs an object", 2) end
  return ipairs((keys_of(o)))
end
function __of_list(o)
  if o == nil then return arr({}, 0) end
  local l, n = list_of(o, "...")
  return l == o and o or arr(l, n)
end
function __flat(parts)
  local r, n = {}, 0
  for _, p in ipairs(parts) do for i = 1, len(p) do n = n + 1 r[n] = p[i] end end
  return arr(r, n)
end
function __unpack(l) return unpack(l, 1, len(l)) end
function __new_array(...)
  local n = select("#", ...)
  local first = ...
  if n == 1 and type(first) == "number" then
    local r = setmetatable({}, A)
    setlen(r, first)
    return r
  end
  return arr({...}, n)
end

-- ---------------------------------------------------------------- mistakes

local last_error, last_text
function Error(msg) return __obj("name", "Error", "message", str(msg), "__err", true) end
function __throw(v)
  last_error = v
  last_text = type(v) == "table" and v.message and str(v.message) or str(v)
  error(last_text, 0)
end
function __caught(e)
  if type(e) == "string" and e == last_text then return last_error end
  local m = tostring(e):gsub("^%[string [^\n]-%]:%d+: ", ""):gsub("\nstack traceback.*", "")
  return Error(m)
end

-- ---------------------------------------------------------------- what lists can do

local function from(i, n, def)
  if i == nil then return def end
  i = floor(num(i))
  if i < 0 then i = i + n if i < 0 then i = 0 end elseif i > n then i = n end
  return i
end
local function same(v) return function(x) return x == v end end

function AM.push(o, ...)
  local n = len(o)
  for i = 1, select("#", ...) do n = n + 1 o[n] = (select(i, ...)) end
  if LEN[o] or #o ~= n then setlen(o, n) end
  return n
end
function AM.pop(o)
  local n = len(o)
  local v = o[n]
  if n > 0 then o[n] = nil if LEN[o] then setlen(o, n - 1) end end
  return v
end
function AM.splice(o, at, count, ...)
  local n = len(o)
  at = from(at, n, 0)
  if count == nil then count = n - at end
  if count > n - at then count = n - at end
  if count < 0 then count = 0 end
  local out, rest = {}, {}
  for i = 1, count do out[i] = o[at + i] end
  for i = at + count + 1, n do rest[i - at - count] = o[i] end
  for i = at + 1, n do o[i] = nil end
  local m, r = select("#", ...), n - at - count
  for i = 1, m do o[at + i] = (select(i, ...)) end
  for i = 1, r do o[at + m + i] = rest[i] end
  LEN[o] = nil
  if #o ~= at + m + r then LEN[o] = at + m + r end
  return arr(out, count)
end
function AM.shift(o) return AM.splice(o, 0, 1)[1] end
function AM.unshift(o, ...) AM.splice(o, 0, 0, ...) return len(o) end
function AM.slice(o, a, b)
  local n = len(o)
  a, b = from(a, n, 0), from(b, n, n)
  local r = {}
  for i = a + 1, b do r[i - a] = o[i] end
  return arr(r, b > a and b - a or 0)
end
function AM.concat(o, ...)
  local r = AM.slice(o)
  for i = 1, select("#", ...) do
    local v = select(i, ...)
    if type(v) == "table" and isarr(v) then for q = 1, len(v) do AM.push(r, v[q]) end else AM.push(r, v) end
  end
  return r
end
function AM.join(o, sep)
  local p = {}
  for i = 1, len(o) do p[i] = o[i] == nil and "" or str(o[i]) end
  return table.concat(p, sep == nil and "," or str(sep))
end
function AM.findIndex(o, f) for i = 1, len(o) do if t(f(o[i], i - 1, o)) then return i - 1 end end return -1 end
function AM.find(o, f) for i = 1, len(o) do if t(f(o[i], i - 1, o)) then return o[i] end end end
function AM.indexOf(o, v) return AM.findIndex(o, same(v)) end
function AM.lastIndexOf(o, v) for i = len(o), 1, -1 do if o[i] == v then return i - 1 end end return -1 end
function AM.includes(o, v) return AM.findIndex(o, same(v)) >= 0 end
function AM.forEach(o, f) for i = 1, len(o) do f(o[i], i - 1, o) end end
function AM.map(o, f)
  local r, n = {}, len(o)
  for i = 1, n do r[i] = f(o[i], i - 1, o) end
  return arr(r, n)
end
function AM.filter(o, f)
  local r, n = {}, 0
  for i = 1, len(o) do local v = o[i] if t(f(v, i - 1, o)) then n = n + 1 r[n] = v end end
  return arr(r, n)
end
function AM.some(o, f) return AM.findIndex(o, f) >= 0 end
function AM.every(o, f) return AM.findIndex(o, function(...) return not t(f(...)) end) < 0 end
function AM.reduce(o, f, ...)
  local acc, i = ..., 1
  if select("#", ...) == 0 then acc, i = o[1], 2 end
  for q = i, len(o) do acc = f(acc, o[q], q - 1, o) end
  return acc
end
function AM.reverse(o)
  local n = len(o)
  for i = 1, n // 2 do o[i], o[n + 1 - i] = o[n + 1 - i], o[i] end
  return o
end
function AM.fill(o, v, a, b)
  local n = len(o)
  for i = from(a, n, 0) + 1, from(b, n, n) do o[i] = v end
  setlen(o, n)
  return o
end
function AM.at(o, i) if i < 0 then i = i + len(o) end return o[i + 1] end
function AM.flat(o, deep)
  local r = arr({}, 0)
  for i = 1, len(o) do
    local v = o[i]
    if type(v) == "table" and isarr(v) and (deep or 1) > 0 then
      v = AM.flat(v, (deep or 1) - 1)
      for q = 1, len(v) do AM.push(r, v[q]) end
    else AM.push(r, v) end
  end
  return r
end
function AM.flatMap(o, f) return AM.flat(AM.map(o, f)) end
function AM.keys(o) return AM.map(o, function(_, i) return i end) end
function AM.values(o) return AM.slice(o) end
function AM.entries(o) return AM.map(o, function(v, i) return arr({i, v}, 2) end) end
function AM.toString(o) return str(o) end
function AM.sort(o, f)
  -- numbers by size, texts by the alphabet; equal ones stay in their order
  local less = f and function(a, b) return num(f(a, b)) < 0 end or function(a, b)
    if type(a) == "number" and type(b) == "number" then return a < b end
    return str(a) < str(b)
  end
  local function sorted(l, a, b)
    if b - a < 1 then return b == a and {l[a]} or {} end
    local m = (a + b) // 2
    local x, y, r, i, j = sorted(l, a, m), sorted(l, m + 1, b), {}, 1, 1
    for k = 1, b - a + 1 do
      if j > #y or i <= #x and not less(y[j], x[i]) then r[k] = x[i] i = i + 1 else r[k] = y[j] j = j + 1 end
    end
    return r
  end
  local r = sorted(o, 1, len(o))
  for i = 1, #r do o[i] = r[i] end
  return o
end

-- ---------------------------------------------------------------- what texts and numbers can do

local function sub(s, a, b)   -- characters a+1 .. b
  if b <= a then return "" end
  if ascii(s) then return s:sub(a + 1, b) end
  local c = chars(s)
  return table.concat(c, "", a + 1, b < #c and b or #c)
end
local function slen(s) return ascii(s) and #s or (utf8.len(s) or #s) end
function SM.charAt(s, i, none)
  local c = i and i >= 0 and sub(s, i, i + 1) or ""
  if c == "" and none == true then return nil end
  return c
end
function SM.at(s, i) if i < 0 then i = i + slen(s) end return SM.charAt(s, i, true) end
function SM.slice(s, a, b) local n = slen(s) return sub(s, from(a, n, 0), from(b, n, n)) end
function SM.substring(s, a, b)
  local n = slen(s)
  a, b = num(a or 0), num(b or n)
  if a > b then a, b = b, a end
  return sub(s, from(a < 0 and 0 or a, n, 0), from(b < 0 and 0 or b, n, n))
end
function SM.toUpperCase(s) return (s:upper()) end
function SM.toLowerCase(s) return (s:lower()) end
function SM.trim(s) return (s:match("^%s*(.-)%s*$")) end
function SM.trimStart(s) return (s:match("^%s*(.*)$")) end
function SM.trimEnd(s) return (s:match("^(.-)%s*$")) end
function SM.includes(s, w) return s:find(str(w), 1, true) ~= nil end
function SM.startsWith(s, w) w = str(w) return s:sub(1, #w) == w end
function SM.endsWith(s, w) w = str(w) return w == "" or s:sub(-#w) == w end
function SM.indexOf(s, w)
  local i = s:find(str(w), 1, true)
  return i and slen(s:sub(1, i - 1)) or -1
end
function SM.lastIndexOf(s, w)
  local at, i = -1, 0
  while true do
    i = s:find(str(w), i + 1, true)
    if not i then return at end
    at = slen(s:sub(1, i - 1))
  end
end
SM["repeat"] = function(s, n) return s:rep(floor(n)) end
function SM.split(s, sep)
  if sep == nil then return arr({s}, 1) end
  if sep == "" then return arr(chars(s)) end
  local r, at = {}, 1
  while true do
    local a, b = s:find(sep, at, true)
    if not a then break end
    r[#r + 1] = s:sub(at, a - 1)
    at = b + 1
  end
  r[#r + 1] = s:sub(at)
  return arr(r)
end
local function put(s, w, by, all)
  w = str(w)
  if w == "" then return s end
  local out, at = {}, 1
  repeat
    local a, b = s:find(w, at, true)
    if not a then break end
    out[#out + 1] = s:sub(at, a - 1)
    out[#out + 1] = type(by) == "function" and str(by(w)) or str(by)
    at = b + 1
  until not all
  return table.concat(out) .. s:sub(at)
end
function SM.replace(s, w, by) return put(s, w, by, false) end
function SM.replaceAll(s, w, by) return put(s, w, by, true) end
local function pad(s, n, with)
  local k = floor(n) - slen(s)
  if k <= 0 then return "" end
  with = with and str(with) or " "
  return sub(with:rep(k), 0, k)
end
function SM.padStart(s, n, with) return pad(s, n, with) .. s end
function SM.padEnd(s, n, with) return s .. pad(s, n, with) end
function SM.concat(s, ...)
  for i = 1, select("#", ...) do s = s .. str((select(i, ...))) end
  return s
end
function SM.toString(s) return s end
function SM.charCodeAt(s, i) local c = SM.charAt(s, i or 0) return c ~= "" and utf8.codepoint(c) or 0 / 0 end
function NM.toFixed(n, d) return ("%." .. floor(d or 0) .. "f"):format(n) end
function NM.toString(n) return num2str(n) end
function NM.toLocaleString(n) return num2str(n) end

-- ---------------------------------------------------------------- the usual helpers

local function max(...)
  local r = -huge
  for i = 1, select("#", ...) do local v = num((select(i, ...))) if v ~= v then return v end if v > r then r = v end end
  return r
end
Math = {
  PI = math.pi, E = math.exp(1), SQRT2 = 2 ^ 0.5, abs = math.abs, sin = math.sin, cos = math.cos, tan = math.tan,
  asin = math.asin, acos = math.acos, exp = math.exp, random = function() return __random() end,
  sqrt = function(v) return v ^ 0.5 end, pow = function(a, b) return a ^ b end,
  atan = function(v) return math.atan(v) end, atan2 = function(y, x) return math.atan(y, x) end,
  log = function(v) return math.log(v) end, log2 = function(v) return math.log(v, 2) end, log10 = function(v) return math.log(v, 10) end,
  floor = function(v) v = num(v) return v == v and v ~= huge and v ~= -huge and floor(v) or v end,
  ceil = function(v) v = num(v) return v == v and v ~= huge and v ~= -huge and math.ceil(v) or v end,
  round = function(v) v = num(v) return v == v and v ~= huge and v ~= -huge and floor(v + 0.5) or v end,
  trunc = function(v) v = num(v) return v < 0 and math.ceil(v) or floor(v) end,
  sign = function(v) v = num(v) return v > 0 and 1 or v < 0 and -1 or 0 end,
  hypot = function(a, b) return (a * a + (b or 0) * (b or 0)) ^ 0.5 end,
  max = max,
  min = function(...)
    local r = huge
    for i = 1, select("#", ...) do local v = num((select(i, ...))) if v ~= v then return v end if v < r then r = v end end
    return r
  end,
}
console = {log = function(...)
  local p = {}
  for i = 1, select("#", ...) do
    local v = select(i, ...)
    p[i] = type(v) == "table" and getmetatable(v) ~= TH and getmetatable(v) ~= PL and json(v, nil, "", 0) or str(v)
  end
  luaprint(table.concat(p, " "))
end}
console.warn, console.error, console.info = console.log, console.log, console.log
Object = {
  keys = function(o) local k, n = keys_of(o) for i = 1, n do k[i] = str(k[i]) end return arr(k, n) end,
  values = function(o) local k, n = keys_of(o) for i = 1, n do k[i] = get_(o, k[i]) end return arr(k, n) end,
  entries = function(o) local k, n = keys_of(o) for i = 1, n do k[i] = arr({str(k[i]), get_(o, k[i])}, 2) end return arr(k, n) end,
  assign = function(o, ...)
    for i = 1, select("#", ...) do
      local v = select(i, ...)
      if v then for _, k in ipairs((keys_of(v))) do __set(o, k, get_(v, k)) end end
    end
    return o
  end,
  fromEntries = function(l) local o = __obj() for i = 1, len(l) do __set(o, l[i][1], l[i][2]) end return o end,
  freeze = function(o) return o end,
}
Array = {
  isArray = function(o) return type(o) == "table" and isarr(o) end,
  of = function(...) return arr({...}, select("#", ...)) end,
  from = function(o, f)
    local l
    if type(o) == "table" and not isarr(o) then l = __new_array(o.length or 0) else l = AM.slice(__of_list(o)) end
    return f and AM.map(l, f) or l
  end,
}
JSON = {stringify = function(v, _, i) return json(v, type(i) == "number" and (" "):rep(i) or i, "", 0) end}
Number = setmetatable({
  isInteger = function(v) return type(v) == "number" and v == floor(v) end,
  parseFloat = function(v) return parseFloat(v) end, parseInt = function(v) return parseInt(v) end,
}, {__call = function(_, v) return num(v == nil and 0 or v) end})
String = function(v) return str(v) end
Boolean = function(v) return t(v) end
function parseFloat(v) return tonumber((str(v):match("^%s*[+-]?%d*%.?%d*"))) or 0 / 0 end
function parseInt(v, base)
  if base and base ~= 10 then return tonumber(str(v), base) or 0 / 0 end
  return math.tointeger(tonumber((str(v):match("^%s*([+-]?%d+)")))) or 0 / 0
end
function isNaN(v) v = num(v) return v ~= v end

-- ---------------------------------------------------------------- the game

local things = {}
local function there(v, name)
  if v == nil then __missed = name end
  return v
end
local NAMES = {health = "health", maxHealth = "maxHealth"}
function __thing(ref)
  if ref == nil then return nil end
  local o = things[ref]
  if not o then
    o = setmetatable({__ref = ref}, TH)
    things[ref] = o
  end
  return o
end
function __new_map() things = {} __missed = nil end
local function things_of(refs)
  local r = {}
  for i, ref in ipairs(refs) do r[i] = __thing(ref) end
  return arr(r)
end

-- Somebody or something on the map: find("Nell").walk("up", 3)
function find(name)
  if type(name) == "table" then return name end
  if name == "player" then return player end
  return there(__thing(__find(str(name))), str(name))
end
-- All living monsters in the room: for (const m of monsters()) m.freeze(3)
function monsters(name) return things_of(__monsters(name)) end
-- A new monster (or thing) like one that is on a map: spawn("Bat", 5, 3)
function spawn(name, x, y)
  if type(x) == "table" then x, y = get_(x, "x"), get_(x, "y") end
  return __thing(__spawn(name, x, y))
end

local function texts(l)
  local r = {}
  for i = 1, len(l) do r[i] = str(l[i]) end
  return r
end
-- random(1, 6): a number. random(list): one thing out of it.
local random_number = random
function random(a, b)
  if type(a) == "table" then
    local n = len(a)
    return n > 0 and a[random_number(1, n)] or nil
  end
  return random_number(a, b)
end
local yesno = {"Yes", "No"}
-- ask("Really?") gives true or false. With answers it gives the answer: ask("Which?", "Red", "Blue") == "Red"
-- With functions the chosen one runs: ask("Which?", { Red() { ... }, Blue() { ... } })
local function ask_with(name, q, first, ...)
  if first == nil then return __ask_for(str(q), yesno, name) == 1 end
  if type(first) == "table" and not isarr(first) then
    local ks = keys_of(first)
    local k = ks[__ask_for(str(q), texts(ks), name)]
    local v = first[k]
    if type(v) == "function" then return v() end
    return v == nil and k or v
  end
  local l = {}
  for _, v in ipairs({first, ...}) do
    if type(v) == "table" and isarr(v) then for i = 1, len(v) do l[#l + 1] = str(v[i]) end else l[#l + 1] = str(v) end
  end
  return l[__ask_for(str(q), l, name)]
end
function __js_ask(q, ...) return ask_with(nil, q, ...) end
function __js_spot(name) local x, y = spot(name) return __obj("x", x, "y", y) end
function __js_pos(who) local x, y = pos(who) return __obj("x", x, "y", y) end
function __js_say(text, name)
  if type(text) == "table" and isarr(text) then
    for i = 1, len(text) do say(str(text[i]), name) end
    return
  end
  return say(str(text), name)
end
function __js_toss() return _G["throw"]() end
function __js_notify(text) return notify(str(text)) end
-- status("poison", 4)   status({ poison: 4, slow: 2 })   status(nothing) does nothing
function status(what, secs, who)
  if type(what) == "table" then
    for _, k in ipairs((keys_of(what))) do __status(k, num(what[k]), who) end
  elseif what ~= nil then
    __status(str(what), secs, who)
  end
end
-- A setting at the top of a script: health: 3
function __bind_setting(o, settings)
  return function(k, v)
    settings[k] = v
    if k == "x" or k == "y" or k == "name" or not o then return end
    if THING[k] and k ~= "speed" then __tset(o.__ref, k, v) else rawset(o, k, v) end
  end
end
-- what the sword does to a thing with health: 3
function __plain_hit(o) return function(strength) TM.hurt(o, strength) end end
function setTimeout(f, ms) __later(f, (ms or 0) / 1000) end
function after(sec, f) __later(f, sec or 0) end

-- a function that takes "who" as its argument number n becomes a method
local function who_last(name, n)
  return function(o, ...)
    local a = {...}
    a[n] = o.__ref
    return _G[name](unpack(a, 1, n))
  end
end
-- a function that is about the thing whose script runs becomes a method of any thing
local function as_owner(name)
  return function(o, ...)
    local old = __become(o.__ref)
    local ok, r = pcall(_G[name], ...)
    __become_again(old)
    if not ok then error(r, 0) end
    return r
  end
end
for m, n in pairs({hide = 1, show = 1, hop = 1, emote = 2, face = 2, freeze = 2, anim = 2, sprite = 2, frame = 2, glow = 2, status = 3, has_status = 2}) do
  local f = who_last(m, n)
  TM[m], PM[m] = f, f
end
TM.hasStatus, PM.hasStatus = TM.has_status, PM.has_status
TM.is, PM.is = TM.has_status, PM.has_status
for m, name in pairs({
  chase = "chase", wander = "wander", stay = "stay", fly = "fly", circleHome = "circle_home", seesPlayer = "sees_player", linedUp = "lined_up", hitWall = "hit_wall",
  shoot = "shoot", hurtPlayer = "hurt_player", hurt = "lose_health", drop = "drop", smash = "smash", stayDefeated = "stay_defeated", mark = "mark", marked = "marked",
  open = "open_door", close = "close_door", inRoom = "player_in_room",
}) do TM[m] = as_owner(name) end
local function walk_as(o, to, steps)
  if type(to) == "table" then return walk(to, o.__ref) end
  if type(to) == "number" then return walk(to, steps, o.__ref) end
  return walk(to, steps or 1, o.__ref)
end
TM.walk, PM.walk = walk_as, walk_as
local function move_to(o, x, y)
  if type(x) == "table" or type(x) == "string" then return teleport(x, o.__ref) end
  return teleport(x, y, o.__ref)
end
TM.go = move_to
function TM.say(o, text) return __js_say(text, __tget(o.__ref, "name")) end
function TM.ask(o, ...) return ask_with(__tget(o.__ref, "name"), ...) end
function TM.heal(o, n) __tset(o.__ref, "health", math.min((__tget(o.__ref, "health") or 0) + (n or 999), __tget(o.__ref, "maxHealth") or 1)) end
function TM.move(o, x, y) return move_to(o, x, y) end

player = setmetatable({__ref = "player"}, PL)
me = player
function PM.has(_, item, n) return has(str(item), n) end
function PM.count(_, item) return count(str(item)) end
function PM.give(_, item, n, quiet) return give(str(item), n, quiet) end
function PM.take(_, item, n) return take(str(item), n) end
function PM.wear(_, item) return wear(str(item)) end
function PM.takeOff(_, item) return take_off(str(item)) end
function PM.wearing(_, item) return wearing(str(item)) end
function PM.use(_, item) return use_item(item and str(item)) end
function PM.heal(_, n) return heal(n) end
function PM.hurt(_, n) return damage(n) end
function PM.go(_, ...) return go(...) end
function PM.jump(_, ...) return jump(...) end
function PM.swing(_, ...) return swing(...) end
function PM.say(_, text) return __js_say(text, "") end
function PM.freeze(_, sec) return status("freeze", sec or 2, "player") end

game = setmetatable({}, GA)
function GM.save() return save_game() end
GM["end"] = function(_, text) return the_end(text) end
function GM.title() return to_title() end
function GM.open(_, name) return open_screen(name) end
function GM.close(_, name) return close_screen(name) end
function GM.text(_, screen, part, v) return ui_text(screen, part, v == nil and v or str(v)) end

-- Drops: drop("Heart")  drop("Gold", 5)  drop({ Gold: 50, Heart: 20 })  drop([["Gold", 50, 3]])
-- The number behind the name is the chance in percent.
-- drop("Star", 1, "Gate"): it falls out of the sky at a spot, on somebody, or at { x: 5, y: 3 }.
function __drops(d)
  local r = {}
  if isarr(d) then
    for i = 1, len(d) do
      local e = d[i]
      if type(e) == "table" then r[i] = {str(e[1]), num(e[2] or 100), num(e[3] or 1)} else r[i] = {str(e), 100, 1} end
    end
  else
    for i, k in ipairs((keys_of(d))) do
      local v = d[k]
      if type(v) == "table" then r[i] = {k, num(isarr(v) and v[1] or v.chance or 100), num(isarr(v) and v[2] or v.count or 1)} else r[i] = {k, num(v), 1} end
    end
  end
  return r
end
local drop_one = drop
function drop(what, n, at)
  if type(n) == "table" or type(n) == "string" then n, at = nil, n end
  local x, y
  if at ~= nil then
    local p = at
    if type(at) == "string" then
      local ok, sx, sy = pcall(spot, at)
      p = ok and {x = sx, y = sy} or find(at)
    end
    if p == nil then error("drop(): there is no spot and nobody called \"" .. str(at) .. "\" on this map", 2) end
    x, y = num(p.x), num(p.y)
  end
  if type(what) ~= "table" then return drop_one(what, n, x, y) end
  for _, d in ipairs(__drops(what)) do
    if __random() * 100 < d[2] then drop_one(d[1], d[3], x, y) end
  end
end
function __is_table(v) return type(v) == "table" and getmetatable(v) ~= TH end

-- What a dead monster, a chest... holds, for the code that other scripts call
__OBJ, __TH, __PL = O, TH, PL
function __item_object(t) t.__item = true return setmetatable(t, O) end

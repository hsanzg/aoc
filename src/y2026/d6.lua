adj = setmetatable({}, {
  -- A poor man's `defaultdict(list)` in Lua.
  __index = function (t, k) return rawset(t, k, {})[k] end
})

for line in io.lines() do
  local u, rest = line:match('^(%d+)-(.+)$')
  u = tonumber(u)
  for v in rest:gmatch('%d+') do
    v = tonumber(v)
    adj[u][v] = true; adj[v][u] = true
  end
end

function del_edge (u, v)
  adj[u][v] = nil; adj[v][u] = nil
end

outer, deg = {}, 0
for u, vs in pairs(adj) do
  local k = 0
  for _ in pairs(vs) do k = k + 1 end
  if k == 2 then corner = u end
  if k <= 3 then outer[u] = true end
  deg = deg + 1
end

n, grid = math.sqrt(deg), {}
for i=1,n do
  grid[i] = {}
  for j=1,n do
    local v
    local a, l = i > 1 and grid[i - 1][j], grid[i][j - 1]
    if a then
      v = next(adj[a])
    elseif l then
      for c in pairs(adj[l]) do
        if outer[c] then v = c break end
      end
    else v = corner end
    grid[i][j] = v
    if a then del_edge(v, a) end
    if l then del_edge(v, l) end
  end
end

mid = n // 2 + 1
print(grid[mid][mid])

-- Source and destination points in homogeneous coordinates.
P = {{}, {}, {}}
Q = {{47, 29, 56}, {30, 59, 35}, {1, 1, 1}}
for v=1,3 do
  for i=1,n do
  for j=1,n do
    if grid[i][j] == v then
      P[1][v], P[2][v], P[3][v] = i, j, 1
    end
  end end
end

function dot (u, v) return u[1]*v[1]+u[2]*v[2]+u[3]*v[3] end
function cross (u, v)
  return {u[2]*v[3]-u[3]*v[2], u[3]*v[1]-u[1]*v[3], u[1]*v[2]-u[2]*v[1]}
end

-- Solve X*A=B for X, where A and B are 3x3 tables of rows.
function solve (A, B)
  local c = {cross(A[2], A[3]), cross(A[3], A[1]), cross(A[1], A[2])}
  local d = dot(A[1], c[1]) -- det(A).
  local X = {}
  for i=1,3 do
    X[i] = {}
    for j=1,3 do X[i][j] = dot(B[i], c[j]) / d end -- Cramer's rule.
  end
  return X
end

X = solve(P, Q)

s = {}
for i=1,n do
for j=1,n do
  if grid[i][j] == 2026 then
    p = {i, j, 1}
    for k=1,2 do s[k] = math.floor(dot(X[k], p)) end
  end
end end
print(s[1] .. ',' .. s[2])

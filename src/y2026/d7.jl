using SparseArrays

const AT_RE = r"^(\w+) is at (\d+),(\d+)$"
const REL_RE = r"^(\w+) is ([+-]\d+),([+-]\d+) from (\w+)$"
const BETW_RE = r"^(\w+) is between (\w+) and (\w+)$"

locs = Dict{String,Int}()
loc_ix(l) = get!(locs, l, length(locs) + 1)

I, J, V, b = Int[], Int[], Int[], NTuple{2,Int}[]
function constraint(terms, rhs)
  push!(b, rhs)
  for (l, v) in terms
    push!(I, length(b)); push!(J, loc_ix(l)); push!(V, v)
  end
end

for line = eachline()
  if (m = match(AT_RE, line)) !== nothing
    v, x, y = m
    constraint([v => 1], parse.(Int, (x, y)))
  elseif (m = match(REL_RE, line)) !== nothing
    u, dx, dy, v = m
    constraint([u => 1, v => -1], parse.(Int, (dx, dy)))
  else
    u, v, w = match(BETW_RE, line)
    constraint([v => 1, w => 1, u => -2], (0, 0))
  end
end

A = sparse(I, J, V, length(b), length(locs))
B = [r[d] for r in b, d in 1:2]

P = A \ B
pos(l) = P[loc_ix(l), :]
print(pos("SHOVEL"), " ", pos("X"))

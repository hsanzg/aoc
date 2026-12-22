import std/[algorithm, heapqueue, tables]

type
  Map = seq[string]
  Room = tuple[rec, mun: Map]
  Dir = enum right, top, bottom, left
  Dists = array[6, int]

proc opp(d: Dir): Dir = Dir(3 - ord d)

proc pairIx(a, b: Dir): int =
  let (l, h) = (min(ord a, ord b), max(ord a, ord b))
  l * (5 - l) div 2 + h - 1

proc readMap(): Map =
  for l in stdin.lines:
    if l != "": result.add l
    elif result.len > 0: return

var rs: Table[char, Room]
for h in stdin.lines:
  if h != "":
    rs[h[6]] = (readMap(), readMap())

const
  inf = high(int)
  ofs: array[Dir, (int, int)] = [(0, 1), (-1, 0), (1, 0), (0, -1)]

let
  n = rs['T'].rec.len
  h = n div 2
  ms: array[Dir, (int, int)] = [(h, n - 1), (0, h), (n - 1, h), (h, 0)]

var memo: Table[(char, int), Dists]

# Compute the distances between the outer middle
# doors of room `c`, after expanding it `l` times.
proc midDists(c: char, l: int): Dists =
  if l < 0:
    result.fill(if c == '.': 0 else: inf)
    return
  memo.withValue((c, l), ds): return ds[]

  let m = if l == 0: rs[c].mun else: rs[c].rec
  for sd in right..bottom:
    var
      q = [(0, ms[sd], sd)].toHeapQueue
      gs: Table[((int, int), Dir), int]
    while q.len > 0:
      let (g, (i, j), d) = q.pop()
      if gs.hasKeyOrPut(((i, j), d), g): continue

      let
        (di, dj) = ofs[d]
        (ip, jp) = (i + di, j + dj)
      if ip in 0..<n and jp in 0..<n:
        q.push((g + 1, (ip, jp), opp d))

      # We cheat by assuming that a shortest path
      # changes rooms (recursive or mundane) only
      # through their middle doors `ms`. 
      let cds = midDists(m[i][j], l - 1)
      for dp in Dir:
        if dp == d: continue
        let cd = cds[pairIx(d, dp)]
        if cd < inf:
          q.push((g + cd, (i, j), dp))

    for ed in succ(sd)..left:
      let g = gs.getOrDefault((ms[ed], ed), inf)
      result[pairIx(sd, ed)] = g

  memo[(c, l)] = result

let ds = midDists('T', 9)
echo ds[pairIx(left, right)]

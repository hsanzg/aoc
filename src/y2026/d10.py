import sys
from heapq import heappush, heappop
from functools import cache

DI, DJ, INF = (-1, 1, 0, 0), (0, 0, -1, 1), 999999

p1, p2 = 1, 1
for g in sys.stdin.read().split('\n\n'):
  g = g.splitlines()
  m, n = len(g), len(g[0])

  rs, ss = [], []
  for i, r in enumerate(g):
    for j, c in enumerate(r):
      if c == '@':   rs.append((i, j))
      elif c == 'S': ss.append((i, j))
  rs = tuple(rs) # make hashable.

  # Compute the distance from every cell to each shelter.
  sds = []
  for si, sj in ss:
    ds = [[INF] * n for _ in range(m)]
    ds[si][sj] = 0
    q = [(0, si, sj)]
    while q:
      ud, ui, uj = heappop(q)
      if ud > ds[ui][uj]: continue # outdated.
      for d in range(4):
        vi, vj = ui + DI[d], uj + DJ[d]
        if not (0 <= vi < m) or not (0 <= vj < n): continue
        if g[vi][vj] == '#': continue
        if (vd := ud + 1) < ds[vi][vj]:
          ds[vi][vj] = vd
          heappush(q, (vd, vi, vj))
    sds.append(ds)

  # Find the minimum number of instructions needed
  # by any legal assignment of shelters to robots.
  r, s = len(rs), len(ss)
  A = [[sd[ri][rj] for sd in sds] for ri, rj in rs]
  @cache
  def min_instrs(i, u):
    if i == r: return 0
    return min(A[i][j] + min_instrs(i + 1, u | (1 << j))
               for j in range(s) if not u & (1 << j))
  p1 *= min_instrs(0, 0)

  # Now assuming that instructions are broadcasted
  # to all robots.
  cs = {rs: 0}
  q = [(0, 0, rs)]
  while q:
    _, c, ps = heappop(q)
    if c > cs[ps]: continue
    if all(p in ss for p in ps): break
    for d in range(4):
      di, dj = DI[d], DJ[d]
      psp = tuple((i + di, j + dj) if g[i + di][j + dj] != '#' else (i, j)
                  for i, j in ps)
      if (cp := c + 1) < cs.get(psp, INF):
        cs[psp] = cp
        hp = max(min(sd[ri][rj] for sd in sds) for ri, rj in psp)
        heappush(q, (cp + hp, cp, psp))
  p2 *= c
print(p1, p2)

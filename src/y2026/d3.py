import sys

a = [[c == '#' for c in l.rstrip()] for l in sys.stdin]
m, n, s, r = len(a), len(a[0]), 0, 0

for i in range(m - 1):
  for k in range(1, m - i):
    for j in range(n - k):
      if not a[i][j]: continue
      ip, jp = i + k, j + k
      for d in range(min(m - ip, j + 1)):
        if a[i + d][jp] and a[ip][j - d] and a[ip + d][jp - d]:
          if d == 0: s += 1
          r += 1

print(s, r)

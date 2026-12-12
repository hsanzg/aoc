import std::io;

// `d ^ 1` is the direction opposite to `d`.
const sz UP = 0;
const sz DOWN = 1;
const sz LEFT = 2;
const sz RIGHT = 3;

const String SHAPES = "...|.J7..LF.-..."; // indexed by `0bUBLR`.

struct Tile
{
  char c;
  Tile*[4] neighs;
  Tile* pred; // used by `ham`.
  bool seen; // used by `stuck`.
}

fn char Tile.mask(&self, bool known_only = false)
{
  char m;
  foreach (d, n : self.neighs)
  {
    if (n && (!known_only || n.c != '.')) m |= (char)(1 << d);
  }
  return m;
}
fn int Tile.degree(&self) => self.mask().popcount();

fn bool can_link(char c, sz d)
{
  const String[4] TOUCH = { ".|JL", ".|7F", ".-J7", ".-LF" };
  return @ok(TOUCH[d].index_of_char(c));
}

fn void try_link(Tile* u, Tile* v, sz d)
{
  if (!can_link(u.c, d) || !can_link(v.c, d ^ 1)) return;
  u.neighs[d] = v;
  v.neighs[d ^ 1] = u;
}

fn void Tile.set(&self, char c)
{
  self.c = c;
  foreach (d, n : self.neighs)
  if (n && !can_link(c, d))
  {
    self.neighs[d] = null;
    n.neighs[d ^ 1] = null;
  }
}

struct Board
{
  sz m, n;
  Tile[] tiles;
}

fn Tile* Board.tile(&self, sz i, sz j) => &self.tiles[i * self.n + j];
fn void Board.free(&self) => free(self.tiles);

fn void? Board.read_from_stream(&self, InStream s)
{
  DString cs;
  defer cs.free();
  cs.read_from_stream(s)!;
  String[] rs = cs.str_view().tsplit("\n", skip_empty: true);

  self.m = rs.len;
  self.n = rs.len ? rs[0].len : 0;
  self.tiles = mem::new_array(Tile, self.m * self.n);
  foreach (i, r : rs)
  foreach (j, c : r)
  {
    Tile* t = self.tile(i, j);
    t.c = c;
    if (i > 0) try_link(t, self.tile(i - 1, j), UP);
    if (j > 0) try_link(t, self.tile(i, j - 1), LEFT);
  }
}

fn long total_time(Board* b)
{
  const String TRACES = "|-F7LJ";
  const long[*] TIMES = { 2, 3, 5, 7, 11, 13 };
  long s, k;
  for (int j = 0; j < b.n; ++j)
  {
    for (int i = 0; i < b.m; ++i)
    {
      Tile* t = b.tile(i, j);
      ++k;
      if (try r = TRACES.index_of_char(t.c)) s += TIMES[r] * k;
    }
    k -= b.m - 1000;
  }
  return s;
}

fn bool stuck(Tile* v, Tile* w, sz f, Tile*[] q)
{
  sz h, t;
  defer foreach (x : q[:t]) x.seen = false;

  // Visit all free tiles reachable from `v`.
  q[t++] = v;
  v.seen = true;
  while (h < t)
  {
    Tile* x = q[h++];
    int d;
    foreach (y : x.neighs)
    {
      if (!y || (y.pred && y != w)) continue;
      ++d;
      if (y == w || y.seen) continue;
      y.seen = true;
      q[t++] = y;
    }
    if (d < (x == v ? 1 : 2)) return true;
  }
  return t < f;
}

fn void ham(Board* b)
{
  sz l, d;
  Tile* s, u, v;
  foreach (&t : b.tiles)
  {
    if (t.c != '#') ++l;
    if (!s && t.degree() == 2) s = t;
  }
  foreach (x : s.neighs) if (x)
  {
    v = u;
    u = x;
  }
  s.pred = v;
  u.pred = s;

  // Find a path of length `l - 2` from `u` to `v`, avoiding `s`.
  Tile*[] q = mem::new_array(Tile*, l);
  defer free(q);
  while (u != v || l > 2)
  {
    Tile* w;
    for (; d < 4; ++d)
    {
      w = u.neighs[d];
      if (w && !w.pred) break;
    }
    if (d < 4)
    {
      w.pred = u;
      u = w;
      --l;
      d = w == v || stuck(v, w, l - 2, q) ? 4 : 0; // can't visit `v` yet.
    }
    else
    {
      // No valid successor found; backtrack.
      Tile* p = u.pred;
      u.pred = null;
      d = array::index_of(p.neighs, u)!! + 1;
      u = p;
      ++l;
    }
  }

  // Remove all edges not in the path.
  foreach (&t : b.tiles)
  {
    if (!t.pred) continue; // obstruction.
    foreach (dx, x : t.neighs)
    {
      if (x && x != t.pred && x.pred != t) t.neighs[dx] = null;
    }
    t.set(SHAPES[t.mask()]);
  }
}

fn void main()
{
  Board b;
  b.read_from_stream(io::stdin())!!;
  defer b.free();

  for (;;)
  {
    bool ch;
    foreach (&t : b.tiles)
    {
      if (t.c != '.') continue;
      char s = SHAPES[t.mask(true)]; // two adjacent traces.
      if (s == '.') s = SHAPES[t.mask()]; // two neighbors.
      if (s == '.') continue;
      t.set(s);
      ch = true;
    }
    if (!ch) break;
  }
  io::printn(total_time(&b));

  ham(&b);
  io::printn(total_time(&b));
}

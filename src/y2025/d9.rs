type Pos = (u64, u64);

/// An axis-aligned rectangle.
#[derive(Clone, Copy)]
struct Rect(Pos, Pos);

impl Rect {
  fn new((a_x, a_y): Pos, (b_x, b_y): Pos) -> Self {
    Self((a_x.min(b_x), a_y.min(b_y)), (a_x.max(b_x), a_y.max(b_y)))
  }

  fn area(self) -> u64 {
    let Self((a_x, a_y), (b_x, b_y)) = self;
    (b_x - a_x + 1) * (b_y - a_y + 1)
  }
}

fn tile_positions(input: &str) -> Vec<Pos> {
  input
    .lines()
    .map(|l| {
      let (x, y) = l.split_once(',').unwrap();
      (x.parse().unwrap(), y.parse().unwrap())
    })
    .collect()
}

fn rects(corners: &[Pos]) -> impl Iterator<Item = Rect> {
  let n = corners.len();
  (0..n - 1)
    .flat_map(move |i| (i + 1..n).map(move |j| (i, j)))
    .map(|(i, j)| Rect::new(corners[i], corners[j]))
}

pub fn part_one(input: &str) -> u64 {
  let red_tiles = tile_positions(input);
  rects(&red_tiles).map(Rect::area).max().unwrap()
}

/// A horizontal or vertical line segment.
#[derive(Clone, Copy)]
struct HVSegment(Pos, Pos);

type Interval = (u64, u64);

fn open_closed_intersect(o: Interval, c: Interval) -> bool {
  c.1.min(o.1 - 1) >= c.0.max(o.0 + 1)
}

impl HVSegment {
  fn new((p_x, p_y): Pos, (q_x, q_y): Pos) -> Self {
    if p_x == q_x {
      Self((p_x, p_y.min(q_y)), (p_x, p_y.max(q_y)))
    } else if p_y == q_y {
      Self((p_x.min(q_x), p_y), (p_x.max(q_x), p_y))
    } else {
      panic!("segment must be horizontal or vertical")
    }
  }

  fn intersects_interior(self, rect: Rect) -> bool {
    let Self((p_x, p_y), (q_x, q_y)) = self;
    let Rect((a_x, a_y), (b_x, b_y)) = rect;
    if p_x == q_x {
      (a_y < p_y) && (p_y < b_y) && open_closed_intersect((a_x, b_x), (p_x, q_x))
    } else {
      (a_x < p_x && p_x < b_x) && open_closed_intersect((a_y, b_y), (p_y, q_y))
    }
  }
}

fn wrapping_pair_windows<T: Copy>(xs: &[T]) -> impl Iterator<Item = [T; 2]> {
  let n = xs.len();
  xs.array_windows::<2>()
    .copied()
    .chain((n > 1).then(|| [xs[n - 1], xs[0]]))
}

pub fn part_two(input: &str) -> u64 {
  let red_tiles = tile_positions(input);
  rects(&red_tiles)
    .filter(|&rect| {
      // Assuming that no two red tiles are von Neumann neighbors, `rect` is
      // made out of red and green tiles if and only if its interior does not
      // overlap with any line segment between two red tiles.
      wrapping_pair_windows(&red_tiles)
        .map(|[a, b]| HVSegment::new(a, b))
        .all(|s| !s.intersects_interior(rect))
    })
    .map(Rect::area)
    .max()
    .unwrap()
}

#[test]
fn example() {
  let input = "7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";
  assert_eq!(part_one(input), 50);
  assert_eq!(part_two(input), 24);
}

#[test]
fn open_closed_intersections() {
  assert!(!open_closed_intersect((1, 3), (0, 1)));
  assert!(open_closed_intersect((1, 3), (1, 2)));
  assert!(open_closed_intersect((1, 3), (0, 2)));
  assert!(open_closed_intersect((1, 3), (2, 3)));
  assert!(open_closed_intersect((1, 3), (2, 4)));
  assert!(open_closed_intersect((1, 3), (2, 2)));
  assert!(!open_closed_intersect((1, 3), (3, 4)));
  assert!(!open_closed_intersect((1, 3), (4, 6)));
}

#[test]
fn segment_intersects_interior() {
  let rect = Rect::new((3, 4), (5, 7));
  for x in 3..=5 {
    let x_in_int = x == 4;
    assert_eq!(
      HVSegment::new((x, 2), (x, 5)).intersects_interior(rect),
      x_in_int
    );
    assert_eq!(
      HVSegment::new((x, 2), (x, 8)).intersects_interior(rect),
      x_in_int
    );
    assert_eq!(
      HVSegment::new((x, 5), (x, 9)).intersects_interior(rect),
      x_in_int
    );
    assert_eq!(
      HVSegment::new((x, 5), (x, 6)).intersects_interior(rect),
      x_in_int
    );
    assert!(!HVSegment::new((x, 1), (x, 4)).intersects_interior(rect));
    assert!(!HVSegment::new((x, 7), (x, 8)).intersects_interior(rect));
  }
  for y in 4..=7 {
    let y_in_int = 4 < y && y < 7;
    assert_eq!(
      HVSegment::new((2, y), (4, y)).intersects_interior(rect),
      y_in_int
    );
    assert_eq!(
      HVSegment::new((2, y), (6, y)).intersects_interior(rect),
      y_in_int
    );
    assert_eq!(
      HVSegment::new((4, y), (5, y)).intersects_interior(rect),
      y_in_int
    );
    assert_eq!(
      HVSegment::new((4, y), (6, y)).intersects_interior(rect),
      y_in_int
    );
    assert!(!HVSegment::new((1, y), (3, y)).intersects_interior(rect));
    assert!(!HVSegment::new((5, y), (6, y)).intersects_interior(rect));
  }
}

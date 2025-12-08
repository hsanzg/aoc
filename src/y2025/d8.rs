use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct DisjointSets {
  parent: Vec<usize>,
  size: Vec<usize>,
}

impl DisjointSets {
  pub fn new(n: usize) -> Self {
    Self {
      parent: (0..n).collect(),
      size: vec![1; n],
    }
  }

  pub fn root(&mut self, mut i: usize) -> usize {
    while let p_i = self.parent[i]
      && p_i != i
    {
      let gp_i = self.parent[p_i];
      self.parent[i] = gp_i;
      i = gp_i;
    }
    i
  }

  pub fn merge(&mut self, i: usize, j: usize) -> usize {
    let mut r_i = self.root(i);
    let mut r_j = self.root(j);
    if r_i == r_j {
      return r_i;
    }
    if self.size[r_i] < self.size[r_j] {
      std::mem::swap(&mut r_i, &mut r_j);
    }
    self.parent[r_j] = r_i;
    self.size[r_i] += self.size[r_j];
    r_i
  }

  pub fn roots(&self) -> impl Iterator<Item = usize> {
    self
      .parent
      .iter()
      .enumerate()
      .filter(|&(i, p_i)| *p_i == i)
      .map(|(i, _)| i)
  }
}

type Position = [u64; 3];

fn dist_sq(u: Position, v: Position) -> u64 {
  let [u_x, u_y, u_z] = u;
  let [v_x, v_y, v_z] = v;
  u_x.abs_diff(v_x).pow(2) + u_y.abs_diff(v_y).pow(2) + u_z.abs_diff(v_z).pow(2)
}

fn box_positions(input: &str) -> Vec<Position> {
  input
    .lines()
    .map(|l| {
      let mut it = l.splitn(3, ',');
      std::array::from_fn(|_| it.next().unwrap().parse().unwrap())
    })
    .collect()
}

fn two_combs(n: usize) -> impl Iterator<Item = (usize, usize)> {
  (0..n - 1).flat_map(move |i| (i + 1..n).map(move |j| (i, j)))
}

pub fn part_one(input: &str) -> usize {
  // Find the closest 1000 pairs of junction boxes.
  let positions = box_positions(input);
  let n = positions.len();
  let mut to_connect = BinaryHeap::new();
  for (u_ix, v_ix) in two_combs(n) {
    let dist = dist_sq(positions[u_ix], positions[v_ix]);
    let entry = (dist, u_ix, v_ix);
    if to_connect.len() < 1000 {
      to_connect.push(entry);
    } else if to_connect.peek().unwrap() > &entry {
      to_connect.pop();
      to_connect.push(entry);
    }
  }

  // Connect the found pairs.
  let mut circuits = DisjointSets::new(n);
  for (_, u_ix, v_ix) in to_connect {
    circuits.merge(u_ix, v_ix);
  }

  // Calculate the sizes of the three largest circuits.
  let mut circuit_sizes = circuits
    .roots()
    .map(|i| circuits.size[i])
    .collect::<Vec<_>>();
  circuit_sizes.select_nth_unstable_by_key(2, |&s| Reverse(s));
  circuit_sizes[0..=2].iter().product()
}

pub fn part_two(input: &str) -> u64 {
  let positions = box_positions(input);
  let n = positions.len();
  let mut pairs = Vec::with_capacity(n * (n - 1) / 2);
  for (u_ix, v_ix) in two_combs(n) {
    let dist = dist_sq(positions[u_ix], positions[v_ix]);
    pairs.push((u_ix, v_ix, dist));
  }
  pairs.sort_by_key(|&(_, _, d)| d);

  let mut circuits = DisjointSets::new(n);
  let (u_ix, v_ix, _) = pairs
    .into_iter()
    .find(|(u_ix, v_ix, _)| {
      let root = circuits.merge(*u_ix, *v_ix);
      circuits.size[root] == n
    })
    .unwrap();
  positions[u_ix][0] * positions[v_ix][0]
}

#[test]
fn example() {
  let input = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";
  // Replace `1000` by `10` in `part_one` before uncommenting the next line.
  // assert_eq!(part_one(input), 40);
  assert_eq!(part_two(input), 25272);
}

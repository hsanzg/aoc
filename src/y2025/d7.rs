use std::collections::{HashMap, HashSet};

type Manifold<'a> = &'a str;

fn parse(input: &str) -> (usize, Manifold<'_>) {
  let (first, manifold) = input.split_once('\n').unwrap();
  let start_loc = first.find('S').unwrap();
  (start_loc, manifold)
}

fn splitter_locs(line: &str) -> impl Iterator<Item = usize> {
  line
    .bytes()
    .enumerate()
    .filter(|(_, c)| *c == b'^')
    .map(|(ix, _)| ix)
}

pub fn part_one(input: &str) -> u32 {
  let (start_loc, manifold) = parse(input);
  let mut tachyons = HashSet::from([start_loc]);
  manifold.lines().fold(0, |mut splits, line| {
    for split_loc in splitter_locs(line) {
      if tachyons.contains(&split_loc) {
        tachyons.remove(&split_loc);
        tachyons.extend([split_loc - 1, split_loc + 1]);
        splits += 1;
      }
    }
    splits
  })
}

pub fn part_two(input: &str) -> u64 {
  let (start_loc, manifold) = parse(input);
  let mut tachyons = HashMap::from([(start_loc, 1)]);
  for line in manifold.lines() {
    for split_loc in splitter_locs(line) {
      if let Some(above_paths) = tachyons.remove(&split_loc) {
        *tachyons.entry(split_loc - 1).or_default() += above_paths;
        *tachyons.entry(split_loc + 1).or_default() += above_paths;
      }
    }
  }
  tachyons.values().sum()
}

#[test]
fn example() {
  let input = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
  assert_eq!(part_one(input), 21);
  assert_eq!(part_two(input), 40);
}

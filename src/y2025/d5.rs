use std::collections::BTreeSet;
use std::ops::Bound;

/// A closed interval with integer endpoints.
type Interval = (u64, u64);

/// A set of nonempty disjoint intervals.
struct IntervalSet(BTreeSet<Interval>);

impl IntervalSet {
  pub fn new() -> Self {
    Self(BTreeSet::new())
  }

  pub fn contains(&self, x: u64) -> bool {
    self
      .0
      .upper_bound(Bound::Included(&(x, u64::MAX)))
      .peek_prev()
      .is_some_and(|int| x <= int.1)
  }

  pub fn insert(&mut self, mut new: Interval) {
    // Visit each existing interval $[a,b]$ that intersects `new`,
    // and merge them into one if either one is entirely contained
    // in the other.
    let mut cursor = self.0.lower_bound_mut(Bound::Excluded(&new));
    while let Some(&ex) = cursor.next()
      && ex.0 <= new.1
    {
      cursor.remove_prev().unwrap();
      new = (new.0, ex.1.max(new.1));
    }
    let mut cursor = self.0.upper_bound_mut(Bound::Included(&new));
    if let Some(&ex) = cursor.peek_prev()
      && ex.1 >= new.0
    {
      cursor.remove_prev();
      new = (ex.0, ex.1.max(new.1));
    }
    cursor.insert_before(new).unwrap();
  }

  pub fn iter(&self) -> impl Iterator<Item = Interval> {
    self.0.iter().copied()
  }
}

impl FromIterator<Interval> for IntervalSet {
  fn from_iter<T: IntoIterator<Item = Interval>>(iter: T) -> Self {
    let mut set = Self::new();
    for interval in iter {
      set.insert(interval);
    }
    set
  }
}

#[test]
fn interval_set() {
  fn assert_items_eq(set: &IntervalSet, intervals: &[Interval]) {
    assert_eq!(set.iter().collect::<Vec<_>>(), intervals);
  };
  let mut set = IntervalSet::new();
  assert_items_eq(&set, &[]);
  set.insert((0, 5));
  assert_items_eq(&set, &[(0, 5)]);
  assert!(set.contains(0));
  assert!(set.contains(1));
  assert!(set.contains(4));
  assert!(set.contains(5));
  assert!(!set.contains(6));
  set.insert((8, 9));
  assert_items_eq(&set, &[(0, 5), (8, 9)]);
  assert!(set.contains(5));
  assert!(set.contains(8));
  assert!(set.contains(9));
  assert!(!set.contains(7));
  assert!(!set.contains(10));
  set.insert((4, 6));
  assert_items_eq(&set, &[(0, 6), (8, 9)]);
  set.insert((6, 7));
  assert_items_eq(&set, &[(0, 7), (8, 9)]);
  set.insert((2, 10));
  assert_items_eq(&set, &[(0, 10)]);
  set.insert((0, 12));
  assert_items_eq(&set, &[(0, 12)]);
  set.insert((1, 3));
  assert_items_eq(&set, &[(0, 12)]);
  set.insert((13, 14));
  set.insert((15, 16));
  set.insert((1, 16));
  assert_items_eq(&set, &[(0, 16)]);

  let mut set = IntervalSet::new();
  set.insert((3, 5));
  set.insert((10, 14));
  assert_items_eq(&set, &[(3, 5), (10, 14)]);
  set.insert((16, 20));
  assert_items_eq(&set, &[(3, 5), (10, 14), (16, 20)]);
  set.insert((12, 18));
  assert_items_eq(&set, &[(3, 5), (10, 20)]);
  for elem in [5, 11, 17] {
    assert!(set.contains(elem));
  }
  for not_elem in [1, 8, 32] {
    assert!(!set.contains(not_elem));
  }

  let mut set = IntervalSet::new();
  set.insert((2, 2));
  set.insert((1, 2));
  assert_items_eq(&set, &[(1, 2)]);
}

fn parse_fresh(input: &str) -> (IntervalSet, &str) {
  let (fresh, avail) = input.split_once("\n\n").unwrap();
  let fresh = fresh
    .lines()
    .map(|l| {
      let (first, last) = l.split_once('-').unwrap();
      (first.parse().unwrap(), last.parse().unwrap())
    })
    .collect();
  (fresh, avail)
}

pub fn part_one(input: &str) -> usize {
  let (fresh, avail) = parse_fresh(input);
  avail
    .lines()
    .map(|id| id.parse().unwrap())
    .filter(|&id| fresh.contains(id))
    .count()
}

pub fn part_two(input: &str) -> u64 {
  parse_fresh(input).0.iter().map(|(a, b)| b - a + 1).sum()
}

#[test]
fn example() {
  let input = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";
  assert_eq!(part_one(input), 3);
  assert_eq!(part_two(input), 14);
}

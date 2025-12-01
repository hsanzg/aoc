use crate::utils::parse_lines;
use std::collections::HashSet;

pub fn part_one(input: &str) -> i32 {
  parse_lines::<i32>(input).sum::<_>()
}

pub fn part_two(input: &str) -> i32 {
  let deltas = parse_lines::<i32>(input).collect::<Vec<_>>();
  let mut freq = 0;
  let mut seen = HashSet::new();
  loop {
    for delta in &deltas {
      if !seen.insert(freq) {
        return freq;
      }
      freq += delta;
    }
  }
}

#[test]
fn example() {
  let input = "+1\n-2\n+3\n+1";
  assert_eq!(part_one(input), 3);
  assert_eq!(part_two(input), 2);
}

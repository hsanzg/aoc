use crate::utils::parse_lines;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::convert::identity;

fn top_freq_ids_prod<K: Ord>(input: &str, key: impl Fn(u32) -> K) -> u64 {
  const K: usize = 3;

  let mut freqs = HashMap::new();
  for id in parse_lines::<u64>(input) {
    *freqs.entry(id).or_default() += 1;
  }
  let mut freqs = freqs.into_iter().collect::<Vec<_>>();
  freqs.select_nth_unstable_by_key(K - 1, |&(_, n)| key(n));
  freqs[..K].iter().map(|(id, _)| id).product()
}

pub fn part_one(input: &str) -> u64 {
  top_freq_ids_prod(input, Reverse) // most frequent.
}

pub fn part_two(input: &str) -> u64 {
  top_freq_ids_prod(input, identity) // least frequent.
}

#[test]
fn example() {
  let input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
  assert_eq!(part_one(input), 186276);
  assert_eq!(part_two(input), 193050);
}

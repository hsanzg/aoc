use std::collections::HashMap;

pub fn part_one(input: &str) -> u32 {
  let (mut twos, mut threes) = (0, 0);
  for id in input.lines() {
    let mut freqs = HashMap::new();
    for ch in id.chars() {
      *freqs.entry(ch).or_insert(0) += 1;
    }
    twos += freqs.values().any(|&f| f == 2) as u32;
    threes += freqs.values().any(|&f| f == 3) as u32;
  }
  twos * threes
}

pub fn part_two(input: &str) -> Option<String> {
  let mut ids = input.lines().collect::<Vec<_>>();
  ids.sort();
  // Invariant: all box IDs have the same length.
  for ign_ix in 0..ids[0].len() {
    // Check if there are two duplicates after ignoring their `ign_ix`th character.
    for pair in ids.windows(2) {
      let (a, b) = (pair[0], pair[1]);
      if a[..ign_ix] == b[..ign_ix] && a[ign_ix + 1..] == b[ign_ix + 1..] {
        let mut common = a.to_string();
        common.remove(ign_ix);
        return Some(common);
      }
    }
  }
  None
}

#[test]
fn first_example() {
  let input = [
    "abcdef", "bababc", "abbcde", "abcccd", "aabcdd", "abcdee", "ababab",
  ]
  .join("\n");
  assert_eq!(part_one(&input), 12);
}

#[test]
fn second_example() {
  let input = [
    "abcde", "fghij", "klmno", "pqrst", "fguij", "axcye", "wvxyz",
  ]
  .join("\n");
  assert_eq!(part_two(&input), Some("fgij".to_string()));
}

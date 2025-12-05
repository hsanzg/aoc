pub fn part_one(input: &str) -> u64 {
  fn jolts(a: u8, b: u8) -> u64 {
    (a - b'0') as u64 * 10 + (b - b'0') as u64
  }

  input
    .lines()
    .map(str::as_bytes)
    .map(|bank| {
      let (first_digit_ix, &first_digit) = bank[..bank.len() - 1]
        .iter()
        .enumerate()
        // `max_by_key` gives the last occurrence of the maximum; we want the first.
        .min_by_key(|(_, b)| b'9' - *b)
        .unwrap();
      let second_digit = *bank[(first_digit_ix + 1)..].iter().max().unwrap();
      jolts(first_digit, second_digit)
    })
    .sum()
}

pub fn part_two(input: &str) -> u64 {
  input
    .lines()
    .map(str::as_bytes)
    .map(|bank| {
      let mut prev_ix = None;
      (0..12).fold(0, |jolts, i| {
        // The $i$th digit of the jolt number for this bank lies between indices
        // `prev_ix + 1` and `bank.len() - (12 - i)`, inclusive.
        let beg = prev_ix.map(|i| i + 1).unwrap_or(0);
        let (ix, &digit) = bank[beg..=bank.len() - 12 + i]
          .iter()
          .enumerate()
          .min_by_key(|(_, b)| b'9' - *b)
          .unwrap();
        prev_ix = Some(beg + ix);
        10 * jolts + (digit - b'0') as u64
      })
    })
    .sum()
}

#[test]
fn example() {
  let input = "987654321111111
811111111111119
234234234234278
818181911112111";
  assert_eq!(part_one(input), 357);
  assert_eq!(part_two(input), 3121910778619);
}

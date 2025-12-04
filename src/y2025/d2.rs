type Digit = u8;

fn as_digits(dec_num: &str) -> Vec<Digit> {
  dec_num
    .chars()
    .rev()
    .map(|c| c.to_digit(10).unwrap() as Digit)
    .collect()
}

fn to_int(dec_digits: &[Digit]) -> u64 {
  dec_digits
    .iter()
    .rev()
    .fold(0, |acc, &d| acc * 10 + d as u64)
}

fn incr(num: &mut Vec<Digit>) {
  for i in 0..num.len() {
    let digit = &mut num[i];
    if *digit == 9 {
      *digit = 0;
      if i == num.len() - 1 {
        num.push(1);
      }
    } else {
      *digit += 1;
      return;
    }
  }
}

fn invalid_sum(input: &str, is_valid: impl Fn(&[Digit]) -> bool) -> u64 {
  // We assume that the ID ranges do not overlap.
  let ranges = input.split(',').map(|r| {
    let (begin, last) = r.split_once('-').unwrap();
    let mut end = as_digits(last);
    incr(&mut end);
    (as_digits(begin), end)
  });
  let mut invalid_sum = 0;
  for (mut curr, end) in ranges {
    while curr != end {
      if !is_valid(&curr) {
        invalid_sum += to_int(&curr);
      }
      incr(&mut curr);
    }
  }
  invalid_sum
}

pub fn part_one(input: &str) -> u64 {
  invalid_sum(input, |num| {
    // Can `num` be split into two equal parts?
    num.len() % 2 != 0 || {
      let mid = num.len() / 2;
      num[..mid].iter().zip(&num[mid..]).any(|(a, b)| a != b)
    }
  })
}

pub fn part_two(input: &str) -> u64 {
  invalid_sum(input, |num| {
    // Can `num` be split into equal parts of length $\ge2$?
    let mid = num.len() / 2;
    for part_len in (1..=mid).filter(|l| num.len() % l == 0) {
      let (head, tail) = num.split_at(part_len);
      if (0..part_len)
        .map(|i| tail.iter().skip(i).step_by(part_len).all(|&d| d == head[i]))
        .all(|b| b)
      {
        return false;
      }
    }
    true
  })
}

#[test]
fn example() {
  let input = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,\
1698522-1698528,446443-446449,38593856-38593862,565653-565659,\
824824821-824824827,2121212118-2121212124";
  assert_eq!(part_one(input), 1227775554);
  assert_eq!(part_two(input), 4174379265);
}

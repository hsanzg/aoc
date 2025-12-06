use std::ops::{Add, Index, Mul};

fn rsplit_once_terminator(str: &str, delim: char) -> Option<(&str, &str)> {
  let mut iter = str.rsplit_terminator(delim);
  let suffix = iter.next()?;
  Some((iter.remainder()?, suffix))
}

struct StrMatrix<'a> {
  num_rows: usize,
  num_cols: usize,
  entries: Vec<&'a str>, // in row-major order.
}

impl<'a> StrMatrix<'a> {
  pub fn read(input: &'a str, col_starts: &[usize]) -> Self {
    let mut entries = Vec::new();
    for line in input.lines() {
      let init = col_starts
        .array_windows::<2>()
        .map(|&[beg, end]| &line[beg..end - 1]);
      let last = col_starts.last().map(|&beg| &line[beg..]);
      entries.extend(init.chain(last));
    }
    let num_cols = col_starts.len();
    Self {
      num_rows: entries.len() / num_cols,
      num_cols,
      entries,
    }
  }

  pub fn col_len(&self, col_ix: usize) -> usize {
    // All the entries in a column have the same length.
    self.entries[col_ix].len()
  }
}

impl Index<(usize, usize)> for StrMatrix<'_> {
  type Output = str;

  fn index(&self, ix: (usize, usize)) -> &Self::Output {
    let ix = ix.0 * self.num_cols + ix.1;
    self.entries.index(ix)
  }
}

type Op = fn(u64, u64) -> u64;

fn read_problems(input: &'_ str) -> (StrMatrix<'_>, Vec<Op>) {
  let (nums, ops) = rsplit_once_terminator(input, '\n').unwrap();
  let (col_starts, ops) = ops
    .bytes()
    .enumerate()
    .filter(|(_, b)| *b != b' ')
    .map(|(ix, op)| {
      (
        ix,
        match op {
          b'+' => u64::add,
          b'*' => u64::mul,
          _ => panic!("unknown op: {op:x}"),
        },
      )
    })
    .unzip::<_, _, Vec<_>, _>();
  let nums = StrMatrix::read(nums, &col_starts);
  (nums, ops)
}

pub fn part_one(input: &str) -> u64 {
  let (nums, ops) = read_problems(input);
  ops
    .into_iter()
    .enumerate()
    .map(|(pr_ix, op)| {
      (0..nums.num_rows)
        .map(|op_ix| &nums[(op_ix, pr_ix)])
        .map(|op| op.trim_ascii().parse().unwrap())
        .reduce(op)
        .unwrap()
    })
    .sum()
}

pub fn part_two(input: &str) -> u64 {
  let (mat, ops) = read_problems(input);
  ops
    .into_iter()
    .enumerate()
    .map(|(pr_ix, op)| {
      (0..mat.col_len(pr_ix))
        .map(|op_ix| {
          (0..mat.num_rows)
            .map(|digit_pos| mat[(digit_pos, pr_ix)].as_bytes()[op_ix])
            .filter(|&d| b'0' <= d && d <= b'9')
            .map(|d| d - b'0')
            .fold(0, |num, d| num * 10 + d as u64)
        })
        .reduce(op)
        .unwrap()
    })
    .sum()
}

#[test]
fn example() {
  // https://youtrack.jetbrains.com/projects/RUST/issues/RUST-5368.
  let input = "123 328  51 64\x20
 45 64  387 23\x20
  6 98  215 314
*   +   *   +  ";
  assert_eq!(part_one(input), 4277556);
  assert_eq!(part_two(input), 3263827);
}

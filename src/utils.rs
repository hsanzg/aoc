use std::fmt::Debug;
use std::str::FromStr;

pub fn parse_lines<T>(input: &str) -> impl Iterator<Item = T>
where
  T: FromStr,
  T::Err: Debug,
{
  input.lines().map(|l| l.parse::<T>().unwrap())
}

macro_rules! str_sol {
  ($orig:path) => {{
    fn sol_as_str(input: &str) -> String {
      format!("{:?}", $orig(input))
    }
    sol_as_str
  }};
  ($part_one:path, $part_two:path) => {
    (str_sol!($part_one), str_sol!($part_two))
  };
}

pub(crate) use str_sol;

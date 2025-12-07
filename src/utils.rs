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
    (
      crate::utils::str_sol!($part_one),
      crate::utils::str_sol!($part_two),
    )
  };
}

macro_rules! days {
  ($($mod:ident $day:literal),+) => {
    $(mod $mod;)*

    pub fn get(day: u8) -> Option<crate::Solution> {
      Some(match day {
        $($day => crate::utils::str_sol!($mod::part_one, $mod::part_two),)*
        _ => return None,
      })
    }
  };
}

pub(crate) use {days, str_sol};

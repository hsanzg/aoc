use crate::Solution;
use crate::utils::str_sol;

mod d1;

pub fn get(day: u8) -> Option<Solution> {
  Some(match day {
    1 => str_sol!(d1::part_one, d1::part_two),
    _ => return None,
  })
}

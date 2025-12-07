use crate::Solution;
use crate::utils::str_sol;

mod d1;
mod d2;
mod d3;
mod d4;
mod d5;
mod d6;
mod d7;

pub fn get(day: u8) -> Option<Solution> {
  Some(match day {
    1 => str_sol!(d1::part_one, d1::part_two),
    2 => str_sol!(d2::part_one, d2::part_two),
    3 => str_sol!(d3::part_one, d3::part_two),
    4 => str_sol!(d4::part_one, d4::part_two),
    5 => str_sol!(d5::part_one, d5::part_two),
    6 => str_sol!(d6::part_one, d6::part_two),
    7 => str_sol!(d7::part_one, d7::part_two),
    _ => return None,
  })
}

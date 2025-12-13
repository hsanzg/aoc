#![feature(btree_cursors)]
#![feature(array_windows)]
#![feature(str_split_remainder)]
#![feature(file_buffered)]

use clap::Parser;

pub(crate) mod utils;
mod y2018;
mod y2025;

type Part = fn(&str) -> String;
type Solution = (Part, Part);

#[derive(Parser)]
struct Args {
  year: u16,
  day: u8,
  part: Option<u8>,
}

fn main() -> std::io::Result<()> {
  let Args { year, day, part } = Args::parse();

  let input_path = format!("inputs/{year}/{day}.txt");
  let input = std::fs::read_to_string(&input_path)?;

  let solution = match year {
    2018 => y2018::get(day),
    2025 => y2025::get(day),
    _ => None,
  };

  if let Some((part_one, part_two)) = solution {
    if matches!(part, None | Some(1)) {
      println!("solution to part 1: {}", part_one(&input));
    }
    if matches!(part, None | Some(2)) {
      println!("solution to part 2: {}", part_two(&input));
    }
  } else {
    eprintln!("no solution for day {day} on year {year}");
  }
  Ok(())
}

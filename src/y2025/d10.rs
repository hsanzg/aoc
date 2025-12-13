use lpsolve::{Problem, Verbosity};
use regex::Regex;
use std::collections::{HashSet, VecDeque};
use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::str::FromStr;
use std::sync::LazyLock;

fn first_capture<'h>(re: &Regex, haystack: &'h str) -> &'h str {
  re.captures(haystack).unwrap().get(1).unwrap().as_str()
}

fn parse_nums<T>(list: &str) -> Vec<T>
where
  T: FromStr,
  T::Err: Debug,
{
  list.split(',').map(|n| n.parse().unwrap()).collect()
}

type Lights = u16;
type Button = Vec<u8>;
type Joltage = u16;

struct Machine {
  lights: Lights,
  buttons: Vec<Button>,
  joltages: Vec<Joltage>,
}

impl Machine {
  fn parse(desc: &str) -> Self {
    static LIGHTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[([\.#]+)]").unwrap());
    static BUTTON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\(([\d,]+)\)").unwrap());
    static JOLTAGES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{([\d,]+)}$").unwrap());

    Self {
      lights: first_capture(&LIGHTS, desc)
        .bytes()
        .map(|l| l == b'#')
        .enumerate()
        .fold(0, |ls, (ix, l)| ls | ((l as Lights) << ix)),
      buttons: BUTTON
        .captures_iter(desc)
        .map(|cap| parse_nums(&cap[1]))
        .collect(),
      joltages: parse_nums(first_capture(&JOLTAGES, desc)),
    }
  }
}

pub fn part_one(input: &str) -> u32 {
  fn lights_mask(button: &Button) -> Lights {
    button.iter().fold(0, |mask, &ix| mask | (1 << ix))
  }

  #[derive(Clone, Copy, Default, Eq)]
  struct State {
    lights: Lights,
    steps: u8,
    last_pressed: u8,
  }

  impl State {
    fn successors(&self, button_masks: &[Lights]) -> impl Iterator<Item = Self> {
      // Any button in a solution of minimum cost is pressed at most once,
      // because a second press would undo the effects of the first press.
      // Exploit commutativity by insisting that buttons are pressed in
      // increasing order of their indices.
      button_masks
        .iter()
        .enumerate()
        .skip(self.last_pressed as usize)
        .map(|(ix, button_mask)| Self {
          lights: self.lights ^ button_mask,
          steps: self.steps + 1,
          last_pressed: ix as u8,
        })
    }
  }

  impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
      self.lights == other.lights
    }
  }

  impl Hash for State {
    fn hash<H: Hasher>(&self, state: &mut H) {
      self.lights.hash(state);
    }
  }

  fn min_presses(machine: Machine) -> u8 {
    let button_masks: Vec<_> = machine.buttons.iter().map(lights_mask).collect();
    // Perform a breadth-first search.
    let mut to_visit = VecDeque::from([State::default()]);
    let mut seen = HashSet::new();
    loop {
      let state = to_visit.pop_front().unwrap();
      if state.lights == machine.lights {
        return state.steps;
      }
      seen.insert(state);
      to_visit.extend(
        state
          .successors(&button_masks)
          .filter(|succ| !seen.contains(succ)),
      );
    }
  }

  input
    .lines()
    .map(Machine::parse)
    .map(|m| min_presses(m) as u32)
    .sum()
}

pub fn part_two(input: &str) -> u32 {
  fn min_presses(machine: Machine) -> u32 {
    // Formulate an ILP problem with one decision variable for each button.
    // The objective is to minimize the sum of these variables, that is,
    // the total number of button presses.
    let n = machine.buttons.len();
    let problem = Problem::builder()
      .cols(n as i32)
      .non_negative_integers()
      .min(&vec![1.0; n]);
    let problem = machine
      .joltages
      .into_iter()
      .enumerate()
      .fold(problem, |pr, (j, joltage)| {
        let coeffs: Vec<_> = machine
          .buttons
          .iter()
          .map(|btn| btn.contains(&(j as u8)) as u8 as f64)
          .collect();
        pr.eq(&coeffs, joltage as f64)
      });

    problem
      .verbosity(Verbosity::Important)
      .solve()
      .unwrap()
      .objective_value()
      .round() as u32
  }

  input.lines().map(Machine::parse).map(min_presses).sum()
}

#[test]
fn example() {
  let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
  assert_eq!(part_one(input), 7);
  assert_eq!(part_two(input), 33);
}

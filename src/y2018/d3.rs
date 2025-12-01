use regex::Regex;
use std::sync::LazyLock;

#[derive(Eq, PartialEq)]
struct Claim {
  id: u32,
  x: u32,
  y: u32,
  w: u32,
  h: u32,
}

impl Claim {
  fn parse(line: &str) -> Self {
    static RE: LazyLock<Regex> =
      LazyLock::new(|| Regex::new(r"#(\d+) @ (\d+),(\d+): (\d+)x(\d+)").unwrap());
    let caps = RE.captures(line).unwrap();
    Self {
      id: caps[1].parse().unwrap(),
      x: caps[2].parse().unwrap(),
      y: caps[3].parse().unwrap(),
      w: caps[4].parse().unwrap(),
      h: caps[5].parse().unwrap(),
    }
  }

  fn overlaps_with(&self, other: &Claim) -> bool {
    /// Checks whether two half-open intervals intersect.
    fn int_overlap(a_start: u32, a_end: u32, b_start: u32, b_end: u32) -> bool {
      if a_start <= b_start {
        b_start < a_end
      } else {
        a_start < b_end
      }
    }
    int_overlap(self.x, self.x + self.w, other.x, other.x + other.w)
      && int_overlap(self.y, self.y + self.h, other.y, other.y + other.h)
  }
}

pub fn part_one(input: &str) -> usize {
  let claims = input.lines().map(Claim::parse).collect::<Vec<_>>();
  let (f_w, f_h) = claims.iter().fold((0, 0), |(f_w, f_h), claim| {
    let (end_x, end_y) = (claim.x + claim.w, claim.y + claim.h);
    (f_w.max(end_x), f_h.max(end_y))
  });
  let mut fabric = vec![0u32; (f_w * f_h) as usize];
  for claim in &claims {
    for x in claim.x..claim.x + claim.w {
      for y in claim.y..claim.y + claim.h {
        let ix = x * f_h + y;
        fabric[ix as usize] += 1;
      }
    }
  }
  fabric.iter().filter(|&x| *x > 1).count()
}

pub fn part_two(input: &str) -> Option<u32> {
  let claims = input.lines().map(Claim::parse).collect::<Vec<_>>();
  claims
    .iter()
    .find(|&claim| {
      claims
        .iter()
        .all(|other| claim == other || !claim.overlaps_with(other))
    })
    .map(|c| c.id)
}

#[test]
fn example() {
  let input = "#1 @ 1,3: 4x4
#2 @ 3,1: 4x4
#3 @ 5,5: 2x2";
  assert_eq!(part_one(input), 4);
  assert_eq!(part_two(input), Some(3));
}

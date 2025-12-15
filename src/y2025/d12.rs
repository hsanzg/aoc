#[derive(Clone, Copy)]
struct Present {
  shape: u16,
  height: u8,
  width: u8,
}

impl Present {
  fn parse(shape: &str) -> Self {
    let height = shape.bytes().filter(|&b| b == b'\n').count() as u8 + 1;
    let width = shape.bytes().rev().position(|b| b == b'\n').unwrap() as u8;
    assert!(height * width <= 16);
    let shape = shape
      .bytes()
      .filter(|&b| b != b'\n')
      .map(|b| b == b'#')
      .enumerate()
      .fold(0, |shape, (ix, occup)| shape | (occup as u16) << ix);
    Self {
      shape,
      height,
      width,
    }
  }

  fn cell(self, ix: u8) -> bool {
    self.shape >> ix & 1 != 0
  }

  fn cell_at(self, i: u8, j: u8) -> bool {
    self.cell(self.width * i + j)
  }

  fn occupied_cells(self) -> u8 {
    self.shape.count_ones() as u8
  }

  /// Applies a clockwise rotation by 90 degrees.
  fn rotate(&self) -> Self {
    let mut shape = 0;
    for i in 0..self.height {
      for j in 0..self.width {
        let src = self.width * i + j;
        let dst = self.height * j + (self.height - 1 - i);
        shape |= (self.cell(src) as u16) << dst;
      }
    }
    Self {
      shape,
      height: self.width,
      width: self.height,
    }
  }

  /// Applies a horizontal flip.
  fn flip(&self) -> Self {
    let mut shape = 0;
    for i in 0..self.height {
      for j in 0..self.width {
        let src = self.width * i + j;
        let dst = self.width * i + (self.width - 1 - j);
        shape |= (self.cell(src) as u16) << dst;
      }
    }
    Self {
      shape,
      height: self.height,
      width: self.width,
    }
  }

  /// Enumerates all dihedral transforms of the present.
  fn transforms(mut self) -> [Self; 8] {
    let mut ts = [self; 8];
    for i in 0..4 {
      ts[i] = self;
      ts[i + 4] = self.flip();
      self = self.rotate();
    }
    ts
  }
}

type Transforms = [Present; 8];
type Pos = (u8, u8);

struct Region {
  width: u8,
  rows: Vec<u64>,
  reqs: Vec<u8>,
  empty: bool,
}

impl Region {
  fn parse(line: &str) -> Self {
    let (dims, reqs) = line.split_once(": ").unwrap();
    let (width, height) = dims.split_once('x').unwrap();
    let width = width.parse().unwrap();
    let height = height.parse().unwrap();
    assert!(width <= 64 && height <= 64);
    Self {
      width,
      rows: vec![0; height],
      reqs: reqs.split(' ').flat_map(|ix| ix.parse()).collect(),
      empty: true,
    }
  }

  fn height(&self) -> u8 {
    self.rows.len() as u8
  }

  fn area(&self) -> u32 {
    self.height() as u32 * self.width as u32
  }

  fn try_place(&mut self, pr: Present, pos: Pos) -> bool {
    for p_i in 0..pr.height {
      let r_i = pos.0 + p_i;
      let row = &mut self.rows[r_i as usize];
      for p_j in 0..pr.width {
        if !pr.cell_at(p_i, p_j) {
          continue;
        }
        let r_j = pos.1 + p_j;
        if *row & (1 << r_j) == 0 {
          // Position `r_i, r_j` is free; mark it as occupied.
          *row |= 1 << r_j;
        } else {
          // Another present overlaps with `pr`; undo the partial placement.
          for u_j in 0..p_j {
            if pr.cell_at(p_i, u_j) {
              *row &= !(1 << (pos.1 + u_j))
            }
          }
          for u_i in 0..p_i {
            let r_i = pos.0 + u_i;
            let row = &mut self.rows[r_i as usize];
            for u_j in 0..pr.width {
              if pr.cell_at(u_i, u_j) {
                *row &= !(1 << (pos.1 + u_j));
              }
            }
          }
          return false;
        }
      }
    }
    true
  }

  fn unplace(&mut self, pr: Present, pos: Pos) {
    for p_i in 0..pr.height {
      let r_i = pos.0 + p_i;
      let row = &mut self.rows[r_i as usize];
      for p_j in 0..pr.width {
        if pr.cell_at(p_i, p_j) {
          let r_j = pos.1 + p_j;
          *row &= !(1 << r_j);
        }
      }
    }
  }

  fn try_place_all(&mut self, options: &[Transforms], mut last_req_ix: usize) -> bool {
    // Simple backtracking is good enough for the puzzle inputs.
    while self.reqs[last_req_ix] == 0 {
      last_req_ix += 1;
      if last_req_ix == self.reqs.len() {
        return true; // No more presents to place.
      }
    }
    self.reqs[last_req_ix] -= 1;

    let present_opts = &options[last_req_ix];
    let present_opts = if self.empty {
      // Remove symmetry by forcing the first present to appear
      // in its original orientation.
      self.empty = false;
      &present_opts[0..1]
    } else {
      present_opts
    };

    for &opt in present_opts {
      for i in 0..=self.height() - opt.height {
        for j in 0..=self.width - opt.width {
          if !self.try_place(opt, (i, j)) {
            continue; // Try a different position.
          }
          if self.try_place_all(options, last_req_ix) {
            return true; // Found a solution.
          }
          self.unplace(opt, (i, j));
        }
      }
    }
    self.reqs[last_req_ix] += 1;
    false
  }
}

pub fn part_one(input: &str) -> usize {
  let presents = input
    .split("\n\n")
    .take_while(|ls| ls.contains(":\n"))
    .map(|ls| ls.split_once('\n').unwrap().1)
    .map(Present::parse)
    .collect::<Vec<_>>();
  let present_transforms = presents
    .iter()
    .copied()
    .map(Present::transforms)
    .collect::<Vec<_>>();

  let regions = input
    .lines()
    .rev()
    .take_while(|l| !l.is_empty())
    .map(Region::parse);

  regions
    .filter(|r| {
      let need_cells: u32 = r
        .reqs
        .iter()
        .zip(&presents)
        .map(|(&count, present)| count as u32 * present.occupied_cells() as u32)
        .sum();
      need_cells <= r.area()
    })
    .map(|mut r| r.try_place_all(&present_transforms, 0))
    .filter(|&fit| fit)
    .count()
}

pub fn part_two(_input: &str) {}

#[test]
fn example() {
  let input = "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2";
  assert_eq!(part_one(input), 2);
}

#[test]
fn present_transforms() {
  let p = Present::parse("#...\n....\n....");
  assert_eq!(p.shape, 0b000000000001);
  assert_eq!((p.height, p.width), (3, 4));
  let p = p.rotate();
  assert_eq!(p.shape, 0b000000000100);
  assert_eq!((p.height, p.width), (4, 3));
  let p = p.rotate();
  assert_eq!(p.shape, 0b100000000000);
  assert_eq!((p.height, p.width), (3, 4));
  let p = p.rotate();
  assert_eq!(p.shape, 0b001000000000);
  assert_eq!((p.height, p.width), (4, 3));

  let p = p.rotate().flip();
  assert_eq!(p.shape, 0b000000001000);
  assert_eq!((p.height, p.width), (3, 4));
  let p = p.rotate();
  assert_eq!(p.shape, 0b100000000000);
  assert_eq!((p.height, p.width), (4, 3));
  let p = p.rotate();
  assert_eq!(p.shape, 0b000100000000);
  assert_eq!((p.height, p.width), (3, 4));
  let p = p.flip();
  assert_eq!(p.shape, 0b100000000000);
  assert_eq!((p.height, p.width), (3, 4));
}

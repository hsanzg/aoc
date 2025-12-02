fn rotations(input: &str) -> impl Iterator<Item = i32> {
  input.lines().map(|l| {
    let mut chs = l.chars();
    let dir = chs.next().unwrap();
    let dist: i32 = chs.as_str().parse().unwrap();
    if dir == 'R' { dist } else { -dist }
  })
}

pub fn part_one(input: &str) -> u32 {
  let mut at_zero = 0;
  rotations(input).fold(50, |pos, rot| {
    let new_pos = (pos + rot) % 100;
    at_zero += (new_pos == 0) as u32;
    new_pos
  });
  at_zero
}

pub fn part_two(input: &str) -> u32 {
  let mut through_zero = 0;
  rotations(input).fold(50, |pos, rot| {
    // Find the number of multiples of 100 between `pos` and `pos + rot`,
    // not counting `pos` itself, and assuming that `rot` is nonzero.
    let new_pos = (pos + rot).rem_euclid(100);
    through_zero += rot.unsigned_abs() / 100;
    if pos != 0 && (new_pos == 0 || (rot > 0) == (pos > new_pos)) {
      through_zero += 1;
    }
    new_pos
  });
  through_zero
}

#[test]
fn example() {
  let input = "L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";
  assert_eq!(part_one(input), 3);
  assert_eq!(part_two(input), 6);
}

fn cartesian_product<I, J>(a: I, b: J) -> impl Iterator<Item = (I::Item, J::Item)>
where
  I: Iterator,
  I::Item: Clone,
  J: Iterator + Clone,
{
  a.flat_map(move |x| b.clone().into_iter().map(move |y| (x.clone(), y)))
}

type Diagram = Vec<Vec<bool>>;

fn parse_diagram(input: &str) -> Diagram {
  input
    .lines()
    .map(|l| l.bytes().map(|c| c == b'@').collect())
    .collect()
}

fn remove_accessible(diagram: &mut Diagram) -> usize {
  let width = diagram[0].len();
  let height = diagram.len();
  let neighbors = |i: usize, j: usize| {
    cartesian_product(-1..=1, -1..=1)
      .filter(|&(di, dj)| di != 0 || dj != 0)
      .filter_map(move |(di, dj)| {
        i.checked_add_signed(di)
          .filter(|&n_i| n_i < height)
          .and_then(|n_i| {
            j.checked_add_signed(dj)
              .filter(|&n_j| n_j < width)
              .map(|n_j| (n_i, n_j))
          })
      })
  };
  let to_remove = cartesian_product(0..height, 0..width)
    .filter(|&(i, j)| diagram[i][j])
    .filter(|&(i, j)| {
      neighbors(i, j)
        .map(|(n_i, n_j)| diagram[n_i][n_j])
        .filter(|r| *r)
        .count()
        < 4
    })
    .collect::<Vec<_>>();
  for &(i, j) in &to_remove {
    diagram[i][j] = false;
  }
  to_remove.len()
}

pub fn part_one(input: &str) -> usize {
  remove_accessible(&mut parse_diagram(input))
}

pub fn part_two(input: &str) -> usize {
  let mut diagram = parse_diagram(input);
  let mut accessible = 0;
  while let removed = remove_accessible(&mut diagram)
    && removed > 0
  {
    accessible += removed;
  }
  accessible
}

#[test]
fn example() {
  let diagram = "..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";
  assert_eq!(part_one(diagram), 13);
  assert_eq!(part_two(diagram), 43);
}

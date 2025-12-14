use std::collections::HashMap;

#[derive(Default)]
struct Vertex<'n> {
  arcs: Vec<&'n str>,
}

struct Digraph<'n> {
  vertices: HashMap<&'n str, Vertex<'n>>,
}

impl<'n> Digraph<'n> {
  fn parse_adj_lists(input: &'n str) -> Self {
    let mut vertices: HashMap<&'n str, Vertex<'n>> = HashMap::new();
    for line in input.lines() {
      let (name, tips) = line.split_once(": ").unwrap();
      let tips = tips.split(' ').collect();
      vertices.entry(name).or_default().arcs = tips;
    }
    Self { vertices }
  }
}

#[derive(Default, Clone, Copy, Debug)]
struct PathCounts {
  none: u64,
  dac: u64, // but not `fft`.
  fft: u64, // but not `dac`.
  both: u64,
}

impl PathCounts {
  fn total(&self) -> u64 {
    self.none + self.dac + self.fft + self.both
  }
}

fn count_paths(input: &str, source: &str) -> PathCounts {
  let rack = Digraph::parse_adj_lists(input);

  // Compute the in-degree of each vertex in the subgraph of `rack`
  // induced by all vertices that are reachable from `source`.
  let mut in_degrees = HashMap::new();
  let mut pending = vec![source];
  while let Some(u_name) = pending.pop() {
    if let Some(u) = rack.vertices.get(u_name) {
      for &v_name in &u.arcs {
        *in_degrees.entry(v_name).or_insert_with(|| {
          pending.push(v_name);
          0u32
        }) += 1;
      }
    }
  }

  // Compute the number of paths from `source` to `out` in that subgraph,
  // classified as to whether they contain the vertices `fft` and/or `dac`.
  // It is important to traverse the vertices in topological order.
  let mut path_counts = HashMap::from([(
    source,
    PathCounts {
      none: 1,
      ..Default::default()
    },
  )]);
  let mut frontier = vec![source];
  loop {
    let u_name = frontier.pop().expect("`out` is unreachable from `source`");
    let u_paths = path_counts[u_name];
    if u_name == "out" {
      return u_paths;
    }
    for &v_name in &rack.vertices[u_name].arcs {
      let v_paths = path_counts.entry(v_name).or_default();
      match u_name {
        "dac" => {
          v_paths.dac += u_paths.none;
          v_paths.both += u_paths.fft;
        }
        "fft" => {
          v_paths.fft += u_paths.none;
          v_paths.both += u_paths.dac;
        }
        _ => {
          v_paths.none += u_paths.none;
          v_paths.dac += u_paths.dac;
          v_paths.fft += u_paths.fft;
          v_paths.both += u_paths.both;
        }
      };

      // "Remove" the arc from $u$ to $v$.
      let v_in_deg = in_degrees.get_mut(v_name).unwrap();
      *v_in_deg -= 1;
      // Make sure that `v` is visited after all its predecessors.
      if *v_in_deg == 0 {
        frontier.push(v_name);
      }
    }
  }
}

pub fn part_one(input: &str) -> u64 {
  count_paths(input, "you").total()
}

pub fn part_two(input: &str) -> u64 {
  count_paths(input, "svr").both
}

#[test]
fn example_one() {
  let input = "aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";
  assert_eq!(part_one(input), 5);
}

#[test]
fn example_two() {
  let input = "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";
  assert_eq!(part_two(input), 2);
}

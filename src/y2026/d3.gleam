//! dep: in >= 1.1.0 and < 2.0.0

// run with `glipt run d3.gleam` (https://github.com/KIrie-0217/glipt)
import gleam/list
import gleam/set
import gleam/string
import in

type Pos =
  #(Int, Int)

fn add(a: Pos, b: Pos) -> Pos {
  #(a.0 + b.0, a.1 + b.1)
}

fn read_grid(rs: List(String)) -> List(String) {
  case in.read_line() {
    Ok(r) -> read_grid([r, ..rs])
    Error(_) -> list.reverse(rs)
  }
}

pub fn main() {
  let trees =
    read_grid([])
    |> list.index_map(fn(r, i) {
      r
      |> string.to_graphemes
      |> list.index_map(fn(c, j) { #(c, j) })
      |> list.filter_map(fn(cj) {
        case cj {
          #("#", j) -> Ok(#(i, j))
          _ -> Error(Nil)
        }
      })
    })
    |> list.flatten
  let tree_set = set.from_list(trees)

  let squares =
    list.combination_pairs(trees)
    |> list.filter_map(fn(pair) {
      let #(p, q) = pair
      let u = #(q.0 - p.0, q.1 - p.1)
      let v = #(u.1, -u.0)
      case
        u.1 > 0
        && set.contains(tree_set, add(p, v))
        && set.contains(tree_set, add(q, v))
      {
        True -> Ok(u)
        False -> Error(Nil)
      }
    })

  echo list.count(squares, fn(u) { u.0 == 0 })
  echo list.length(squares)
}

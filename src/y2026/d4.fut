import "../../lib/github.com/diku-dk/sorts/radix_sort"

type ch = u8

def ceillog2 n = 64 - i64.clz (n - 1)
def enumerate xs = zip (indices xs) xs
def pair_windows xs =
  if length xs > 0 then zip (init xs) (tail xs) else []

def printable m (cs: [](i64, ch)) =
  map (\(i, c) -> (i % m, c)) cs
  |> radix_sort_by_key (.0) (ceillog2 m) i64.get_bit
  |> pair_windows
  |> all (\((r, c), (s, d)) -> r < s || c == d)

def min_inst_len [n] (bc: [n]ch) =
  let cs = enumerate bc |> filter ((.1) >-> (!= '?'))
  in loop m = 1 while m < n && !printable m cs do m + 1

def part1 bcs =
  enumerate bcs
  |> filter ((.1) >-> (== '\n'))
  |> map (.0)
  |> ([-1] ++)
  |> pair_windows
  |> map (\(i, j) -> min_inst_len bcs[i+1:j])
  |> i64.sum

def main (bcs: []ch) =
  (part1 bcs, filter (!= '\n') bcs |> min_inst_len)

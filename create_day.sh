#!/bin/bash
set -euo pipefail

if [ $# -ne 2 ]; then
  echo "usage: $0 <year> <day>"
  exit 1
fi

die() { echo "$@" 1>&2; exit 1; }

YEAR="$1"
DAY="$2"
YEAR_MOD_FILE="src/y$YEAR/mod.rs"
DAY_MOD_FILE="src/y$YEAR/d$DAY.rs"

if [ ! -f "$YEAR_MOD_FILE" ]; then
  die "module file $YEAR_MOD_FILE for year $YEAR does not exist"
fi

if [ -f "$DAY_MOD_FILE" ]; then
  echo "warn: module file $DAY_MOD_FILE for day $DAY already exists"
else
  cat<<EOF >>"$DAY_MOD_FILE"
pub fn part_one(input: &str) -> u64 {
  todo!()
}

pub fn part_two(input: &str) -> u64 {
  todo!()
}

#[test]
fn example() {
  let input = "";
  assert_eq!(part_one(input), todo!());
  assert_eq!(part_two(input), todo!());
}
EOF
fi

if ! grep -q "d$DAY $DAY" "$YEAR_MOD_FILE"; then
  sed -i "/^days!(/ s/);$/, d$DAY $DAY);/" "$YEAR_MOD_FILE"
fi

if command -v rustrover >/dev/null; then
  # Apart from opening the new file that is to contain the solution,
  # the following command also makes RustRover refresh its stale macro
  # expansion cache, allowing it to recognize the new `y$YEAR::d$DAY`
  # module.
  rustrover "$DAY_MOD_FILE"
fi

INPUT_FILE="inputs/$YEAR/$DAY.txt"
if [[ ! -f "$INPUT_FILE" && -v AOC_SESS_TOKEN ]]; then
  SRC_URL="https://adventofcode.com/$YEAR/day/$DAY/input"
  SESS_COOKIE="session=$AOC_SESS_TOKEN"
  curl --cookie "$SESS_COOKIE" --create-dirs --output "$INPUT_FILE" "$SRC_URL"
fi

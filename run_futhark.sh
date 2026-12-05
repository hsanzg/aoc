#!/bin/sh
d=$(mktemp -d) && trap 'rm -rf "$d"' EXIT
futhark c -o "$d/p" "$1" &&
perl -0777 -e 'print pack "a*q</a*", "b\2\1  u8",<>' | "$d/p"

# Day 3

Temp scratch notes

## Part 1

Initial idea: build the grid and work outwards.

- For each square side length `n` from 2 to `min(rows, cols)`, check every top-left position that still fits a square of
  that size.
- Slide only to `len - (n-1)` (prevents panics)
- Corners of the square at `(r, c)`:
    - top left: `[r, c]`
    - top right: `[r, c + (n-1)]`
    - bottom left: `[r + (n-1), c]`
    - bottom right: `[r + (n-1), c + (n-1)]`

## Part 2

Same idea as part 1, but at each size also consider rotated squares.

A 2x2 square has no rotations:

```
xx
xx
```

A rotation needs at least one empty cell between trees:

```
x.x      .x.
...  =>  x.x
x.x      .x.
```

Get each rotated square by sliding the corners around the edge of the bounding box in a loop:

```
r = 0                     r = 1                     r = 2

x..x                      .x..                     ..x.
....   moved over by 1    ...x   moved over by 1   x...
....  ----------------->  x...  ----------------->  ...x
x..x                      ..x.                     .x..
```

With rotation offset `rot` in `0..n-1`, the corners are:

- top left: `(r, c + rot)`
- top right: `(r + rot, c + (n-1))`
- bottom left: `(r + (n-1) - rot, c)`
- bottom right: `(r + (n-1), c + (n-1) - rot)`

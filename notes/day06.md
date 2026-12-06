# Day 6

## Part 1

Peel the grid from the outside in:

- The first ring is every node with fewer than 4 neighbours.
- Remove the ring, then the next ring is every still-alive neighbour of the current one.
- Stop when the ring is everything still alive.

## Part 2

### Rebuilding the grid

- Start from any corner (a node with 2 neighbours) at `(0, 0)`.
- Fill the top row by following the edges, where the next cell is the unplaced neighbour with < 4 neighbours itself.
- Fill every later row downwards, where each cell is the one unplaced neighbour of the cell above it.

This gives every id a local position, but our grid can be rotated, scaled, translated or mirrored relative to the real
one.

### Changing planes with complex numbers

Treat each position as a complex number `z = x + iy`.

- With `c = r*e^(iw)`, `z*c` rotates by `w` and scales by `r`.
- So moving from our plane to the real one is `f(z) = c*z + d`, where `d` is a translation.
- A mirrored grid is handled by conjugating first: `f(z) = c*conj(z) + d`.

We know the real positions `P1`, `P2`, `P3` of ids 1, 2 and 3, and our local ones `z1`, `z2`, `z3`. We can use two of
our points to solve for `c` and `d`:

```
P1 = c*z1 + d
P2 = c*z2 + d

P2 - P1 = c(z2 - z1)  =>  c = (P2 - P1) / (z2 - z1)
                          d = P1 - c*z1
```

Then use the third point to check the orientation: if `f(z3) == P3`, `c` and `d` are right (otherwise try the mirrored
version). Finally `f(z_target)` is the answer.

# Closing Remarks

This one sucked :(

Big thanks to MAT290 for the assist!

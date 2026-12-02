# Day 2

Day 2 is a fun little cylic puzzle that can get reduced down nicely with some math.

## Part 1

My initial naive solution for part 1 calculates the distance between two letters using the following function:

```rust
fn dist(start: i32, end: i32) -> u64 {
    if start == end {
        return 6;
    }
    if start > end {
        (6 - (start - end)) as u64
    } else {
        (end - start) as u64
    }
}

```

If we have to return to where we currently are, it takes 6 steps. Otherwise, if our starting position is behind our
ending position, we wrap around with modulo. Otherwise, it's just the end - start.

Using this `dist` function, we can calculate the distance between each step, sum them up, and get our naive solution:

```rust
fn part1(input: &str) -> u64 {
    let mut distance: u64 = 0;
    let mut curr = to_val(b'r');
    for c in input.trim().bytes().map(|b| to_val(b)) {
        distance += dist(curr, c);
        curr = c;
    }
    distance
}
```

However, there's actually a neat little math trick we can use to simplify this solution! Looking at our distance
function, we can actually simplify it down to the following:

```rust
fn dist(start: i32, end: i32) -> u64 {
    (end - start) as u64 + (6 * start >= end) as u64
}
```

Now, let's walk through one of the example inputs using this updated distance function:

Input: `obbvb`, Output: `16`

| Step   | (end - start) | start >= end |
|--------|---------------|--------------|
| r -> r | (0 - 0)       | true         |
| r -> o | (1 - 0)       | false        |
| o -> b | (4 - 1)       | false        |
| b -> b | (4 - 4)       | true         |
| b -> v | (5 - 4)       | false        |
| v -> b | (4 - 5)       | true         |

Summing up each distance, we can rewrite the (end - start) components as such:

```
(0 - 0) + (-0 + 1) + (-1 + 4) + (-4 + 4) + (-4 + 5) + (-5 + 4)
= (1 - 1) + (4 - 4) + (4 - 4) + (5 - 5) + 4
= 4
```

This first part equals to our last term!

Second, looking at the `start >= end` components, we can just count up the number of times the previous element is
greater or equal to our current.

This means our total distance is simply the sum `input.back + 6 * (num times a >= b)`!

Writing this to code, we get the optimized solution:

```rust
fn part1(input: &str) -> u64 {
    let bytes = input.trim_ascii_end().as_bytes();

    // we have to do the first transition ourselves
    let mut cnt = (bytes[0] == b'r') as u64;

    // count the number of times a >= b
    for w in bytes.windows(2) {
        cnt += (to_val(w[0]) >= to_val(w[1])) as u64
    }

    cnt * 6 + to_val(*bytes.last().unwrap()) as u64
}
```

## Part 2

Part 2 allows us to re-order the input to maximize the distance traveled. This hints us to try a greedy algorithm to
maximize. As such we write a greedy algorithm that maximizes the number of times we have to return to our current
position (hence adding 6 steps to our total distance). However, at each time we cross into a new letter, we need to add
the distance between those two letters, so let's reuse the `dist` function from part 1 for now.

Writing out our greedy algorithm:

```rust
fn part2(input: &str) -> u64 {
    // we want a count of all the waypoints we have in our input first
    let mut waypoints: [u64; 6] = [0; 6];
    input
        .trim()
        .bytes()
        .for_each(|b| waypoints[to_val(b) as usize] += 1);

    // we always start on r, so let's use up all our r's first
    let mut curr: i32 = to_val(b'r');
    let mut distance: u64 = 0;
    distance += 6 * waypoints[0];

    // the next best color is always the one before the current
    for i in (1i32..6).rev() {
        if waypoints[i as usize] == 0 {
            continue;
        }
        distance += 6 * (waypoints[i as usize] - 1) + dist(curr, i);
        curr = i;
    }

    distance
}
```

While this solution works, there's actually another fun math trick we can use here!

Let's walk through another test case again, using the same method our greedy algorithm does:

Input: `vrvbvg`, Output: `33`, Best solution: `rvvvbg`

| Step   | (end - start) | start >= end |
|--------|---------------|--------------|
| r -> r | (0 - 0)       | true         |
| r -> v | (5 - 0)       | false        |
| v -> v | (5 - 5)       | true         |
| v -> v | (5 - 5)       | true         |
| v -> b | (4 - 5)       | true         |
| b -> g | (3 - 4)       | true         |

Let's look at the `start >= end` column first. By virtue of our greedy algorithm, we know that each element following
our current is less than or equal to it.

Given this information, it follows that every step's `start >= end` is always true (minus the one where we first step
from `r` to `v`). That means that this entire term can be rewritten into `len -1` * 6!

Furthermore, just like in part 1, all the intermediates from `(end - start)` also cancel out, leaving us with just the
final color. Therefore, our final solution is equivalent to `len * (6 - 1) + final_elem`!

Note, however that there is an edge case. What if our entire input was just `r`? Then our r -> next transition would
never happen! In this case, we'd simply return `len * 6`.

Writing this into code:

```rust
fn part2(input: &str) -> u64 {
    let bytes = input.trim_ascii_end().as_bytes();
    let len = bytes.len() as u64;

    // we track only the last element
    let mut last = 6u8;
    for &b in bytes {
        // if we see an `o`, we know that it's going to be the last element.
        // therefore, we can just short-circuit and simply return here using our formula
        if b == b'o' {
            return 6 * bytes.len() as u64 - 5;
        }
        let v = to_val(b);
        if v != 0 && v < last {
            last = v;
        }
    }

    // if our last element is still our sentinel of 6, we know the entire input was just `r`, so that's our edge case
    if last == 6 {
        6 * len
    } else {
        6 * (len - 1) + last as u64
    }
}
```

## Closing Remarks

Fun little puzzle for day 2 - looking forward to the following days :)
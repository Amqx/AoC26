pub mod helpers;

use std::fmt::Display;
use std::hint::black_box;
use std::time::{Duration, Instant};

/// Reads `inputs/dayXX.txt`, panicking if it's missing
pub fn read_input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("couldn't read {path}: {e}"))
}

/// Parses iteration count
pub fn iterations() -> usize {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = match arg.as_str() {
            "-i" | "--iterations" => args.next(),
            _ => arg.strip_prefix("--iterations=").map(str::to_owned),
        };
        if let Some(v) = value {
            return v
                .parse()
                .ok()
                .filter(|&n| n > 0)
                .unwrap_or_else(|| panic!("invalid iteration count: {v}"));
        }
    }
    1
}

/// Runs a part `iterations` times, printing its answer plus the mean and p99 elapsed time.
pub fn run<T: Display>(part: u8, iterations: usize, f: impl Fn() -> T) {
    let mut times = Vec::with_capacity(iterations);
    let mut answer = None;
    for _ in 0..iterations {
        let start = Instant::now();
        let result = black_box(f());
        times.push(start.elapsed());
        answer = Some(result);
    }
    let answer = answer.expect("iterations must be > 0");

    times.sort_unstable();
    let avg = times.iter().sum::<Duration>() / iterations as u32;
    // nearest-rank p99
    let p99 = times[(iterations * 99).div_ceil(100) - 1];
    println!("Part {part}: {answer}  (avg {avg:.2?}, p99 {p99:.2?}, n={iterations})");
}

/// Standard `main` body for a day.
#[macro_export]
macro_rules! main {
    ($day:expr) => {
        fn main() {
            let input = $crate::read_input($day);
            let iterations = $crate::iterations();
            $crate::run(1, iterations, || part1(::std::hint::black_box(&input)));
            $crate::run(2, iterations, || part2(::std::hint::black_box(&input)));
        }
    };
}

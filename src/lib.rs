use std::fmt::Display;
use std::time::Instant;

/// Reads `inputs/dayXX.txt`, panicking if it's missing
pub fn read_input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("couldn't read {path}: {e}"))
}

/// Runs a part, printing its answer and elapsed time.
pub fn run<T: Display>(part: u8, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    let elapsed = start.elapsed();
    println!("Part {part}: {answer}  ({elapsed:.2?})");
}

/// Standard `main` body for a day.
#[macro_export]
macro_rules! main {
    ($day:expr) => {
        fn main() {
            let input = $crate::read_input($day);
            $crate::run(1, || part1(&input));
            $crate::run(2, || part2(&input));
        }
    };
}

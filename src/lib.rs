use std::fmt::Display;
use std::hint::black_box;
use std::time::{Duration, Instant};

/// How long `--bench` keeps re-running each part.
const BENCH_TIME: Duration = Duration::from_secs(1);

/// Runs one part of a puzzle, then prints its answer and how long it took.
///
/// If `--bench` is passed on the command line, the part is also run
/// repeatedly for about a second and the fastest and average times are printed.
pub fn run<T: Display>(label: &str, input: &str, solve: impl Fn(&str) -> T) {
    let start = Instant::now();
    let answer = solve(input);
    let elapsed = start.elapsed();
    println!("{label}: {answer}  ({elapsed:.2?})");

    if std::env::args().any(|arg| arg == "--bench") {
        let mut runs: u32 = 0;
        let mut total = Duration::ZERO;
        let mut fastest = Duration::MAX;

        while total < BENCH_TIME {
            let start = Instant::now();
            // black_box stops the compiler from optimising the call away
            // because its result is unused.
            black_box(solve(black_box(input)));
            let elapsed = start.elapsed();

            runs += 1;
            total += elapsed;
            fastest = fastest.min(elapsed);
        }

        let average = total / runs;
        println!("  bench: {runs} runs, fastest {fastest:.2?}, average {average:.2?}");
    }
}

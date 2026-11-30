use std::{env, error::Error, fmt::Display, io, str::FromStr, time::Instant};

pub trait Day {
    type Input: FromStr<Err: Error + 'static>;
    type Answer1: Display;
    type Answer2: Display;

    fn part1(input: &Self::Input) -> Self::Answer1;
    fn part2(input: &Self::Input) -> Self::Answer2;
}

/// Parses stdin as `D::Input` and prints the answers.
///
/// Pass `part1` or `part2` as the first argument to run only that part.
/// Set the `AOC_TIME` environment variable to print each part's elapsed time to stderr.
pub fn run<D: Day>() -> Result<(), Box<dyn Error>>
where
    // Implied by `Day`, but rustc can't see outlives bounds on nested associated types.
    <D::Input as FromStr>::Err: 'static,
{
    let part = env::args().nth(1);
    let timing = env::var_os("AOC_TIME").is_some();
    let input = io::read_to_string(io::stdin())?.parse::<D::Input>()?;
    if part.as_deref() != Some("part2") {
        report(1, timing, || D::part1(&input));
    }
    if part.as_deref() != Some("part1") {
        report(2, timing, || D::part2(&input));
    }
    Ok(())
}

fn report<T: Display>(part: u8, timing: bool, solve: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = solve();
    let elapsed = start.elapsed();
    println!("Part {part}: {answer}");
    if timing {
        eprintln!("  ({elapsed:.3?})");
    }
}

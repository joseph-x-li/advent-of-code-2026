mod day1;
mod day2;
mod util;
use anyhow::{Context, Result, bail};

fn get_input(day: u32) -> Result<String> {
    let path = format!("{}/src/test/day{day}.txt", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).with_context(|| format!("reading {path}"))
}

type Solver = fn(&str) -> Result<String>;

fn main() -> Result<()> {
    let day: u32 = std::env::args()
        .nth(1)
        .context("Usage: aoc26 <day>")?
        .parse()?;
    let parts: [Solver; 2] = match day {
        1 => [day1::part1, day1::part2],
        2 => [day2::part1, day2::part2],
        _ => bail!("Day {day} is not implemented"),
    };
    let input = get_input(day)?;
    for (n, part) in parts.iter().enumerate() {
        match part(&input) {
            Ok(answer) => println!("part {}: {answer}", n + 1),
            Err(e) => println!("part {}: error: {e:#}", n + 1),
        }
    }
    Ok(())
}

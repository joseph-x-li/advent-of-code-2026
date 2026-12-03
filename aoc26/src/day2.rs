use anyhow::{Context, Result};
use std::iter::once;

const COLORS: &str = "roygbv";

fn parse(input: &str) -> Result<Vec<usize>> {
    input
        .trim()
        .chars()
        .map(|c| {
            COLORS
                .find(c)
                .with_context(|| format!("unknown color {c:?}"))
        })
        .collect()
}

fn distance(waypoints: &[usize]) -> usize {
    once(&0)
        .chain(waypoints)
        .zip(waypoints)
        .map(|(&from, &to)| (to + 5 - from) % 6 + 1)
        .sum()
}

pub fn part1(input: &str) -> Result<String> {
    Ok(distance(&parse(input)?).to_string())
}

pub fn part2(input: &str) -> Result<String> {
    let mut waypoints = parse(input)?;
    waypoints.sort_by_key(|&w| (6 - w) % 6);
    Ok(distance(&waypoints).to_string())
}

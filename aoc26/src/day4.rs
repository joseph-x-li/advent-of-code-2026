use anyhow::Result;
use itertools::Itertools;
use std::collections::HashSet;

const COLORS: &str = "roygbv";

fn solve_one(input: &str) -> usize {
  let codes: Vec<Option<usize>> = input
    .chars()
    .map(|c| match c {
      '?' => None,
      c => Some(COLORS.find(c).unwrap()),
    })
    .collect();
  for i in 1..=input.len() {
    if (0..i)
      .map(|col_offset| {
        codes
          .clone()
          .into_iter()
          .skip(col_offset)
          .step_by(i)
          .filter_map(|x| x)
          .collect::<HashSet<usize>>()
          .len()
          <= 1
      })
      .all(|x| x)
    {
      return i;
    }
  }
  return input.len();
}

pub fn part1(input: &str) -> Result<String> {
  Ok(
    input
      .lines()
      .map(|e| solve_one(e))
      .sum::<usize>()
      .to_string(),
  )
}

pub fn part2(input: &str) -> Result<String> {
  part1(input.lines().join("").as_str())
}

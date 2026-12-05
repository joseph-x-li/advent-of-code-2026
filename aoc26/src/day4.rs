use anyhow::Result;
use itertools::Itertools;

const COLORS: &str = "roygbv";

fn all_eq(cs: Vec<Option<usize>>) -> bool {
  match cs
    .into_iter()
    .filter_map(|x| x)
    .map(|x| (x, true))
    .reduce(|(lx, leq), (rx, req)| (lx, leq && req && lx == rx))
  {
    None => true,
    Some((_, all_eq)) => all_eq,
  }
}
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
        all_eq(
          codes
            .clone()
            .into_iter()
            .skip(col_offset)
            .step_by(i)
            .collect(),
        )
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

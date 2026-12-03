use anyhow::Result;
use counter::Counter;
use std::i32;

pub fn part1(input: &str) -> Result<String> {
    let result = input
        .lines()
        .map(|e| e.parse::<i32>())
        .collect::<Result<Counter<i32>, _>>()?
        .most_common()
        .iter()
        .take(3)
        .map(|&(key, _)| key)
        .product::<i32>()
        .to_string();
    Ok(result)
}

pub fn part2(input: &str) -> Result<String> {
    let result = input
        .lines()
        .map(|e| e.parse::<i32>())
        .collect::<Result<Counter<i32>, _>>()?
        .most_common()
        .iter()
        .rev()
        .take(3)
        .map(|&(key, _)| key)
        .product::<i32>()
        .to_string();
    Ok(result)
}

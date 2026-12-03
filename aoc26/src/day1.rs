use anyhow::Result;
use counter::Counter;

pub fn part1(input: &str) -> Result<String> {
    let result = input
        .lines()
        .map(|e| e.parse::<i64>())
        .collect::<Result<Counter<i64>, _>>()?
        .most_common()
        .iter()
        .take(3)
        .map(|&(key, _)| key)
        .product::<i64>()
        .to_string();
    Ok(result)
}

pub fn part2(input: &str) -> Result<String> {
    let result = input
        .lines()
        .map(|e| e.parse::<i64>())
        .collect::<Result<Counter<i64>, _>>()?
        .most_common()
        .iter()
        .rev()
        .take(3)
        .map(|&(key, _)| key)
        .product::<i64>()
        .to_string();
    Ok(result)
}

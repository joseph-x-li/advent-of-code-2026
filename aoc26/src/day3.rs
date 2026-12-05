use anyhow::Result;
use itertools::Itertools;
use std::collections::HashSet;

pub fn part1(input: &str) -> Result<String> {
  let coords: Vec<(usize, usize)> = input
    .lines()
    .enumerate()
    .map(|(row, row_chars)| {
      row_chars
        .chars()
        .enumerate()
        .filter_map(move |(col, char)| match char {
          '.' => None,
          '#' => Some((row, col)),
          _ => panic!("wtf"),
        })
    })
    .flatten()
    .collect::<Vec<(usize, usize)>>();

  let mut ct = 0;
  let points: HashSet<(usize, usize)> = coords.iter().copied().collect();
  coords
    .into_iter()
    .into_group_map()
    .iter()
    .for_each(|(row, cols)| {
      cols
        .iter()
        .copied()
        .array_combinations::<2>()
        .for_each(|[c1, c2]| {
          let c_left = std::cmp::min(c1, c2);
          let c_right = std::cmp::max(c1, c2);
          let side_length = c_right - c_left;
          let bottom_left_point = (row + side_length, c_left);
          let bottom_right_point = (row + side_length, c_right);
          if points.contains(&bottom_left_point) && points.contains(&bottom_right_point) {
            ct += 1;
          }
        })
    });
  Ok(ct.to_string())
}

pub fn part2(input: &str) -> Result<String> {
  let coords: Vec<(i32, i32)> = input
    .lines()
    .enumerate()
    .map(|(row, row_chars)| {
      row_chars
        .chars()
        .enumerate()
        .filter_map(move |(col, char)| match char {
          '.' => None,
          '#' => Some((row as i32, col as i32)),
          _ => panic!("wtf"),
        })
    })
    .flatten()
    .collect::<Vec<(i32, i32)>>();
  let points: HashSet<(i32, i32)> = coords.iter().copied().collect();
  let mut ct = 0;
  let () = points
    .iter()
    .copied()
    .array_combinations::<2>()
    .for_each(|[(r1, c1), (r2, c2)]| {
      let (r1, c1, r2, c2) = (r1 as i32, c1 as i32, r2 as i32, c2 as i32);
      let flip = match c1.cmp(&c2) {
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => {
          if r1 < r2 {
            false
          } else {
            true
          }
        }
        std::cmp::Ordering::Greater => true,
      };
      let offset = (r2 - r1, c2 - c1);
      let offset = if flip { (-offset.0, -offset.1) } else { offset };
      let apex = if flip { (r2, c2) } else { (r1, c1) };
      let point3 = (apex.0 + offset.1, apex.1 - offset.0);
      let point4 = (point3.0 + offset.0, point3.1 + offset.1);
      if points.contains(&point3) && points.contains(&point4) {
        ct += 1;
      }
    });
  let ct = ct / 2;
  Ok(ct.to_string())
}

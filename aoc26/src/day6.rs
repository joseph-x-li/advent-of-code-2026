use anyhow::{Result, bail};
use std::{
  collections::{HashMap, HashSet},
  fmt::format,
};

#[derive(Clone)]
struct Grid {
  points: HashSet<usize>,
  edges: HashMap<usize, HashSet<usize>>,
}

impl Grid {
  fn new() -> Grid {
    Grid {
      points: HashSet::new(),
      edges: HashMap::new(),
    }
  }
  fn add_edge(&mut self, src: usize, dst: usize) {
    self.edges.entry(src).or_insert(HashSet::new()).insert(dst);
    self.edges.entry(dst).or_insert(HashSet::new()).insert(src);
    self.points.insert(src);
    self.points.insert(dst);
  }

  fn mandist(&self, a: usize, b: usize) -> usize {
    let mut visited: HashSet<usize> = HashSet::new();
    let mut dist: usize = 1;
    let mut to_visit: HashSet<usize> = HashSet::from([a]);
    loop {
      let mut new_to_visit: HashSet<usize> = HashSet::from([a]);
      for x in &to_visit {
        visited.insert(*x);
        for &n in self.edges.get(x).unwrap() {
          if n == b {
            return dist;
          }
          if !visited.contains(&n) {
            new_to_visit.insert(n);
          }
        }
      }
      dist += 1;
      to_visit = new_to_visit;
    }
  }

  fn shave(&mut self) -> Grid {
    let edge_points: Vec<usize> = self
      .edges
      .iter()
      .filter_map(|(s, ds)| if ds.len() < 4 { Some(*s) } else { None })
      .collect();

    let mut result = Grid::new();
    let edge_points_ref = &edge_points;
    self
      .edges
      .iter()
      .flat_map(|(&s, ds)| {
        ds.iter().map(move |d| {
          if edge_points_ref.contains(&s) || edge_points_ref.contains(&d) {
            None
          } else {
            Some((s, d))
          }
        })
      })
      .filter_map(|x| x)
      .for_each(|(s, d)| result.add_edge(s, *d));

    result.points = self
      .points
      .difference(&HashSet::from_iter(edge_points))
      .cloned()
      .collect::<HashSet<usize>>();
    result
  }
}

pub fn part1(input: &str) -> Result<String> {
  let asdf: Vec<_> = input
    .lines()
    .map(|e| {
      let (src, dst) = e.split_once('-').unwrap();
      let src = src.parse::<usize>().unwrap();
      let dsts: Vec<usize> = dst
        .split(',')
        .map(|e| e.parse::<usize>().unwrap())
        .collect();
      (src, dsts)
    })
    .collect();

  let mut grid = Grid::new();
  asdf
    .iter()
    .for_each(|(s, ds)| ds.iter().for_each(|d| grid.add_edge(*s, *d)));

  loop {
    if grid.points.len() != 1 {
      grid = grid.shave();
    } else {
      return Ok(grid.points.iter().next().unwrap().to_string());
    }
  }
}

fn possible_points(x: usize, y: usize, dist: usize) -> HashSet<(i32, i32)> {
  let x = x as i32;
  let y = y as i32;
  let dist = dist as i32;
  let mut result: HashSet<(i32, i32)> = HashSet::new();
  for a in 0..=dist {
    let b = dist - a;

    result.insert((x + a, y + b));
    result.insert((x + a, y - b));
    result.insert((x - a, y + b));
    result.insert((x - a, y - b));
  }
  result
}

pub fn part2(input: &str) -> Result<String> {
  let asdf: Vec<_> = input
    .lines()
    .map(|e| {
      let (src, dst) = e.split_once('-').unwrap();
      let src = src.parse::<usize>().unwrap();
      let dsts: Vec<usize> = dst
        .split(',')
        .map(|e| e.parse::<usize>().unwrap())
        .collect();
      (src, dsts)
    })
    .collect();

  let mut grid = Grid::new();
  asdf
    .iter()
    .for_each(|(s, ds)| ds.iter().for_each(|d| grid.add_edge(*s, *d)));

  let d1 = grid.mandist(1, 2026);
  let d2 = grid.mandist(2, 2026);
  let d3 = grid.mandist(3, 2026);
  let d4 = grid.mandist(1, 2);
  println!("{d4}!!!!!!");

  let p1 = possible_points(47, 30, d1);
  let p2 = possible_points(29, 59, d2);
  let p3 = possible_points(56, 35, d3);

  let candidates: HashSet<(i32, i32)> = p1
    .iter()
    .filter(|p| p3.contains(p) && p2.contains(p))
    .copied()
    .collect();

  println!("{d1}  {:?}", p1);
  println!("==========");
  println!("{d2}  {:?}", p2);
  println!("==========");
  println!("{d3}  {:?}", p3);
  println!("==========");
  println!("{:?}", candidates);
  Ok(format!("{:?}", candidates.iter().next().unwrap()))
}

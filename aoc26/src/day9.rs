use anyhow::{Result, bail};
use grid::Grid;
use itertools::Itertools;

enum Dir {
  N,
  E,
  W,
  S,
}

#[derive(Debug)]
enum Connection {
  Yes,
  Maybe,
  No,
}

#[derive(Default, Copy, Clone, Debug)]
enum Piece {
  #[default]
  Unk,
  Obs,
  Ns,
  Ew,
  Ne,
  Nw,
  Se,
  Sw,
}

impl Piece {
  fn from_char(c: char) -> Piece {
    match c {
      '.' => Self::Unk,
      '#' => Self::Obs,
      '|' => Self::Ns,
      '-' => Self::Ew,
      'L' => Self::Ne,
      'J' => Self::Nw,
      'F' => Self::Se,
      '7' => Self::Sw,
      _ => panic!("wtf"),
    }
  }

  fn to_char(&self) -> char {
    match self {
      Self::Unk => '.',
      Self::Obs => '#',
      Self::Ns => '|',
      Self::Ew => '-',
      Self::Ne => 'L',
      Self::Nw => 'J',
      Self::Se => 'F',
      Self::Sw => '7',
    }
  }

  fn connects_to(&self, dir: Dir) -> Connection {
    match self {
      Self::Unk => Connection::Maybe,
      Self::Obs => Connection::No,
      Self::Ns => match dir {
        Dir::N | Dir::S => Connection::Yes,
        _ => Connection::No,
      },
      Self::Ew => match dir {
        Dir::E | Dir::W => Connection::Yes,
        _ => Connection::No,
      },
      Self::Ne => match dir {
        Dir::N | Dir::E => Connection::Yes,
        _ => Connection::No,
      },
      Self::Nw => match dir {
        Dir::N | Dir::W => Connection::Yes,
        _ => Connection::No,
      },
      Self::Se => match dir {
        Dir::S | Dir::E => Connection::Yes,
        _ => Connection::No,
      },
      Self::Sw => match dir {
        Dir::S | Dir::W => Connection::Yes,
        _ => Connection::No,
      },
    }
  }

  fn print_time(&self, r: usize, c: usize) -> u128 {
    let r = r as u128;
    let c = c as u128;
    let factor = r + (c * 1000) + 1;
    let piece_value: u128 = match self {
      Piece::Unk => 0,
      Piece::Obs => 0,
      Piece::Ns => 2,
      Piece::Ew => 3,
      Piece::Ne => 11,
      Piece::Nw => 13,
      Piece::Se => 5,
      Piece::Sw => 7,
    };
    piece_value * factor
  }
}

struct View {
  n: Piece,
  e: Piece,
  w: Piece,
  s: Piece,
}

impl View {
  fn sample(g: &Grid<Piece>, r: usize, c: usize) -> View {
    let r = r as i32;
    let c = c as i32;
    View {
      n: *g.get(r - 1, c).unwrap_or(&Piece::Obs),
      e: *g.get(r, c + 1).unwrap_or(&Piece::Obs),
      w: *g.get(r, c - 1).unwrap_or(&Piece::Obs),
      s: *g.get(r + 1, c).unwrap_or(&Piece::Obs),
    }
  }

  fn infer(&self) -> Piece {
    let nstatus = self.n.connects_to(Dir::S);
    let estatus = self.e.connects_to(Dir::W);
    let wstatus = self.w.connects_to(Dir::E);
    let sstatus = self.s.connects_to(Dir::N);
    use Connection::No;
    use Connection::Yes;
    match (nstatus, estatus, wstatus, sstatus) {
      (_, No, No, _) => Piece::Ns,
      (No, _, _, No) => Piece::Ew,
      (_, _, No, No) => Piece::Ne,
      (_, No, _, No) => Piece::Nw,
      (No, _, No, _) => Piece::Se,
      (No, No, _, _) => Piece::Sw,
      // Invert
      (Yes, _, _, Yes) => Piece::Ns,
      (_, Yes, Yes, _) => Piece::Ew,
      (Yes, Yes, _, _) => Piece::Ne,
      (Yes, _, Yes, _) => Piece::Nw,
      (_, Yes, _, Yes) => Piece::Se,
      (_, _, Yes, Yes) => Piece::Sw,
      _ => Piece::Unk,
    }
  }
}

fn solve_grid(g: &mut Grid<Piece>) {
  let rows = g.rows();
  let cols = g.cols();
  for r in 0..rows {
    for c in 0..cols {
      match g.get(r, c).unwrap() {
        Piece::Unk => {
          *g.get_mut(r, c).unwrap() = View::sample(g, r, c).infer();
          ()
        }
        _ => (),
      }
    }
  }
}
fn render(g: &Grid<Piece>) {
  let rows = g.rows();
  let cols = g.cols();
  for r in 0..rows {
    for c in 0..cols {
      print!("{}", g.get(r, c).unwrap().to_char());
    }
    println!("")
  }
}

fn grid_value(g: &Grid<Piece>) -> u128 {
  g.indexed_iter().map(|((r, c), p)| p.print_time(r, c)).sum()
}

pub fn part1(input: &str) -> Result<String> {
  let asdf = input
    .lines()
    .flat_map(|e| e.chars().map(|c| Piece::from_char(c)))
    .collect_vec();
  let cols = input.lines().next().unwrap().len();
  let mut grid = Grid::from_vec(asdf, cols);
  for _ in 0..50 {
    solve_grid(&mut grid);
    println!("{:?}", grid_value(&grid));
  }
  render(&grid);

  bail!("Unimplemented")
}

pub fn part2(_input: &str) -> Result<String> {
  bail!("Unimplemented")
}

use anyhow::{Result, bail};
use enumset::{EnumSet, EnumSetType};
use grid::Grid;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Dir {
  N,
  E,
  W,
  S,
}

impl Dir {
  fn rev(&self) -> Dir {
    match self {
      Dir::N => Dir::S,
      Dir::E => Dir::W,
      Dir::W => Dir::E,
      Dir::S => Dir::N,
    }
  }
}

#[derive(Debug)]
enum Connection {
  Yes,
  Maybe,
  No,
}

#[derive(EnumSetType, Debug)]
enum Wire {
  Ns,
  Ew,
  Ne,
  Nw,
  Se,
  Sw,
}
impl Wire {
  fn points(self, d: Dir) -> bool {
    use {Dir::*, Wire::*};
    match (self, d) {
      (Ns, N | S) | (Ew, E | W) | (Ne, N | E) | (Nw, N | W) | (Se, S | E) | (Sw, S | W) => true,
      _ => false,
    }
  }
}
#[derive(Default, Copy, Clone, Debug, PartialEq)]
enum Piece {
  Unk(EnumSet<Wire>),
  #[default]
  Obs,
  Wire(Wire),
}

impl Piece {
  fn from_char(c: char) -> Piece {
    match c {
      '.' => Self::Unk(EnumSet::all()),
      '#' => Self::Obs,
      '|' => Self::Wire(Wire::Ns),
      '-' => Self::Wire(Wire::Ew),
      'L' => Self::Wire(Wire::Ne),
      'J' => Self::Wire(Wire::Nw),
      'F' => Self::Wire(Wire::Se),
      '7' => Self::Wire(Wire::Sw),
      _ => panic!("wtf"),
    }
  }

  fn to_char(&self) -> char {
    match self {
      Self::Unk(_) => '.',
      Self::Obs => '#',
      Self::Wire(Wire::Ns) => '|',
      Self::Wire(Wire::Ew) => '-',
      Self::Wire(Wire::Ne) => 'L',
      Self::Wire(Wire::Nw) => 'J',
      Self::Wire(Wire::Se) => 'F',
      Self::Wire(Wire::Sw) => '7',
    }
  }

  fn connects_to(&self, dir: Dir) -> Connection {
    use Connection::{Maybe, No, Yes};
    match self {
      Self::Obs => Connection::No,
      Self::Wire(w) => {
        if w.points(dir) {
          Yes
        } else {
          No
        }
      }
      Self::Unk(cand) if cand.iter().all(|w| w.points(dir)) => Connection::Yes,
      Self::Unk(cand) if !cand.iter().any(|w| w.points(dir)) => Connection::No,
      Self::Unk(_) => Maybe,
    }
  }

  fn print_time(&self, r: usize, c: usize) -> u128 {
    let r = r as u128;
    let c = c as u128;
    let factor = r + (c * 1000) + 1;
    let piece_value: u128 = match self {
      Piece::Unk(_) => 0,
      Piece::Obs => 0,
      Piece::Wire(Wire::Ns) => 2,
      Piece::Wire(Wire::Ew) => 3,
      Piece::Wire(Wire::Ne) => 11,
      Piece::Wire(Wire::Nw) => 13,
      Piece::Wire(Wire::Se) => 5,
      Piece::Wire(Wire::Sw) => 7,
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
      n: g.get(r - 1, c).copied().unwrap_or(Piece::Obs),
      e: g.get(r, c + 1).copied().unwrap_or(Piece::Obs),
      w: g.get(r, c - 1).copied().unwrap_or(Piece::Obs),
      s: g.get(r + 1, c).copied().unwrap_or(Piece::Obs),
    }
  }

  fn infer(&self, cands: &EnumSet<Wire>) -> Piece {
    let checks = [
      (Dir::N, self.n.connects_to(Dir::S)),
      (Dir::E, self.e.connects_to(Dir::W)),
      (Dir::W, self.w.connects_to(Dir::E)),
      (Dir::S, self.s.connects_to(Dir::N)),
    ];
    let left: EnumSet<Wire> = cands
      .iter()
      .filter(|w| {
        checks.iter().all(|(d, status)| match status {
          Connection::Yes => w.points(*d),
          Connection::No => !w.points(*d),
          Connection::Maybe => true,
        })
      })
      .collect();
    if left.len() == 1 { Piece::Wire(left.iter().next().unwrap()) } else { Piece::Unk(left) }
  }
}

fn solve_grid(g: &mut Grid<Piece>) -> bool {
  let mut changed = false;
  for r in 0..g.rows() {
    for c in 0..g.cols() {
      let old = *g.get(r, c).unwrap();
      if let Piece::Unk(set) = old {
        let new = View::sample(g, r, c).infer(&set);
        changed |= new != old;
        *g.get_mut(r, c).unwrap() = new;
      }
    }
  }
  changed
}
fn render(g: &Grid<Piece>) {
  for r in 0..g.rows() {
    for c in 0..g.cols() {
      print!("{}", g.get(r, c).unwrap().to_char());
    }
    println!("")
  }
}

fn grid_value(g: &Grid<Piece>) -> u128 {
  g.indexed_iter().map(|((r, c), p)| p.print_time(r, c)).sum()
}

pub fn part1(input: &str) -> Result<String> {
  let cols = input.lines().next().unwrap().len();
  let cells = input.lines().flat_map(str::chars).map(Piece::from_char).collect();
  let mut grid = Grid::from_vec(cells, cols);
  let mut score = 0;
  while solve_grid(&mut grid) {
    score = grid_value(&grid);
  }
  render(&grid);
  Ok(score.to_string())
}

fn loop_len(g: &Grid<Piece>, r: usize, c: usize) -> Option<usize> {
  let dirs = [Dir::N, Dir::E, Dir::W, Dir::S];
  let mut curpos = (r, c);
  // pick a direction to start moving
  let mut step_dir = match g.get(curpos.0, curpos.1).unwrap().clone() {
    Piece::Wire(w) => dirs.iter().find(|d| w.points(**d)).unwrap(),
    _ => return None,
  };
  let mut len: usize = 0;
  loop {
    curpos = match step_dir {
      Dir::N => (curpos.0 - 1, curpos.1),
      Dir::E => (curpos.0, curpos.1 + 1),
      Dir::W => (curpos.0, curpos.1 - 1),
      Dir::S => (curpos.0 + 1, curpos.1),
    };

    step_dir = match g.get(curpos.0, curpos.1).unwrap().clone() {
      Piece::Wire(w) => dirs.iter().find(|d| w.points(**d) && **d != step_dir.rev()).unwrap(),
      _ => return None,
    };

    len += 1;

    if curpos == (r, c) {
      return Some(len);
    }
  }
}

// return true for contradict
fn contradicts(g: &Grid<Piece>, r: usize, c: usize, w: Wire, desired_loop_size: usize) -> bool {
  let original = g;
  let mut g = g.clone();
  *g.get_mut(r, c).unwrap() = Piece::Wire(w); // guess
  while solve_grid(&mut g) {
    if g.iter().any(|p| matches!(p, Piece::Unk(x) if x.is_empty())) {
      return true;
    }
  }
  for r in 0..g.rows() {
    for c in 0..g.cols() {
      if g.get(r, c) == original.get(r, c) {
        continue;
      }
      if let Some(loop_size) = loop_len(&g, r, c) {
        if loop_size < desired_loop_size {
          return true;
        }
      }
    }
  }

  false
}

fn sweep(g: &mut Grid<Piece>, desired_loop_size: usize) -> bool {
  let mut change = false;

  for r in 0..g.rows() {
    for c in 0..g.cols() {
      if let Piece::Unk(set) = g.get(r, c).unwrap() {
        let keep: EnumSet<Wire> = set.iter().filter(|&w| !contradicts(g, r, c, w, desired_loop_size)).collect();
        if keep != *set {
          *g.get_mut(r, c).unwrap() = Piece::Unk(keep);
          while solve_grid(g) {}
          change = true;
        }
      } else {
        continue;
      }
    }
  }

  change
}

pub fn part2(input: &str) -> Result<String> {
  // part 1 copied
  let cols = input.lines().next().unwrap().len();
  let cells = input.lines().flat_map(str::chars).map(Piece::from_char).collect();
  let mut grid = Grid::from_vec(cells, cols);
  while solve_grid(&mut grid) {}
  let desired_loop_size = grid.rows() * grid.cols()
    - grid
      .iter()
      .map(|p| match p {
        Piece::Obs => 1,
        _ => 0,
      })
      .sum::<usize>();
  // render(&grid);

  // conjecture subroutine:
  //   enforce a piece in the set
  //   collapse adjacent sets
  //   if it results in a loop, throw it out

  // repeat profit???
  while sweep(&mut grid, desired_loop_size) {}

  Ok(grid_value(&grid).to_string())
}

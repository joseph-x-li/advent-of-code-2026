use anyhow::{Result, bail};
use core::panic;
use euclid::{Point2D, Vector2D};
use std::collections::HashMap;

#[derive(Clone)]
enum Ref {
  At {
    point: String,
    loc: Point2D<i32, i32>,
  },
  Between {
    point: String,
    a: String,
    b: String,
  },
  Offset {
    point: String,
    offset: Vector2D<i32, i32>,
    from: String,
  },
}

impl Ref {
  fn parse(line: String) -> Ref {
    match line.split(' ').collect::<Vec<_>>().as_slice() {
      [point, "is", "between", a, "and", b] => Ref::Between {
        point: point.to_string(),
        a: a.to_string(),
        b: b.to_string(),
      },
      [point, "is", "at", loc] => {
        let (x, y) = loc.split_once(',').unwrap();

        Ref::At {
          point: point.to_string(),
          loc: Point2D::new(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()),
        }
      }
      [point, "is", offset, "from", from] => {
        let (x, y) = offset.split_once(',').unwrap();

        Ref::Offset {
          point: point.to_string(),
          offset: Vector2D::new(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap()),
          from: from.to_string(),
        }
      }
      _ => panic!("wtf"),
    }
  }
}
#[derive(Debug)]
struct Map {
  pos: HashMap<String, Point2D<i32, i32>>,
}

impl Map {
  fn apply(&mut self, r: Ref) -> bool {
    match r {
      Ref::At { point, loc } => {
        self.pos.insert(point, loc);
        true
      }
      Ref::Between { point, a, b } => match (
        self.pos.get(point.as_str()),
        self.pos.get(a.as_str()),
        self.pos.get(b.as_str()),
      ) {
        (None, Some(aloc), Some(bloc)) => {
          // a===_===b
          self.pos.insert(point, *aloc + ((*bloc - *aloc) / 2));
          true
        }
        (Some(pointloc), None, Some(bloc)) => {
          // _===p===b
          self.pos.insert(a, *pointloc - (*bloc - *pointloc));
          true
        }
        (Some(pointloc), Some(aloc), None) => {
          // a===p===_
          self.pos.insert(b, *pointloc + (*pointloc - *aloc));
          true
        }
        _ => false,
      },
      Ref::Offset {
        point,
        offset,
        from,
      } => match (self.pos.get(from.as_str()), self.pos.get(point.as_str())) {
        (Some(_), Some(_)) => true,
        (Some(frompos), None) => {
          self.pos.insert(point, *frompos + offset);
          true
        }
        (None, Some(pointpos)) => {
          self.pos.insert(from, *pointpos - offset);
          true
        }
        (None, None) => false,
      },
    }
  }
}

pub fn part1(input: &str) -> Result<String> {
  let mut facts = input
    .lines()
    .map(|l| Ref::parse(l.to_string()))
    .collect::<Vec<Ref>>();

  let mut map = Map {
    pos: HashMap::new(),
  };
  for i in 0..50 {
    let mut next_facts: Vec<Ref> = Vec::new();
    if facts.len() == 0 {
      break;
    } else {
      println!("{i}: {}", facts.len())
    }
    for fact in facts {
      if !map.apply(fact.clone()) {
        next_facts.push(fact)
      }
    }
    facts = next_facts
  }
  let p = map.pos.get("SHOVEL").unwrap();
  Ok(format!("{p:?}"))
}

pub fn part2(input: &str) -> Result<String> {
  let mut facts = input
    .lines()
    .map(|l| Ref::parse(l.to_string()))
    .collect::<Vec<Ref>>();

  let mut map = Map {
    pos: HashMap::new(),
  };
  for i in 0..50 {
    let mut next_facts: Vec<Ref> = Vec::new();
    if facts.len() == 0 {
      break;
    } else {
      println!("{i}: {}", facts.len())
    }
    for fact in facts {
      if !map.apply(fact.clone()) {
        next_facts.push(fact)
      }
    }
    facts = next_facts
  }
  let hwtjg = map.pos.get("HWTJG");
  let bj = map.pos.get("BJ");
  let bj2 = map.pos.get("BKFVR");

  println!("{hwtjg:?}");
  println!("{bj2:?}");
  Ok(format!("{bj:?}"))
}

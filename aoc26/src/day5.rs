use anyhow::Result;
use itertools::Itertools;
use std::collections::HashSet;

#[derive(Clone, Copy)]
enum Opn {
  Mul(usize),
  Div(usize),
  Replace { src: char, dest: char },
  Append(usize),
  Oct,
  Bksp,
}

impl Opn {
  fn apply(curr: usize, o: Opn) -> usize {
    match o {
      Opn::Mul(x) => curr * x,
      Opn::Div(x) => curr / x,
      Opn::Replace { src, dest } => curr
        .to_string()
        .replace(&src.to_string(), &dest.to_string())
        .parse::<usize>()
        .unwrap(),
      Opn::Append(x) => {
        if curr == 0 {
          x
        } else {
          (curr.to_string() + x.to_string().as_str())
            .parse::<usize>()
            .unwrap()
        }
      }
      Opn::Oct => format!("{curr:o}").parse::<usize>().unwrap(),
      Opn::Bksp => {
        let mut curr = curr.to_string();
        curr.pop();

        match curr.as_str() {
          "" => 0,
          x => x.parse::<usize>().unwrap(),
        }
      }
    }
  }
  fn apply_cut(curr: usize, o: Opn) -> usize {
    let result = Opn::apply(curr, o);
    if result.to_string().len() > 4 {
      curr
    } else {
      result
    }
  }
}

pub fn part1(_input: &str) -> Result<String> {
  let operations = vec![
    Opn::Replace {
      src: '0',
      dest: '9',
    },
    Opn::Append(5),
    Opn::Replace {
      src: '1',
      dest: '9',
    },
    Opn::Oct,
    Opn::Mul(7),
    Opn::Bksp,
    Opn::Append(7),
    Opn::Mul(9),
    Opn::Div(3),
  ]
  .into_iter();
  let answer = operations
    .clone()
    .cartesian_product(operations.clone())
    .cartesian_product(operations)
    .into_iter()
    .map(|((a, b), c)| {
      let r = Opn::apply(0, a);
      let r = Opn::apply(r, b);
      let r = Opn::apply(r, c);
      r
    })
    .collect::<HashSet<usize>>()
    .iter()
    .sum::<usize>()
    .to_string();

  Ok(answer)
}

pub fn part2(_input: &str) -> Result<String> {
  let operations = vec![
    Opn::Replace {
      src: '0',
      dest: '9',
    },
    Opn::Append(5),
    Opn::Replace {
      src: '1',
      dest: '9',
    },
    Opn::Oct,
    Opn::Mul(7),
    Opn::Bksp,
    Opn::Append(7),
    Opn::Mul(9),
    Opn::Div(3),
  ];
  let mut findable_nums: HashSet<usize> = HashSet::from([0]);
  loop {
    let old_ct = findable_nums.len();
    println!("{old_ct}");
    findable_nums.extend(
      findable_nums
        .iter()
        .flat_map(|&x| {
          operations
            .iter()
            .map(move |op| Opn::apply_cut(x, op.clone()))
        })
        .collect::<HashSet<usize>>(),
    );
    if findable_nums.len() == old_ct {
      return Ok(findable_nums.iter().sum::<usize>().to_string());
    }
  }
}

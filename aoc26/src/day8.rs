use anyhow::Result;

fn extend(mut e: String, i: usize) -> String {
  let slice: String = e
    .as_str()
    .get((i - 1)..(i + i - 1))
    .unwrap()
    .chars()
    .rev()
    .collect();
  e.push_str(slice.as_str());
  return e;
}

pub fn part1(_input: &str) -> Result<String> {
  let mut seed: String = "qsjdpkmv".to_string();
  let start = 1457;
  let length = 16;
  for i in 1..100 {
    if seed.len() >= (start + length) {
      break;
    }
    seed = extend(seed, i);
  }
  Ok(
    seed
      .as_str()
      .get((start - 1)..(start + length - 1))
      .unwrap()
      .to_string(),
  )
}

pub fn part2(_input: &str) -> Result<String> {
  let mut source: String = "qsjdpkmv".to_string();
  let start: u64 = 1457;
  let length: u64 = 16;
  let B: u64 = 100000000000000;

  let pass_start = start + B;
  let pass_end = start + B + length - 1;
  let mut iters: u64 = 0;
  let mut currlen: u64 = 8;
  let mut source_iters: u64 = 1;
  // loop until dest string would contain password
  loop {
    iters += 1;
    currlen = currlen + iters;
    // extend source if required to, to copy i..2i
    while (iters + iters - 1) > (source.len() as u64) {
      source = extend(source, source_iters as usize);
      source_iters += 1;
    }
    // break when lenth barely covers expected end of password
    if pass_end <= currlen {
      break;
    }
  }
  // find the string that would have gotten copied out of source
  let extension: String = source
    .as_str()
    .get((iters as usize - 1)..(2 * (iters as usize) - 1))
    .unwrap()
    .chars()
    .rev()
    .collect();
  let extension_offset = (currlen - iters) as usize;
  let password = extension
    .as_str()
    .get((pass_start as usize - extension_offset - 1)..(pass_end as usize - extension_offset))
    .unwrap();
  println!(
    "{}, {}, {}, {}, \n{}",
    iters,
    pass_start,
    pass_end,
    source.len(),
    password,
  );

  Ok("asdf".to_string())
}

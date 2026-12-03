use crate::util;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::i32;

struct Count {
    key: i32,
    count: i32,
}

impl Count {
    fn sort(a: &Count, b: &Count) -> Ordering {
        a.count.to_owned().cmp(&b.count)
    }
}

pub fn run() {
    let mut counts: HashMap<i32, i32> = std::collections::HashMap::new();
    let test_case: Vec<i32> = util::get_input(1)
        .split("\n")
        .map(|e| e.parse::<i32>().unwrap())
        .collect();
    for num in test_case {
        let current_count = counts.entry(num).or_insert(0);
        *current_count += 1;
    }
    // get top three counts
    let mut flattened_counts: Vec<Count> = counts
        .iter()
        .map(|(key, count)| Count {
            key: key.clone(),
            count: count.clone(),
        })
        .collect();

    flattened_counts.sort_by(Count::sort);

    flattened_counts.reverse();

    let mut running_mult = 1;
    for i in 0..3 {
        match flattened_counts.get(i) {
            None => panic!("WTF"),
            Some(count) => running_mult *= count.key,
        }
    }

    println!("{}", running_mult)
}

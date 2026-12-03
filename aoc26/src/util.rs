use std::fs::File;
use std::i32;
use std::io::Read;

pub fn get_input(day: i32) -> String {
    let mut buf = String::new();
    let _ = File::open(format!("test/day{}.txt", day))
        .unwrap()
        .read_to_string(&mut buf)
        .unwrap();
    buf
}

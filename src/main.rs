//!
//! Advent of Code 2026
//! https://adventofcode.com/2026
//!

pub mod days;
pub mod util;

const DAYS: &[(usize, fn())] = &[(1, days::day1::main)];

fn main() {
    println!("===== Advent of Code ======");
    for (day, day_fn) in DAYS {
        println!("=== Day {} ===", day);
        day_fn();
    }
}

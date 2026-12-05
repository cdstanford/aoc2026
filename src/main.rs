//!
//! Advent of Code 2026
//! https://adventofcode.com/2026
//!

#![feature(iter_map_windows)]
#![feature(string_into_chars)]

pub mod days;
pub mod util;

const DAYS: &[(usize, fn())] = &[
    (1, days::day1::main),
    (2, days::day2::main),
    (3, days::day3::main),
    (4, days::day4::main),
];

fn main() {
    println!("===== Advent of Code ======");
    for (day, day_fn) in DAYS {
        println!("=== Day {} ===", day);
        day_fn();
    }
}

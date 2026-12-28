//!
//! Advent of Code 2026
//! https://adventofcode.com/2026
//!

#![feature(iter_map_windows)]
#![feature(string_into_chars)]

use clap::Parser;

pub mod days;
pub mod util;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Day to run (optional, otherwise runs all days)
    #[arg(short, long)]
    day: Option<u8>,
}

const DAYS: &[(u8, fn())] = &[
    (1, days::day1::main),
    (2, days::day2::main),
    (3, days::day3::main),
    (4, days::day4::main),
    (5, days::day5::main),
    (6, days::day6::main),
    (7, days::day7::main),
    (8, days::day8::main),
    (9, days::day9::main),
    (10, days::day10::main),
    (11, days::day11::main),
    (12, days::day12::main),
];

fn main() {
    println!("===== Advent of Code ======");

    let args = Args::parse();
    for (day, day_fn) in DAYS {
        if !args.day.is_none() && args.day != Some(*day) {
            continue;
        }
        println!("=== Day {} ===", day);
        day_fn();
    }
}

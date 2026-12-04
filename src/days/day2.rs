//!
//! Day 2
//!

use crate::util;

use std::iter;

#[derive(Debug, Clone, Copy)]
pub struct Color(u8);

impl TryFrom<char> for Color {
    type Error = String;
    fn try_from(c: char) -> Result<Self, String> {
        let n = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => {
                return Err("invalid color".to_string());
            }
        };
        Ok(Self(n))
    }
}

const RED: Color = Color(0);

const N_COLORS: usize = 6;

impl Color {
    fn dist_to(self, other: Color) -> usize {
        let result: u8 = (other.0 + 5 - self.0) % 6 + 1;
        result as usize
    }
}

pub fn solve_part1() -> usize {
    let input = util::get_input_chars_parsed::<Color>("input/day2.txt");

    // using Iterator::map_windows
    // https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map_windows

    let input = iter::once(RED).chain(input);
    input.map_windows(|[x, y]| x.dist_to(*y)).sum()
}

pub fn solve_part2() -> usize {
    let input = util::get_input_chars_parsed::<Color>("input/day2.txt");

    let mut totals = [0; N_COLORS];
    let mut total = 0;
    for color in input {
        totals[color.0 as usize] += 1;
        total += 1;
    }

    // total distance
    // we always move 6 for each color, minus 1 each time we "shift" to the left.
    // we shift at most to the leftmost nonzero total count.
    // (could also just subtract 5, on the puzzle input, it would be equivalent).
    let mut idx = 1;
    while idx < N_COLORS && totals[idx] == 0 {
        idx += 1;
    }
    total * N_COLORS - (N_COLORS - idx)
}

pub fn main() {
    println!("Part 1 answer: {:?}", solve_part1());
    println!("Part 2 answer: {:?}", solve_part2());
}

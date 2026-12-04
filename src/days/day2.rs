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

impl Color {
    fn dist_to(self, other: Color) -> usize {
        let result: u8 = (other.0 + 5 - self.0) % 6 + 1;
        result as usize
    }
}

const RED: Color = Color(0);

pub fn solve_part1(input: impl Iterator<Item = Color>) -> usize {
    // using Iterator::map_windows
    // https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map_windows

    let input = iter::once(RED).chain(input);
    input.map_windows(|[x, y]| x.dist_to(*y)).sum()
}

pub fn main() {
    let input = util::get_input_chars_parsed::<Color>("input/day2.txt");

    println!("Part 1 answer: {:?}", solve_part1(input))
}

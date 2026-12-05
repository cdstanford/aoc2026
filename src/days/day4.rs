//!
//! Day 4
//!

#[derive(Debug, Clone, Copy)]
pub enum MaybeColor {
    Any,
    Color(u8),
}
impl TryFrom<char> for MaybeColor {
    type Error = String;
    fn try_from(c: char) -> Result<Self, String> {
        let x = match c {
            'r' => Self::Color(0),
            'o' => Self::Color(1),
            'y' => Self::Color(2),
            'g' => Self::Color(3),
            'b' => Self::Color(4),
            'v' => Self::Color(5),
            '?' => Self::Any,
            _ => {
                return Err("invalid color".to_string());
            }
        };
        Ok(x)
    }
}

impl MaybeColor {
    // "is compatible with"
    pub fn ok(self, other: Self) -> bool {
        if let Self::Color(x) = self
            && let Self::Color(y) = other
        {
            x == y
        } else {
            true
        }
    }
}

fn is_repeating_with(v: &[MaybeColor], j: usize) -> bool {
    debug_assert!(j > 0);
    let n = v.len();
    for i in 0..(n - j) {
        if !v[i].ok(v[j + i]) {
            return false;
        }
    }
    true
}

pub fn minimum_repeating(v: &[MaybeColor]) -> usize {
    debug_assert!(!v.is_empty());

    // <--- Wrong solution --->
    // O(n^2) algorithm
    // There is probably something faster, but input lines are small
    let n = v.len();
    for j in 1..=n {
        if is_repeating_with(v, j) {
            return j;
        }
    }
    unreachable!()
}

pub fn solve_part1(input: impl Iterator<Item = Vec<MaybeColor>>) -> usize {
    input.map(|v| minimum_repeating(&v)).sum()
}

// pub fn solve_part2() -> usize {
// }

use crate::util;

pub fn main() {
    let input =
        util::get_input_lines_chars_parsed::<MaybeColor>("input/day4.txt");

    println!("Part 1 answer: {}", solve_part1(input));
    // println!("Part 2 answer: {}", solve_part2(&grid));
}

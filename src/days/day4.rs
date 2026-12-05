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

pub fn is_compatible(colors: impl Iterator<Item = MaybeColor>) -> bool {
    let mut current = MaybeColor::Any;
    for c in colors {
        if let MaybeColor::Color(x) = c {
            if let MaybeColor::Color(y) = current
                && x != y
            {
                return false;
            }
            current = c;
        }
    }
    true
}

fn is_repeating_with(v: &[MaybeColor], j: usize) -> bool {
    debug_assert!(j > 0);
    for i in 0..j {
        let colors = v.iter().copied().skip(i).step_by(j);
        if !is_compatible(colors) {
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

#[cfg(test)]
fn parse_str(s: &str) -> Vec<MaybeColor> {
    s.chars().map(|c| c.try_into().expect("parse failed")).collect()
}

#[test]
fn test_minimum_repeating() {
    let v1 = parse_str("rgbrgbrgbr");
    let v2 = parse_str("?rv");
    let v3 = parse_str("o??v???y");
    let v4 = parse_str("??bg?v??");
    let v5 = parse_str("??b?????");
    let v6 = parse_str("???");

    assert_eq!(minimum_repeating(&v1), 3);
    assert_eq!(minimum_repeating(&v2), 2);
    assert_eq!(minimum_repeating(&v3), 5);
    assert_eq!(minimum_repeating(&v4), 4);
    assert_eq!(minimum_repeating(&v5), 1);
    assert_eq!(minimum_repeating(&v6), 1);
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

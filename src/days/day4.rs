//!
//! Day 4:
//! Repeating barcodes
//!

use crate::util;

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

fn is_repeating_with(v: &[MaybeColor], w: usize) -> bool {
    // w = window/cycle size
    debug_assert!(w > 0);
    let mut current = vec![MaybeColor::Any; w];
    for (j, c) in v.iter().copied().enumerate() {
        if let MaybeColor::Color(y) = c {
            let curr = &mut current[j % w];
            if let MaybeColor::Color(x) = *curr
                && x != y
            {
                return false;
            }
            *curr = c;
        }
    }
    true
}

pub fn minimum_repeating(v: &[MaybeColor]) -> usize {
    debug_assert!(!v.is_empty());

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

pub fn solve_part1() -> usize {
    let input =
        util::get_input_lines_chars_parsed::<MaybeColor>("input/day4.txt");

    input.map(|v| minimum_repeating(&v)).sum()
}

pub fn solve_part2() -> usize {
    let input: Vec<MaybeColor> =
        util::get_input_chars_parsed("input/day4.txt").collect();

    minimum_repeating(&input)
}

pub fn main() {
    println!("Part 1 answer: {}", solve_part1());
    println!("Part 2 answer: {}", solve_part2());
}

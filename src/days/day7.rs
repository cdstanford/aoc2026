//!
//! Day 7
//!

use std::str::FromStr;

type Pos = isize;

#[derive(Clone, Debug)]
pub enum Constraint {
    Eq(String, Pos, Pos),
    Rel(String, Pos, Pos, String),
    Between(String, String, String),
}

impl FromStr for Constraint {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        if let Some((s1, s23)) = s.split_once(" is at ") {
            let (s2, s3) = s23.split_once(",").ok_or(())?;
            let x = s2.parse().map_err(|_| ())?;
            let y = s3.parse().map_err(|_| ())?;
            Ok(Self::Eq(s1.to_string(), x, y))
        } else if let Some((s1, s23)) = s.split_once(" is between ") {
            let (s2, s3) = s23.split_once(" and ").ok_or(())?;
            Ok(Self::Between(s1.to_string(), s2.to_string(), s3.to_string()))
        } else if let Some((s1, s234)) = s.split_once(" is ") {
            let (s23, s4) = s234.split_once(" from ").ok_or(())?;
            let (s2, s3) = s23.split_once(",").ok_or(())?;
            let x = s2.parse().map_err(|_| ())?;
            let y = s3.parse().map_err(|_| ())?;
            Ok(Self::Rel(s1.to_string(), x, y, s4.to_string()))
        } else {
            Err(())
        }
    }
}

pub fn solve_part1() -> usize {
    todo!()
}

pub fn solve_part2() -> usize {
    todo!()
}

use crate::util;

pub fn main() {
    for input in util::get_input_lines_parsed::<Constraint>("input/day7.txt") {
        println!("{:?}", input);
    }

    // println!("Part 1 answer: {}", solve_part1());
    // println!("Part 2 answer: {}", solve_part2());
}

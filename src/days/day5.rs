//!
//! Day 5:
//! Microwave buttons
//!

use crate::util;

use std::collections::HashSet;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
pub struct Digit(usize);

impl FromStr for Digit {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        if let Ok(n) = s.parse::<usize>() {
            if n < 10 {
                Ok(Self(n))
            } else {
                Err(format!("Digit too large: {}", n))
            }
        } else {
            Err(format!("failed to parse as digit: {}", s))
        }
    }
}

impl From<Digit> for char {
    fn from(other: Digit) -> char {
        let s = other.0.to_string();
        debug_assert_eq!(s.len(), 1);
        s.chars().next().unwrap()
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Command {
    Append(Digit),
    Multiply(Digit),
    Divide(Digit),
    Sub(Digit, Digit),
    Octal,
    Bksp,
}

impl FromStr for Command {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let result = if s == "oct" {
            Self::Octal
        } else if s == "bksp" {
            Self::Bksp
        } else if let Ok(d) = Digit::from_str(s) {
            Self::Append(d)
        } else if s.contains('*') {
            Self::Multiply(Digit::from_str(&s[1..])?)
        } else if s.contains('/') {
            Self::Divide(Digit::from_str(&s[1..])?)
        } else {
            debug_assert!(s.contains("->"));
            let mut items = s.split("->");
            let s1 = items.next().expect("failed to parse ->");
            let s2 = items.next().expect("failed to parse ->");
            debug_assert_eq!(items.next(), None);
            Self::Sub(Digit::from_str(s1)?, Digit::from_str(s2)?)
        };
        Ok(result)
    }
}

impl Command {
    pub fn exec(&self, n: usize) -> usize {
        match self {
            Self::Append(d) => n * 10 + d.0,
            Self::Multiply(d) => n * d.0,
            Self::Divide(d) => n / d.0,
            Self::Bksp => n / 10,
            Self::Octal => {
                let s = format!("{n:o}");
                s.parse().unwrap()
            }
            Self::Sub(d1, d2) => {
                let ch1: char = (*d1).into();
                let ch2: char = (*d2).into();
                let map_fn = |c| {
                    if c == ch1 { ch2 } else { c }
                };
                let s: String = n.to_string().chars().map(map_fn).collect();
                // println!("DEBUG: {} {} {} {}", n, s, map_fn('0'), map_fn('2'));
                s.parse().unwrap()
            }
        }
    }
}

pub fn run_cmds(cmds: &[&Command]) -> usize {
    let mut n = 0;
    for cmd in cmds {
        // println!("VAL: {n}");
        n = cmd.exec(n);
    }
    n
}

pub fn solve_part1(cmds: &[Command]) -> usize {
    let mut s = HashSet::new();
    for cmd1 in cmds {
        for cmd2 in cmds {
            for cmd3 in cmds {
                let result = run_cmds(&[cmd1, cmd2, cmd3]);
                s.insert(result);
            }
        }
    }
    s.iter().sum()
}

const MAX_DISPLAY: usize = 10_000;

pub fn solve_part2(cmds: &[Command]) -> usize {
    // DFS
    let mut visited = vec![false; MAX_DISPLAY];
    let mut to_visit = vec![0];
    while let Some(n) = to_visit.pop() {
        if n >= MAX_DISPLAY || visited[n] {
            continue;
        }
        visited[n] = true;
        for cmd in cmds {
            to_visit.push(cmd.exec(n));
        }
    }
    visited.iter().enumerate().map(|(n, &b)| if b { n } else { 0 }).sum()
}

pub fn main() {
    let input: String = util::get_input_chars("input/day5.txt").collect();

    let cmds: Vec<Command> = input
        .split(&[' ', '[', ']'])
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().expect("failed to parse"))
        .collect();

    // println!("Commands: {:?}", cmds);

    println!("Part 1 answer: {}", solve_part1(&cmds));
    println!("Part 2 answer: {}", solve_part2(&cmds));
}

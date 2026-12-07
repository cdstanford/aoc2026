//!
//! Day 6
//!

use crate::util;

type LightId = u16;

fn parse_input() -> Vec<(LightId, LightId)> {
    let mut edges = Vec::new();
    for line in util::get_input_lines("input/day6.txt") {
        let (head, tail) = line.split_once('-').expect("parse failed");
        let h = head.parse().expect("parse failed");
        for t in tail.split(',') {
            let t = t.parse().expect("parse failed");
            edges.push((h, t));
        }
    }
    edges
}

pub fn solve_part1(_input: &[(LightId, LightId)]) -> usize {
    todo!()
}

pub fn solve_part2(_input: &[(LightId, LightId)]) -> usize {
    todo!()
}

pub fn main() {
    let input = parse_input();


    println!("Part 1 answer: {}", solve_part1(&input));
    // println!("Part 2 answer: {}", solve_part2());
}

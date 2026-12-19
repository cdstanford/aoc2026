//!
//! Day 8
//!

use std::collections::VecDeque;

use crate::util;

#[derive(Debug, Clone)]
pub struct State {
    seq: VecDeque<char>,
    // Solution that pops off chars from the front, for minimum space
    // Step counter (offset from original sequence)
    offset: usize,
}

impl State {
    pub fn new(seed: &str) -> Self {
        let seq = seed.chars().collect();
        let offset = 0;
        Self { seq, offset }
    }

    pub fn debug(&self) -> String {
        self.seq.iter().collect()
    }

    pub fn curr_prefix(&self, i: usize) -> impl Iterator<Item = char> {
        self.seq.iter().take(i).copied()
    }

    pub fn step(&mut self) {
        self.offset += 1;
        let temp: Vec<_> = self.curr_prefix(self.offset).collect();
        self.seq.extend(temp.into_iter().rev());
        self.seq.pop_front();
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.offset + self.seq.len()
    }

    pub fn get_slice(&self, i: usize, j: usize) -> impl Iterator<Item = char> {
        debug_assert!(i >= self.offset());
        debug_assert!(j < self.len());
        debug_assert!(i <= j);

        self.seq.iter().skip(i - self.offset()).take(j - i).copied()
    }
}

pub fn solve(mut state: State, start_idx: usize, length: usize) -> String {
    while state.len() < start_idx + length {
        // println!("debug: {:?}", state.debug());

        state.step()
    }

    // println!("debug: {:?}", state.debug());

    state.get_slice(start_idx, start_idx + length).collect()
}

const PART2_OFFSET: usize = 100000000000000;

pub fn main() {
    let mut input = util::get_input_lines("input/day8.txt");
    let seed = input.next().unwrap().split(": ").nth(1).unwrap().to_string();
    let start: usize =
        input.next().unwrap().split(": ").nth(1).unwrap().parse().unwrap();
    let start_idx = start - 1;
    let length: usize =
        input.next().unwrap().split(": ").nth(1).unwrap().parse().unwrap();

    // println!("{:?} {:?} {:?}", seed, start, length);

    let state = State::new(&seed);
    println!("Part 1 answer: {}", solve(state.clone(), start_idx, length));
    println!(
        "Part 2 answer: {}",
        solve(state, start_idx + PART2_OFFSET, length)
    );
}

//!
//! Day 8
//!

use crate::util;

#[derive(Debug, Clone)]
pub struct State {
    seq: Vec<char>,
    round: usize,
}

impl State {
    pub fn new(seed: &str) -> Self {
        let seq = seed.chars().collect();
        let round = 0;
        Self { seq, round }
    }

    pub fn debug(&self) -> String {
        self.seq.iter().collect()
    }

    pub fn curr_slice(
        &self,
        i: usize,
        len: usize,
    ) -> impl Iterator<Item = char> {
        self.seq.iter().skip(i).take(len).copied()
    }

    pub fn step(&mut self) {
        self.round += 1;
        let temp: Vec<_> =
            self.curr_slice(self.round - 1, self.round).collect();
        self.seq.extend(temp.into_iter().rev());
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.seq.len()
    }

    pub fn get_slice(
        &mut self,
        i: usize,
        len: usize,
    ) -> impl Iterator<Item = char> {
        while self.len() < i + len {
            // println!("debug: {:?}", state.debug());

            self.step()
        }

        // println!("debug: {:?}", state.debug());

        self.seq.iter().skip(i).take(len).copied()
    }
}

pub fn solve(mut state: State, start_idx: usize, length: usize) -> String {
    state.get_slice(start_idx, length).collect()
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

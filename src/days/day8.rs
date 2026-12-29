//!
//! Day 8:
//! Recursive Thue-Morse like sequence
//!

use crate::util;

#[derive(Debug, Clone)]
pub struct Seed {
    seed: Vec<char>,
}

impl Seed {
    pub fn new(seed: &str) -> Self {
        let seed: Vec<_> = seed.chars().collect();
        Self { seed }
    }

    // Find n such that Triangle(n) <= i < Triangle(n + 1)
    pub fn triangle_sqrt(i: usize) -> usize {
        let mut n = 0;
        let mut triangle_n = 0;
        while triangle_n + n < i {
            n += 1;
            triangle_n += n;
        }
        n
    }

    // Triangle number
    pub fn triangle(n: usize) -> usize {
        n * (n + 1) / 2
    }

    pub fn get(&self, mut i: usize) -> char {
        let l = self.seed.len();
        while i >= l {
            let n = Self::triangle_sqrt(i - l);
            // i is in range [l + T_n, l + T_(n+1))
            // This comes from index range [n, 2n] (n + 1 values)
            // Reversed: x |-> l + T_n + (2n - x) = i
            // x = l + T_n + 2*n - i
            i = Self::triangle(n) + 2 * n + l - i;
        }
        self.seed[i]
    }

    pub fn get_indices(
        &self,
        is: impl Iterator<Item = usize>,
    ) -> impl Iterator<Item = char> {
        (is).map(|i| self.get(i))
    }

    pub fn get_slice(
        &self,
        i: usize,
        len: usize,
    ) -> impl Iterator<Item = char> {
        self.get_indices(i..(i + len))
    }
}

pub fn solve(seed: &Seed, start_idx: usize, length: usize) -> String {
    seed.get_slice(start_idx, length).collect()
}

const PART2_OFFSET: usize = 100000000000000;

pub fn main() {
    let mut input = util::get_input_lines("input/day8.txt");
    let seed = input.next().unwrap().split(": ").nth(1).unwrap().to_string();
    let start: usize =
        input.next().unwrap().split(": ").nth(1).unwrap().parse().unwrap();
    let length: usize =
        input.next().unwrap().split(": ").nth(1).unwrap().parse().unwrap();

    // println!("{:?} {:?} {:?}", seed, start, length);

    let seed = Seed::new(&seed);
    let idx_part1 = start - 1;
    let idx_part2 = idx_part1 + PART2_OFFSET;
    println!("Part 1 answer: {}", solve(&seed, idx_part1, length));
    println!("Part 2 answer: {}", solve(&seed, idx_part2, length));
}

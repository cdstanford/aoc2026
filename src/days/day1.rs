//!
//! Advent of Code 2026
//! Day 1
//!

use super::super::util;

const INT_MAX: usize = 1000;

#[derive(Debug, Clone)]
pub struct TopNCounter<T> {
    n: usize,
    items: Vec<(T, usize)>,
}

impl<T> TopNCounter<T> {
    pub fn new(n: usize) -> Self {
        let items = Vec::new();
        Self { n, items }
    }

    pub fn add(&mut self, item: (T, usize)) {
        self.items.push(item);
        self.items.sort_by(|x1, x2| {
            // reverse ordering
            x2.1.cmp(&x1.1)
        });
        if self.items.len() > self.n {
            self.items.pop();
            debug_assert_eq!(self.items.len(), self.n);
        }
    }

    pub fn results(self) -> Vec<(T, usize)> {
        self.items
    }
}

pub fn main() {
    let nums = util::get_input::<usize>("input/day1.txt");

    /*
        Part 1
    */

    let mut counts = vec![0; INT_MAX];
    for i in nums {
        debug_assert!(i < INT_MAX);
        counts[i] += 1;
    }

    let mut counter = TopNCounter::new(3);
    for (i, count) in counts.iter().copied().enumerate() {
        counter.add((i, count));
    }

    let result = counter.results();
    debug_assert_eq!(result.len(), 3);
    let (i1, _n1) = result[0];
    let (i2, _n2) = result[1];
    let (i3, _n3) = result[2];

    println!("Part 1 answer: {}", i1 * i2 * i3);
}

//!
//! Advent of Code 2026
//!
//! Day 1:
//! 3 most common + 3 least common
//!

use crate::util;

use std::cmp::Ordering;

const INT_MAX: usize = 1000;

#[derive(Debug, Clone)]
pub struct TopNCounter<T, F> {
    n: usize,
    items: Vec<T>,
    cmp: F,
}

impl<T, F> TopNCounter<T, F>
where
    F: Fn(&T, &T) -> Ordering,
{
    pub fn new(n: usize, cmp: F) -> Self {
        let items = Vec::new();
        Self { n, items, cmp }
    }

    pub fn add(&mut self, item: T) {
        self.items.push(item);
        self.items.sort_by(|x1, x2| {
            // reverse ordering
            (self.cmp)(x1, x2).reverse()
        });
        if self.items.len() > self.n {
            self.items.pop();
            debug_assert_eq!(self.items.len(), self.n);
        }
    }

    pub fn results(self) -> Vec<T> {
        self.items
    }
}

pub fn get_top3<T, F, I>(items: I, cmp: F) -> (T, T, T)
where
    I: Iterator<Item = T>,
    F: Fn(&T, &T) -> Ordering,
{
    let mut counter = TopNCounter::new(3, cmp);
    for item in items {
        counter.add(item);
    }

    let results = counter.results();
    assert_eq!(results.len(), 3);
    let mut results = results.into_iter();

    let x1 = results.next().unwrap();
    let x2 = results.next().unwrap();
    let x3 = results.next().unwrap();

    (x1, x2, x3)
}

pub fn solve_part1(items: impl Iterator<Item = (usize, usize)>) -> usize {
    let ((i1, _), (i2, _), (i3, _)) = get_top3(items, |x1, x2| x1.1.cmp(&x2.1));
    i1 * i2 * i3
}

pub fn solve_part2(items: impl Iterator<Item = (usize, usize)>) -> usize {
    let ((i1, _), (i2, _), (i3, _)) = get_top3(items, |x1, x2| x2.1.cmp(&x1.1));
    i1 * i2 * i3
}

pub fn main() {
    let input = util::get_input_lines_parsed::<usize>("input/day1.txt");

    let mut counts = vec![0; INT_MAX];
    for i in input {
        assert!(i < INT_MAX);
        counts[i] += 1;
    }

    let answer1 = solve_part1(counts.iter().copied().enumerate());
    println!("Part 1 answer: {}", answer1);

    let answer2 = solve_part2(
        counts.iter().copied().enumerate().filter(|&(_i, n)| n > 0),
    );
    println!("Part 2 answer: {}", answer2);
}

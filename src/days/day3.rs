// !
// ! Day 3
// !

use crate::util;

#[derive(Debug, Clone, Default)]
pub struct Grid {
    grid: Vec<Vec<bool>>,
}

impl Grid {
    pub fn new() -> Self {
        Default::default()
    }
    pub fn add_row(&mut self, row: Vec<bool>) {
        self.grid.push(row);
    }
    pub fn rows(&self) -> usize {
        self.grid.len()
    }
    pub fn cols(&self) -> usize {
        debug_assert!(!self.grid.is_empty());
        self.grid[0].len()
    }
    pub fn is_square(&self, i: usize, j: usize, s: usize) -> bool {
        self.grid[i][j]
            && self.grid[i][j + s]
            && self.grid[i + s][j]
            && self.grid[i + s][j + s]
    }
}

pub fn solve_part1(grid: &Grid) -> usize {
    let m = grid.rows();
    let n = grid.cols();
    let mut total = 0;
    for i in 0..m {
        for j in 0..n {
            if grid.grid[i][j] {
                let mut s = 1;
                while i + s < m && j + s < n {
                    if grid.is_square(i, j, s) {
                        total += 1;
                    }
                    s += 1;
                }
            }
        }
    }
    total
}

pub fn main() {
    let lines = util::get_input_lines("input/day3.txt");
    let mut grid = Grid::new();
    for line in lines {
        let mut row = Vec::new();
        for char in line.chars() {
            match char {
                '#' => row.push(true),
                '.' => row.push(false),
                _ => panic!("Unexpected input"),
            }
        }
        grid.add_row(row);
    }

    println!("Part 1 answer: {}", solve_part1(&grid));
}

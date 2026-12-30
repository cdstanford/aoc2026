//!
//! Day 9:
//! Closed loop / circuitboard
//!

/*
    Today's prompt has an interesting question - for part 1,
    is it always the case that solving the "local" constraints also solves
    the constraints globally?

    In other words can one have a graph where a certain damaged connection is forced,
    but it is not forced locally by any of its neighbors, but rather by some other information
    far away?

    It is also not clear from the prompt, but I suspect the intention of Part 1 is to solve
    the local constraints only.
*/

use crate::util;

use z3::{Solver, ast::Int};

use std::collections::HashSet;

/*
    Cell and MaybeCell
*/

#[derive(Debug, Clone, Copy)]
pub struct Cell {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl Cell {
    fn new(up: bool, down: bool, left: bool, right: bool) -> Self {
        Self { up, down, left, right }
    }

    fn from_array(arr: [bool; 4]) -> Self {
        Self::new(arr[0], arr[1], arr[2], arr[3])
    }

    pub fn barrier() -> Self {
        Self::new(false, false, false, false)
    }
    fn up_down() -> Self {
        Self::new(true, true, false, false)
    }
    fn up_left() -> Self {
        Self::new(true, false, true, false)
    }
    fn up_right() -> Self {
        Self::new(true, false, false, true)
    }
    fn down_left() -> Self {
        Self::new(false, true, true, false)
    }
    fn down_right() -> Self {
        Self::new(false, true, false, true)
    }
    fn left_right() -> Self {
        Self::new(false, false, true, true)
    }

    pub fn cost(&self) -> usize {
        /*
            | takes 2 microseconds to print.
            - takes 3 microseconds to print.
            F takes 5 microseconds to print.
            7 takes 7 microseconds to print.
            L takes 11 microseconds to print.
            J takes 13 microseconds to print.
        */
        if self.up && self.down {
            2
        } else if self.left && self.right {
            3
        } else if self.down && self.right {
            5
        } else if self.down && self.left {
            7
        } else if self.up && self.right {
            11
        } else if self.up && self.left {
            13
        } else {
            0
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum MaybeCell {
    Any,
    Fixed(Cell),
}

impl MaybeCell {
    pub fn barrier() -> Self {
        Self::Fixed(Cell::barrier())
    }

    pub fn is_any(&self) -> bool {
        matches!(self, Self::Any)
    }

    pub fn up_or(&self, default: bool) -> bool {
        match self {
            Self::Any => default,
            Self::Fixed(cell) => cell.up,
        }
    }
    pub fn down_or(&self, default: bool) -> bool {
        match self {
            Self::Any => default,
            Self::Fixed(cell) => cell.down,
        }
    }
    pub fn left_or(&self, default: bool) -> bool {
        match self {
            Self::Any => default,
            Self::Fixed(cell) => cell.left,
        }
    }
    pub fn right_or(&self, default: bool) -> bool {
        match self {
            Self::Any => default,
            Self::Fixed(cell) => cell.right,
        }
    }

    pub fn cost(&self) -> usize {
        match self {
            Self::Any => 0,
            Self::Fixed(c) => c.cost(),
        }
    }
}

impl TryFrom<char> for MaybeCell {
    type Error = String;
    fn try_from(c: char) -> Result<Self, String> {
        let x = match c {
            '.' => Self::Any,
            '#' => Self::Fixed(Cell::barrier()),
            '|' => Self::Fixed(Cell::up_down()),
            '-' => Self::Fixed(Cell::left_right()),
            'F' => Self::Fixed(Cell::down_right()),
            '7' => Self::Fixed(Cell::down_left()),
            'L' => Self::Fixed(Cell::up_right()),
            'J' => Self::Fixed(Cell::up_left()),
            _ => {
                return Err("invalid color".to_string());
            }
        };
        Ok(x)
    }
}

/*
    Grid of cells
*/

#[derive(Debug, Clone)]
pub struct Grid(Vec<Vec<MaybeCell>>);

impl Grid {
    pub fn rows(&self) -> usize {
        self.0.len()
    }
    pub fn cols(&self) -> usize {
        debug_assert!(!self.0.is_empty());
        self.0[0].len()
    }

    // Return a list of neighbors' coordinates
    pub fn neighbors(&self, i: usize, j: usize) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        if i > 0 {
            result.push((i - 1, j));
        }
        if i < self.rows() - 1 {
            result.push((i + 1, j));
        }
        if j > 0 {
            result.push((i, j - 1));
        }
        if j < self.cols() - 1 {
            result.push((i, j + 1));
        }
        result
    }

    // Specific neighbor cells, returning '#' if needed
    pub fn up(&self, i: usize, j: usize) -> MaybeCell {
        if i > 0 { self.0[i - 1][j] } else { MaybeCell::barrier() }
    }
    pub fn down(&self, i: usize, j: usize) -> MaybeCell {
        if i < self.rows() - 1 {
            self.0[i + 1][j]
        } else {
            MaybeCell::barrier()
        }
    }
    pub fn left(&self, i: usize, j: usize) -> MaybeCell {
        if j > 0 { self.0[i][j - 1] } else { MaybeCell::barrier() }
    }
    pub fn right(&self, i: usize, j: usize) -> MaybeCell {
        if j < self.cols() - 1 {
            self.0[i][j + 1]
        } else {
            MaybeCell::barrier()
        }
    }

    // Return neighbors allowed or forced
    fn neighbors_forced_allowed(
        &self,
        i: usize,
        j: usize,
        default: bool,
    ) -> [bool; 4] {
        [
            self.up(i, j).down_or(default),
            self.down(i, j).up_or(default),
            self.left(i, j).right_or(default),
            self.right(i, j).left_or(default),
        ]
    }

    // Return whether each neighbor (up, down, left, right) is forced; and whether it is allowed
    // following two functions will be:
    // (true, true) is forced, (false, true) if allowed but not forced, (false, false) if disallowed.
    pub fn neighbors_forced(&self, i: usize, j: usize) -> [bool; 4] {
        self.neighbors_forced_allowed(i, j, false)
    }

    pub fn neighbors_allowed(&self, i: usize, j: usize) -> [bool; 4] {
        self.neighbors_forced_allowed(i, j, true)
    }

    pub fn is_forced(&self, i: usize, j: usize) -> Option<Cell> {
        debug_assert!(self.0[i][j].is_any());
        let forced = self.neighbors_forced(i, j);
        let allowed = self.neighbors_allowed(i, j);
        let forced_count = forced.iter().filter(|&&b| b).count();
        let allowed_count = allowed.iter().filter(|&&b| b).count();
        if forced_count >= 2 {
            debug_assert_eq!(forced_count, 2);
            debug_assert!(allowed_count >= 2);
            Some(Cell::from_array(forced))
        } else if allowed_count <= 2 {
            debug_assert_eq!(allowed_count, 2);
            debug_assert!(forced_count < 2);
            Some(Cell::from_array(allowed))
        } else {
            None
        }
    }

    pub fn position_factor(i: usize, j: usize) -> usize {
        i + 1 + 1000 * j
    }

    // Total cost of the grid
    pub fn cost(&self) -> usize {
        let mut cost = 0;
        for (i, row) in self.0.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                cost += cell.cost() * Self::position_factor(i, j)
            }
        }
        cost
    }
}

/*
    Part 1 solution
*/

pub fn solve_part1(grid: &mut Grid) -> usize {
    let mut to_visit = HashSet::new();
    for (i, row) in grid.0.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if cell.is_any() {
                to_visit.insert((i, j));
            }
        }
    }

    // DFS, re-adding cells when a neighbor is forced
    while !to_visit.is_empty() {
        let next = to_visit.iter().next().copied().unwrap();
        to_visit.remove(&next);
        let (i, j) = next;
        if grid.0[i][j].is_any()
            && let Some(c) = grid.is_forced(i, j)
        {
            // Determine cell and add to cost
            grid.0[i][j] = MaybeCell::Fixed(c);
            // Add neighbors to visited queue
            to_visit.extend(grid.neighbors(i, j));
        }
    }

    grid.cost()
}

/*
    Part 2 solution
*/

fn z3_var(i: usize, j: usize) -> Int {
    let s = format!("n_{i}_{j}");
    Int::new_const(s)
}

pub fn solve_part2(grid: &Grid) -> usize {
    let _z3_grid: Vec<Vec<_>> = (0..grid.rows())
        .map(|i| (0..grid.cols()).map(|j| z3_var(i, j)).collect())
        .collect();

    let _solver = Solver::new();

    println!("Asserting constraints ...");
    // for i in 0..grid.rows() {
    //     for j in 0..grid.cols() {
    //         match grid.0[i][j] {
    //             MaybeCell::Any => {
    //                 todo!()
    //             }
    //             MaybeCell::Fixed(_c) => {
    //                 todo!()
    //             }
    //         }
    //     }
    // }

    println!("Solving ...");

    todo!()
}

/*
    Entrypoint
*/

pub fn main() {
    let mut grid = Vec::new();
    for line in util::get_input_lines_chars_parsed("input/day9.txt") {
        grid.push(line);
    }
    let mut grid = Grid(grid);

    println!("Part 1 answer: {}", solve_part1(&mut grid));
    // println!("Part 2 answer: {}", solve_part2(&grid));
}

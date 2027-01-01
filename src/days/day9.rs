//!
//! Day 9:
//! Closed loop / circuitboard
//!
//! Z3: Failed solution (preserved below)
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

use core::fmt;
use std::{collections::HashSet, fmt::Display, iter::Sum};

/*
    Cell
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

    pub fn is_barrier(&self) -> bool {
        !self.up && !self.down && !self.left && !self.right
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

impl Into<char> for Cell {
    fn into(self) -> char {
        if self.up && self.down {
            '|'
        } else if self.left && self.right {
            '-'
        } else if self.down && self.right {
            'F'
        } else if self.down && self.left {
            '7'
        } else if self.up && self.right {
            'L'
        } else if self.up && self.left {
            'J'
        } else {
            '#'
        }
    }
}

/*
    MaybeCell
*/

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

    pub fn is_barrier(&self) -> bool {
        if let Self::Fixed(c) = self { c.is_barrier() } else { false }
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

impl Into<char> for MaybeCell {
    fn into(self) -> char {
        match self {
            Self::Any => '.',
            Self::Fixed(c) => c.into(),
        }
    }
}

impl Display for MaybeCell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c: char = (*self).into();
        write!(f, "{}", c)
    }
}
/*
    Grid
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

    /*
        Neighbors
    */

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

    /*
        Forced function for part 1
    */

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

    /*
        Additional functions for part 2
    */

    // Return neighbors if there are exactly 2 of them
    pub fn two_neighbors(
        &self,
        i: usize,
        j: usize,
    ) -> Option<((usize, usize), (usize, usize))> {
        if let MaybeCell::Fixed(c) = self.0[i][j]
            && !c.is_barrier()
        {
            let mut result = Vec::new();
            if c.up {
                result.push((i - 1, j));
            }
            if c.down {
                result.push((i + 1, j));
            }
            if c.left {
                result.push((i, j - 1));
            }
            if c.right {
                result.push((i, j + 1));
            }
            debug_assert_eq!(result.len(), 2);
            Some((result[0], result[1]))
        } else {
            None
        }
    }

    pub fn is_barrier(&self, i: usize, j: usize) -> bool {
        self.0[i][j].is_barrier()
    }

    pub fn count_non_barriers(&self) -> usize {
        self.0.iter().flat_map(|v| v.iter().filter(|x| !x.is_barrier())).count()
    }

    /*
        Cost
    */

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

impl Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.0.iter() {
            for x in row.iter() {
                write!(f, "{}", x)?;
            }
            writeln!(f)?;
        }
        Ok(())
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

pub fn solve_part2(_grid: &mut Grid) -> usize {
    todo!()

    // let z3_grid: Vec<Vec<_>> = (0..grid.rows())
    //     .map(|i| (0..grid.cols()).map(|j| z3_var(i, j)).collect())
    //     .collect();

    // let solver = Solver::new();

    // let loop_size = grid.count_non_barriers() as Count;

    // println!("Asserting constraints ...");
    // for i in 0..grid.rows() {
    //     for j in 0..grid.cols() {
    //         let n = &z3_grid[i][j];
    //         if grid.is_barrier(i, j) {
    //             solver.assert(n.eq(-2));
    //         } else if i == 0 && j == 0 {
    //             // hard code the top-left and 1-down from it as (0, L)
    //             // where L is the loop size, so we don't worry about mod arithmetic
    //             solver.assert(n.eq(0));
    //         } else if i == 1 && j == 0 {
    //             solver.assert(n.eq(loop_size - 1))
    //         } else {
    //             solver.assert(in_range(n, loop_size));
    //             if let Some(((i1, j1), (i2, j2))) = grid.two_neighbors(i, j) {
    //                 let n1 = &z3_grid[i1][j1];
    //                 let n2 = &z3_grid[i2][j2];
    //                 solver.assert(two_adjacent(n, &[n1, n2]));
    //             }
    //             let neighbors = grid.neighbors(i, j);
    //             let ns: Vec<&Int> = neighbors
    //                 .into_iter()
    //                 .map(|(i_other, j_other)| &z3_grid[i_other][j_other])
    //                 .collect();
    //             solver.assert(two_adjacent(n, &ns))
    //         }
    //     }
    // }

    // println!("Solving ...");

    // // println!("constraints: {:?}", solver.get_assertions());

    // let solution: Vec<Vec<Val>> =
    //     z3_util::z3_get_solution(solver, &z3_grid, |solution| {
    //         solution
    //             .into_iter()
    //             .map(|v| {
    //                 v.into_iter()
    //                     .map(|x| Int::as_i64(&x).expect("non-ground solution"))
    //                     .collect()
    //             })
    //             .collect()
    //     })
    //     .expect("no solution found");

    // // println!("{:?}", solution);

    // println!("Converting back to grid ...");

    // for (i, row) in solution.iter().enumerate() {
    //     for (j, &n) in row.iter().enumerate() {
    //         if n == -2 {
    //             debug_assert!(grid.0[i][j].is_barrier());
    //             continue;
    //         }

    //         let up =
    //             i > 0 && adjacent_mod_plain(n, solution[i - 1][j], loop_size);
    //         let down = (i < grid.rows() - 1)
    //             && adjacent_mod_plain(n, solution[i + 1][j], loop_size);
    //         let left =
    //             j > 0 && adjacent_mod_plain(n, solution[i][j - 1], loop_size);
    //         let right = (j < grid.cols() - 1)
    //             && adjacent_mod_plain(n, solution[i][j + 1], loop_size);

    //         debug_assert_eq!(
    //             [up, down, left, right].iter().filter(|&&b| b).count(),
    //             2
    //         );
    //         let c = Cell::new(up, down, left, right);
    //         let c = MaybeCell::Fixed(c);
    //         grid.0[i][j] = c;
    //     }
    // }

    // println!("{}", grid);

    // grid.cost()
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
    println!("Part 2 answer: {}", solve_part2(&mut grid));

    // Preserved Z3 solution
    // (>= 24 hours)
    // println!("Part 2 answer: {}", solve_part2_z3(&mut grid));
}

/*
    =======================================

    Z3 solution for part 2 preserved below

    This operates in a single query.
    It did not seem to terminate within around 24 hours.
*/

use crate::z3_util;

use z3::{
    Solver,
    ast::{Bool, Int},
};

type Count = u64;
type Val = i64;

fn z3_var(i: usize, j: usize) -> Int {
    let s = format!("n_{i}_{j}");
    Int::new_const(s)
}

// return the number of bools that are true
fn count_bools(bs: impl Iterator<Item = Bool>) -> Int {
    let one = Int::from(1);
    let zero = Int::from(0);
    Int::sum(bs.map(|b| b.ite(&one, &zero)))
}

// return true if exactly one bool is true
fn exactly_one(bs: impl Iterator<Item = Bool>) -> Bool {
    count_bools(bs).eq(1)
}

// return true if all bools are false
fn none(bs: impl Iterator<Item = Bool>) -> Bool {
    count_bools(bs).eq(0)
}

// return true if exactly two adjacent numbers are adjacent and distinct
// e.g. for n = 5, exactly one 4 and one 6.
fn two_adjacent(n: &Int, ns: &[&Int]) -> Bool {
    // println!("two consecutive: {}, {:?} (mod {})", n, ns, modulo);
    Bool::and(&[
        exactly_one(ns.iter().map(|&n_other| n_other.eq(n + 1))),
        exactly_one(ns.iter().map(|&n_other| n_other.eq(n - 1))),
        none(ns.iter().map(|&n_other| n_other.eq(n))),
    ])
}

// return true if n is in range [0, modulo)
fn in_range(n: &Int, modulo: Count) -> Bool {
    Bool::and(&[n.ge(0), n.lt(modulo)])
}

// plain integer version to extract result:
// consecutive mod `modulo`
fn adjacent_mod_plain(n1: Val, n2: Val, modulo: Count) -> bool {
    let modulo = modulo as Val;
    n1 == (n2 + 1) % modulo || n2 == (n1 + 1) % modulo
}

pub fn solve_part2_z3(grid: &mut Grid) -> usize {
    let z3_grid: Vec<Vec<_>> = (0..grid.rows())
        .map(|i| (0..grid.cols()).map(|j| z3_var(i, j)).collect())
        .collect();

    let solver = Solver::new();

    let loop_size = grid.count_non_barriers() as Count;

    println!("Asserting constraints ...");
    for i in 0..grid.rows() {
        for j in 0..grid.cols() {
            let n = &z3_grid[i][j];
            if grid.is_barrier(i, j) {
                solver.assert(n.eq(-2));
            } else if i == 0 && j == 0 {
                // hard code the top-left and 1-down from it as (0, L)
                // where L is the loop size, so we don't worry about mod arithmetic
                solver.assert(n.eq(0));
            } else if i == 1 && j == 0 {
                solver.assert(n.eq(loop_size - 1))
            } else {
                solver.assert(in_range(n, loop_size));
                if let Some(((i1, j1), (i2, j2))) = grid.two_neighbors(i, j) {
                    let n1 = &z3_grid[i1][j1];
                    let n2 = &z3_grid[i2][j2];
                    solver.assert(two_adjacent(n, &[n1, n2]));
                }
                let neighbors = grid.neighbors(i, j);
                let ns: Vec<&Int> = neighbors
                    .into_iter()
                    .map(|(i_other, j_other)| &z3_grid[i_other][j_other])
                    .collect();
                solver.assert(two_adjacent(n, &ns))
            }
        }
    }

    println!("Solving ...");

    // println!("constraints: {:?}", solver.get_assertions());

    let solution: Vec<Vec<Val>> =
        z3_util::z3_get_solution(solver, &z3_grid, |solution| {
            solution
                .into_iter()
                .map(|v| {
                    v.into_iter()
                        .map(|x| Int::as_i64(&x).expect("non-ground solution"))
                        .collect()
                })
                .collect()
        })
        .expect("no solution found");

    // println!("{:?}", solution);

    println!("Converting back to grid ...");

    for (i, row) in solution.iter().enumerate() {
        for (j, &n) in row.iter().enumerate() {
            if n == -2 {
                debug_assert!(grid.0[i][j].is_barrier());
                continue;
            }

            let up =
                i > 0 && adjacent_mod_plain(n, solution[i - 1][j], loop_size);
            let down = (i < grid.rows() - 1)
                && adjacent_mod_plain(n, solution[i + 1][j], loop_size);
            let left =
                j > 0 && adjacent_mod_plain(n, solution[i][j - 1], loop_size);
            let right = (j < grid.cols() - 1)
                && adjacent_mod_plain(n, solution[i][j + 1], loop_size);

            debug_assert_eq!(
                [up, down, left, right].iter().filter(|&&b| b).count(),
                2
            );
            let c = Cell::new(up, down, left, right);
            let c = MaybeCell::Fixed(c);
            grid.0[i][j] = c;
        }
    }

    println!("{}", grid);

    grid.cost()
}

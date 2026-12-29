//!
//! Day 11
//!

/*
    Parsing
*/

use crate::util;

use z3::{
    SatResult, Solver,
    ast::{Bool, Int},
};

use core::fmt;
use std::{
    fmt::Display,
    io::{self, Write},
    str::FromStr,
};

pub const DEBUG_PROGRESS: bool = false;

/*
    Z3 util
*/

pub fn z3_enumerate_solutions(
    solver: Solver,
    vars: &[Int],
) -> impl Iterator<Item = Vec<Val>> {
    let result = match solver.check() {
        SatResult::Sat => Some(solver.solutions(vars, true).map(|solution| {
            // println!("solution found: {:?}", solution);

            solution
                .iter()
                .map(|x| Int::as_i64(x).expect("non-ground solution"))
                .collect()
        })),
        SatResult::Unsat => {
            // panic!("Z3: no solution found (unsat)");
            None
        }
        SatResult::Unknown => {
            panic!("Z3: no solution found (unknown)");
        }
    };
    result.into_iter().flatten()
}

pub fn z3_get_solution(solver: Solver, vars: &[Int]) -> Option<Vec<Val>> {
    match solver.check() {
        SatResult::Sat => {
            let solution = solver
                .solutions(vars, true)
                .next()
                .expect("error: sat but no model");
            let solution = solution
                .iter()
                .map(|x| Int::as_i64(x).expect("non-ground solution"))
                .collect();
            Some(solution)
        }
        SatResult::Unsat => None,
        SatResult::Unknown => {
            panic!("Z3: no solution found (unknown)");
        }
    }
}

pub fn z3_check_unwrap(solver: &Solver) -> bool {
    match solver.check() {
        SatResult::Sat => true,
        SatResult::Unsat => false,
        SatResult::Unknown => {
            panic!("Z3: unable to solve (unknown)");
        }
    }
}

/*
    Misc. util
*/

fn half_open_range_len(a: Val, b: Val) -> u128 {
    debug_assert!(a <= b);
    ((b as i128) - (a as i128)) as u128
}

/*
    Command abstraction
*/

type Val = i64;

#[derive(Debug, Clone)]
pub enum Command {
    Add(Val),
    SubFrom(Val),
    IfGreater(Val, Box<Command>),
    IfLess(Val, Box<Command>),
}

impl FromStr for Command {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        let result = if let Some((s1, s23)) = s.rsplit_once(" if ") {
            let comm = Box::new(s1.parse()?);
            if let Some((s2, s3)) = s23.split_once(" > ") {
                debug_assert_eq!(s2, "acc");
                let v = s3.parse().expect("failed to parse");
                Command::IfGreater(v, comm)
            } else if let Some((s2, s3)) = s23.split_once(" < ") {
                debug_assert_eq!(s2, "acc");
                let v = s3.parse().expect("failed to parse");
                Command::IfLess(v, comm)
            } else {
                panic!("failed to parse");
            }
        } else if let Some((s1, s2)) = s.split_once("acc = acc + ") {
            debug_assert_eq!(s1, "");
            let v = s2.parse().expect("failed to parse");
            Command::Add(v)
        } else if let Some((s1, s23)) = s.split_once("acc = ") {
            if let Some((s2, s3)) = s23.split_once(" - acc") {
                debug_assert_eq!(s1, "");
                debug_assert_eq!(s3, "");
                let v = s2.parse().expect("failed to parse");
                Command::SubFrom(v)
            } else {
                panic!("failed to parse");
            }
        } else {
            panic!("failed to parse");
        };
        Ok(result)
    }
}

impl Command {
    pub fn eval_fwd(&self, acc: Val) -> Val {
        match self {
            Self::Add(v) => acc + v,
            Self::SubFrom(v) => v - acc,
            Self::IfGreater(v, comm) => {
                if acc > *v {
                    comm.eval_fwd(acc)
                } else {
                    acc
                }
            }
            Self::IfLess(v, comm) => {
                if acc < *v {
                    comm.eval_fwd(acc)
                } else {
                    acc
                }
            }
        }
    }

    pub fn eval_back(&self, s: SolutionSet) -> SolutionSet {
        match self {
            Self::Add(v) => s.shift_by(-v),
            Self::SubFrom(v) => s.negate().shift_by(*v),
            Self::IfGreater(v, comm) => {
                let s_left = s.clone().truncate_left(*v);
                let s_right = comm.eval_back(s).truncate_right(v + 1);
                s_left.union(s_right)
            }
            Self::IfLess(v, comm) => {
                let s_left = comm.eval_back(s.clone()).truncate_left(v - 1);
                let s_right = s.truncate_right(*v);
                s_left.union(s_right)
            }
        }
    }

    pub fn eval_fwd_z3(&self, acc: Int) -> Int {
        match self {
            Self::Add(v) => acc + Int::from_i64(*v),
            Self::SubFrom(v) => Int::from_i64(*v) - acc,
            Self::IfGreater(v, comm) => {
                let body = comm.eval_fwd_z3(acc.clone());
                acc.gt(*v).ite(&body, &acc)
            }
            Self::IfLess(v, comm) => {
                let body = comm.eval_fwd_z3(acc.clone());
                acc.lt(*v).ite(&body, &acc)
            }
        }
    }

    // Calculate f^(-1)({S}), where S is given by constraints
    // This can be done easily directly, below uses Z3 to solve for the
    // interval set
    pub fn eval_back_z3_list(
        self_list: &[Self],
        constraints: SolutionSet,
    ) -> SolutionSet {
        let acc_before = Int::new_const("acc_before");

        // print!("    Asserting constraints...");

        // Eval at acc1 and acc2, adjacent values
        let mut acc1 = acc_before.clone();
        let mut acc2 = acc_before.clone() + 1;
        for self_elem in self_list.iter() {
            acc1 = self_elem.eval_fwd_z3(acc1);
            acc2 = self_elem.eval_fwd_z3(acc2);
        }

        let constraint1 = constraints.eval_z3(acc1);
        let constraint2 = constraints.eval_z3(acc2);

        // println!("    Assertions: {}, {}", constraint1, constraint2);

        // Solve for constraint1 && !constraint2, or !constraint1 && constraint2, to find endpoints.
        let solver = Solver::new();
        solver.assert(constraint1.xor(constraint2));

        // print!(" Enumerating solutions...");
        let mut total = 0;
        let solutions: Vec<_> = z3_enumerate_solutions(solver, &[acc_before])
            .map(|solution| {
                debug_assert_eq!(solution.len(), 1);
                if DEBUG_PROGRESS {
                    total += 1;
                    print!(
                        "\r    ---> TOTAL: {} | Interval endpoint found: {}",
                        total, solution[0]
                    );
                    io::stdout().flush().expect("flush failed");
                }
                solution[0]
            })
            .collect();
        if DEBUG_PROGRESS {
            println!();
            println!("    Found {} solutions. Sorting...", solutions.len());
        }

        // Sort and collect intervals as new Z3 constraint
        SolutionSet::new(solutions)
    }
}

/*
    Solution set abstraction
*/

#[derive(Debug, Clone)]
pub struct SolutionSet {
    endpoints: Vec<Val>,
}

impl SolutionSet {
    /*
        Constructors
    */

    pub fn new(mut endpoints: Vec<Val>) -> Self {
        debug_assert_eq!(endpoints.len() % 2, 0);
        endpoints.sort();
        Self { endpoints }
    }

    pub fn new_singleton(v: Val) -> Self {
        Self::new(vec![v - 1, v])
    }

    /*
        Operations supported
    */

    // map x -> x + v
    pub fn shift_by(self, v: Val) -> Self {
        // print!("    called shift_by({}, {})", self, v);
        let endpoints: Vec<_> =
            self.endpoints.into_iter().map(|x| x + v).collect();
        // println!(" = {}", Self { endpoints: endpoints.clone() });
        Self { endpoints }
    }

    // map x -> -x
    pub fn negate(self) -> Self {
        // print!("    called negate({})", self);
        let endpoints: Vec<_> =
            self.endpoints.into_iter().rev().map(|x| -(x + 1)).collect();
        // println!(" = {}", Self { endpoints: endpoints.clone() });
        Self { endpoints }
    }

    // truncate to <= v
    pub fn truncate_left(self, v: Val) -> Self {
        // print!("    called truncate_left({}, {})", self, v);
        let mut endpoints = self.endpoints;
        let mut i = 0;
        while i < endpoints.len() && endpoints[i] < v {
            // endpoint v[i] is included
            // check endpoint v[i + 1]
            if endpoints[i + 1] > v {
                endpoints[i + 1] = v;
                endpoints.truncate(i + 2);
                // println!(" = {}", Self { endpoints: endpoints.clone() });
                return Self { endpoints };
            }

            i += 2;
        }

        // i = endpoints.len() or endpoints[i] is out of range
        endpoints.truncate(i);
        // println!(" = {}", Self { endpoints: endpoints.clone() });
        Self { endpoints }
    }

    // truncate to >= v
    pub fn truncate_right(self, v: Val) -> Self {
        // print!("    called truncate_right({}, {})", self, v);
        let mut endpoints = self.endpoints;
        let mut i = endpoints.len();
        while i > 0 && endpoints[i - 1] >= v {
            // endpoint v[i - 1] is included
            // check endpoint v[i - 2]
            if endpoints[i - 2] < v - 1 {
                endpoints[i - 2] = v - 1;
                // memory allocation :-(
                endpoints = endpoints.split_off(i - 2);
                // println!(" = {}", Self { endpoints: endpoints.clone() });
                return Self { endpoints };
            }

            i -= 2;
        }

        // i = 0 or endpoints[i - 1] is out of range
        if i > 0 {
            endpoints = endpoints.split_off(i);
        }
        // println!(" = {}", Self { endpoints: endpoints.clone() });
        Self { endpoints }
    }

    // union
    pub fn union(self, other: Self) -> Self {
        // println!("    called union({}, {})", self, other);
        let mut endpoints = Vec::new();
        let mut endpoints1 = self.endpoints.into_iter().peekable();
        let mut endpoints2 = other.endpoints.into_iter().peekable();

        let mut pending_a = None;
        let mut pending_b = None;
        while let Some(&a1) = endpoints1.peek()
            && let Some(&a2) = endpoints2.peek()
        {
            // dbg!(a1, a2, pending_a, pending_b);
            // reorder so that a1 is before a2
            if a1 > a2 {
                std::mem::swap(&mut endpoints1, &mut endpoints2);
            }
            let a1 = endpoints1.next().unwrap();
            let b1 = endpoints1.next().unwrap();

            // if exists a pending interval
            // check and update it if the current interval overlaps
            if let Some(a) = pending_a {
                let b = pending_b.unwrap();
                if b < a1 {
                    // a < b < a1 < b1
                    // pending interval can be closed
                    endpoints.push(a);
                    endpoints.push(b);
                    pending_a = Some(a1);
                    pending_b = Some(b1);
                } else {
                    // a <= a1 <= b
                    // intervals can be unioned:
                    // update pending interval to max of b and b1
                    pending_b = Some(std::cmp::max(b, b1));
                }
            } else {
                // else - set to pending
                debug_assert!(pending_b.is_none());
                pending_a = Some(a1);
                pending_b = Some(b1);
            }
        }
        if endpoints1.peek().is_none() {
            // swap
            std::mem::swap(&mut endpoints1, &mut endpoints2);
        }
        debug_assert!(endpoints2.peek().is_none());
        drop(endpoints2);
        while let Some(a) = pending_a {
            let b = pending_b.unwrap();
            if let Some(&a1) = endpoints1.peek() {
                if b < a1 {
                    // a < b < a1 < b1
                    // pending interval can be closed
                    endpoints.push(a);
                    endpoints.push(b);
                    pending_a = None;
                    pending_b = None;
                } else {
                    // a <= a1 <= b
                    // intervals can be unioned:
                    // update pending interval to max of b and b1
                    let _a1 = endpoints1.next().unwrap();
                    let b1 = endpoints1.next().unwrap();
                    pending_b = Some(std::cmp::max(b, b1));
                }
            } else {
                endpoints.push(a);
                endpoints.push(b);
                pending_a = None;
                pending_b = None;
            }
        }
        for x1 in endpoints1 {
            endpoints.push(x1);
        }
        // println!("        ... = {}", Self { endpoints: endpoints.clone() });
        Self { endpoints }
    }

    /*
        Iterator and evaluation
    */

    pub fn intervals(&self) -> impl Iterator<Item = &[Val; 2]> {
        self.endpoints.as_chunks().0.iter()
    }

    pub fn eval_z3(&self, z3_var: Int) -> Bool {
        let v: Vec<_> = self
            .intervals()
            .map(|&[a, b]| Bool::and(&[z3_var.gt(a), z3_var.le(b)]))
            .collect();
        Bool::or(&v)
    }

    pub fn count(&self) -> u128 {
        self.intervals().map(|&[a, b]| half_open_range_len(a, b)).sum()
    }
}

impl Display for SolutionSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut iter = self.endpoints.iter();
        let mut first = true;
        while let Some(a) = iter.next() {
            if !first {
                write!(f, " U ")?;
            }
            first = true;
            let b = iter.next().unwrap();
            write!(f, "({},{}]", a, b)?;
        }
        Ok(())
    }
}

/*
    Part 1 solution
*/

pub fn solve_part1_z3(commands: &[Command]) -> Val {
    let start = Int::from_i64(2026);
    let end = Int::new_const("acc_final");
    let solve_for = vec![end.clone()];

    let mut acc = start;
    for command in commands {
        // println!("{:?}", command);
        acc = command.eval_fwd_z3(acc);
    }

    let solver = Solver::new();
    solver.assert(acc.eq(end));

    z3_enumerate_solutions(solver, &solve_for)
        .map(|solution| {
            debug_assert_eq!(solution.len(), 1);
            solution[0]
        })
        .next()
        .unwrap()
}

pub fn solve_part1(commands: &[Command]) -> Val {
    let mut acc = 2026;
    for command in commands {
        // println!("{:?}", command);
        acc = command.eval_fwd(acc);
    }

    acc
}

/*
    Part 2 solution
*/

/*
    Utility solver for part 2

    For a base constraint q, and an accumulation of constraints p, checks simultaneously
    if p implies q - or if p implies NOT q.
*/

// // Custom struct for a solver pair:
// // true solver has asserted Q, false solver has asserted not Q
// pub struct SolverPair {
//     true_solver: Solver,
//     false_solver: Solver,
//     depth: u32,
// }

// impl SolverPair {
//     fn new_for(constraint: Bool) -> Self {
//         let true_solver = Solver::new();
//         let false_solver = Solver::new();
//         false_solver.assert(Bool::not(&constraint));
//         true_solver.assert(constraint);
//         let depth = 0;
//         Self { true_solver, false_solver, depth }
//     }

//     fn pop_to_depth(&mut self, depth: u32) {
//         // println!("    SOLVER: setting depth {:?}", depth);

//         debug_assert!(depth <= self.depth);
//         if depth < self.depth {
//             self.true_solver.pop(self.depth - depth).expect("solver failed");
//             self.false_solver.pop(self.depth - depth).expect("solver failed");
//             self.depth = depth;
//         }
//     }

//     fn push(&mut self, formula: Bool) {
//         // println!("    SOLVER: pushing {:?}", formula);

//         self.true_solver.push();
//         self.false_solver.push();
//         self.true_solver.assert(formula.clone());
//         self.false_solver.assert(formula);
//         self.depth += 1;
//     }

//     /*
//         Return: bool for if p forces q, bool for if p forces not q.
//         Panic on UNKNOWN.
//     */
//     fn check_forces(&self) -> (bool, bool) {
//         // println!(
//         //     "    SOLVER: checking with true assumptions {:?} false assumptions {:?}",
//         //     self.true_solver.get_assertions(),
//         //     self.true_solver.get_assertions(),
//         // );

//         let implies_true = !z3_check_unwrap(&self.false_solver); // p && !q
//         let implies_false = !z3_check_unwrap(&self.true_solver); // p && q
//         (implies_true, implies_false)
//     }
// }

/*
    Model counting for part 2

    === Complexity analysis ===

    Approaches:

    1. Naive approach: query Z3 each time and count total models.
    This is O(M) queries to Z3 where M is the size of the solution set.
    With M ~ 100T, this is highly intractable.

    2. Interval binary search:
    This was
    O(I * log N) queries to Z3,
    where I is the number of intervals and N is the size of solution space.
    With I ~ 100K and N ~ 100T, this leads to intractability (about ~5 days at 0.1 s/query).

    3. Interval endpoint search
    We solve for the endpoints of the intervals, then add them up.
    This is O(I) queries to Z3, which would be about ~3 hours at 0.1 s/query.
    Not fast, but relatively tractable by SMT standards.

    4. Interval solving
    Solve for all intervals simultaneously,
    this involves creating a large number of variables.
    We don't know I up front, so still have to binary search to find I.
    This is O(log N) queries to Z3 of size
    O(I * S) each, where S is the input size.

    5. Interval solving, one command at a time
    Backwards eval the command, reduce to a set of intervals using Z3.
    This is O(S * I) queries, but each hopefully simpler.
*/

// solve for: start
pub fn solve_part2_z3(commands: &[Command]) -> u128 {
    // ----- Approach #5 -----

    let mut solution = SolutionSet::new_singleton(2026);
    let mut total = 0;
    const CHUNK_SIZE: usize = 10;
    for command_list in commands.chunks(CHUNK_SIZE).rev() {
        if DEBUG_PROGRESS {
            println!(
                "{} of {} solved | Solution set: {} | Back evaluating: {:?}",
                total,
                commands.len(),
                solution,
                command_list
            );
            total += CHUNK_SIZE;
            // println!("Solution set: {}", solution);
        }
        solution = Command::eval_back_z3_list(command_list, solution)
    }

    solution.count()
}

pub fn solve_part2(commands: &[Command]) -> u128 {
    let mut solution = SolutionSet::new_singleton(2026);
    let mut total = 0;
    for command in commands.iter().rev() {
        if DEBUG_PROGRESS {
            println!(
                "{} of {} solved | Solution set: {} | Back evaluating: {:?}",
                total,
                commands.len(),
                solution,
                command
            );
            total += 1;
        }
        solution = Command::eval_back(command, solution)
    }

    solution.count()
}

// Vars used for some approaches
// let start = Int::new_const("acc");
// let solve_for = Int::new_const("acc");
// let end = Int::from_i64(2026);

// ----- Approach #4 -----
// Min and max interval to search for
// (placeholders)
// const MIN_I: usize = 0;
// const MAX_I: usize = 1000;
// const ENDPOINTS: usize = 10_000;

// println!("Creating variables...");

// let mut endpoints_a = Vec::new();
// let mut endpoints_b = Vec::new();
// let mut acc_a = Vec::new();
// let mut acc_b = Vec::new();
// for i in 0..ENDPOINTS {
//     endpoints_a.push(Int::fresh_const("a"));
//     endpoints_b.push(&endpoints_a[i] + 1);
//     acc_a.push(endpoints_a[i].clone());
//     acc_b.push(endpoints_b[i].clone());
// }

// println!("Evaluating commands...");

// for command in commands {
//     // println!("{:?}", command);
//     for acc in acc_a.iter_mut() {
//         *acc = command.eval_fwd_z3(acc.clone());
//     }
//     for acc in acc_b.iter_mut() {
//         *acc = command.eval_fwd_z3(acc.clone());
//     }
// }

// println!("Adding constraints...");

// let solver = Solver::new();
// // Assert: All a, a + 1 are interval boundaries (left or right endpoints)
// for (a, b) in acc_a.iter().zip(acc_b.iter()) {
//     let case_a = a.eq(&end);
//     let case_b = b.eq(&end);
//     solver.assert(case_a.xor(case_b));
// }
// // Assert: all a in increasing order
// debug_assert!(!endpoints_a.is_empty());
// for i in 0..(endpoints_a.len() - 1) {
//     solver.assert(endpoints_a[i].lt(&endpoints_a[i + 1]));
// }

// println!("Solving...");

// match z3_get_solution(solver, &endpoints_a) {
//     Some(v) => {
//         debug_assert_eq!(v.len(), ENDPOINTS);
//         debug_assert!(v.is_sorted());
//         debug_assert_eq!(v.len() % 2, 0);
//         v.as_chunks()
//             .0
//             .iter()
//             .map(|&[a, b]| half_open_range_len(a, b))
//             .sum()
//     }
//     None => {
//         println!("No solution found");
//         0
//     }
// }

// ----- Approach #3 -----

// // Eval at acc1 and acc2, adjacent values
// let mut acc1 = start.clone();
// let mut acc2 = start.clone() + 1;
// for command in commands {
//     // println!("{:?}", command);
//     acc1 = command.eval_fwd_z3(acc1);
//     acc2 = command.eval_fwd_z3(acc2);
// }

// let constraint1 = acc1.eq(end.clone());
// let constraint2 = acc2.eq(end);

// // Solve for constraint1 && !constraint2, or !constraint1 && constraint2, to find endpoints.

// let solver = Solver::new();
// solver.assert(constraint1.xor(constraint2));
// println!("Enumerating solutions...");
// let mut total = 0;
// let mut solutions: Vec<_> = z3_enumerate_solutions(solver, &[start])
//     .map(|solution| {
//         debug_assert_eq!(solution.len(), 1);
//         if DEBUG_PROGRESS {
//             total += 1;
//             println!(
//                 "Interval endpoint found: {} | Total: {}",
//                 solution[0], total
//             )
//         }
//         solution[0]
//     })
//     .collect();
// println!("Sorting...");
// solutions.sort();
// println!("Summing intervals...");
// debug_assert_eq!(solutions.len() % 2, 0);
// solutions
//     .as_chunks()
//     .0
//     .iter()
//     .map(|&[a, b]| half_open_range_len(a, b))
//     .sum()

// ----- Approach #2 -----

// // dbg!(solver.get_assertions());

// let mut found_solutions: u128 = 0;

// // Progress tracking
// // TODO: calculate a more precise range, so we can report a better %
// // covered out of solution region only
// let (solution_min, solution_max) = if DEBUG_PROGRESS {
//     // (2020, 2030)
//     // TODO
//     // find_solution_region()
//     // (0, 1_000_000_000_000)
//     // TEMP: min/max found manually
//     (-146_767_285_000_000, 152_542_772_000_000)
//     // (VAL_MIN, VAL_MAX)
// } else {
//     (VAL_MIN, VAL_MAX)
// };
// let solution_space = range_len(solution_min, solution_max);
// let mut num_checked: u128 = 0;
// let mut found_intervals: u128 = 0;
// let mut z3_queries: u128 = 0;

// // Use our utility solver for true and false case
// let mut solver = SolverPair::new_for(constraint);

// // DFS
// // (Needs to be DFS for pushing/popping to depth to work correctly)
// // (depth, start interval, end interval)
// let mut intervals_to_check = Vec::new();
// intervals_to_check.push((0, solution_min, solution_max));

// while let Some((depth, a, b)) = intervals_to_check.pop() {
//     if DEBUG_PROGRESS {
//         let progress = num_checked as f64 * 100.0 / solution_space as f64;
//         println!(
//             "Solved overall: {:.30}% | Pending: {} | Depth: {} | Solutions: {} | Intervals: {} | Queries: {} | Checking [{}, {}]",
//             progress,
//             intervals_to_check.len(),
//             depth,
//             found_solutions,
//             found_intervals,
//             z3_queries,
//             a,
//             b
//         );
//     }

//     // Pop solvers if needed
//     solver.pop_to_depth(depth);

//     // Check if interval [a, b] forces the constraint (or its negation)
//     // if forced, count interval, otherwise split into two sub-intervals
//     let interval = Bool::and(&[solve_for.ge(a), solve_for.le(b)]);
//     solver.push(interval);
//     let (force_t, force_f) = solver.check_forces();
//     if DEBUG_PROGRESS {
//         z3_queries += 1;
//     }

//     if force_t {
//         debug_assert!(!force_f);
//         found_solutions += range_len(a, b);

//         if DEBUG_PROGRESS {
//             found_intervals += 1;
//             // println!(" ... full");
//             num_checked += range_len(a, b);
//         }

//         continue;
//     } else if force_f {
//         if DEBUG_PROGRESS {
//             // println!(" ... empty");
//             num_checked += range_len(a, b);
//         }

//         continue;
//     }

//     if DEBUG_PROGRESS {
//         // println!(" ... indeterminate");
//     }

//     let mut mid = a.midpoint(b);
//     if mid == b {
//         mid -= 1;
//     }
//     debug_assert!(a < b);
//     debug_assert!(a <= mid);
//     debug_assert!(mid < b);
//     intervals_to_check.push((depth + 1, a, mid));
//     intervals_to_check.push((depth + 1, mid + 1, b));
// }

// found_solutions
// }

/*
    Entrypoint
*/

pub fn main() {
    let commands: Vec<Command> =
        util::get_input_lines_parsed("input/day11.txt").collect();

    // Preserved Z3 solutions
    // <1 s
    // println!("Part 1 answer: {}", solve_part1_z3(&commands));
    // ~3+ hours
    // println!("Part 2 answer: {}", solve_part2_z3(&commands));

    println!("Part 1 answer: {}", solve_part1(&commands));
    println!("Part 2 answer: {}", solve_part2(&commands));
}

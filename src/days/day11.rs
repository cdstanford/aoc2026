//!
//! Day 11:
//! Guarded command language / solving for the accumulator
//!
//! Z3: Failed Z3 solution (preserved below)
//!

/*
    Parsing
*/

use crate::util;

use core::fmt;
use std::{
    fmt::Display,
    io::{self, Write},
    str::FromStr,
};

pub const DEBUG_PROGRESS: bool = false;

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

/*
    Entrypoint
*/

pub fn main() {
    let commands: Vec<Command> =
        util::get_input_lines_parsed("input/day11.txt").collect();

    println!("Part 1 answer: {}", solve_part1(&commands));
    println!("Part 2 answer: {}", solve_part2(&commands));

    // Preserved Z3 solutions
    // <1 s
    // println!("Part 1 answer: {}", solve_part1_z3(&commands));
    // ~3+ hours
    // println!("Part 2 answer: {}", solve_part2_z3(&commands));
}

/*
    ===== Notes: Z3 solutions for part 2 =====

    I explored various Z3 solutions for part 2, which amount to
    model counting on the formula, none of which ended up being nearly
    fast enough. Two of them, #3 and #6, were close
    to finishing, and I estimate would likely terminate in ~4 days
    (for #3) and ~2-4 days (for part #6).

    Here is a rough sketch of the approaches and the complexity.
    Only #6 is preserved below in the final version of the code
    (unused, but can be uncommented.)

    A direct model counting API would of course be helpful and presumably, more efficient.
    Not present in Z3 today to my knowledge
    (see https://stackoverflow.com/questions/70582431/z3-python-native-method-for-counting-the-number-of-models).

    === Complexity analysis ===

    Approaches:

    1. Initial naive approach: query Z3 each time and count total models.
    This was very elegant from the coding side, as I set up the code
    to make Part 1 and Part 2 very similar (both solving the same formula,
    but with one set to input=2026 and one with output=2026).
    Unfortunately, this results in O(M) queries to Z3 where M is the size
    of the solution set.
    With M ~ 100T, this is highly intractable.

    2. Interval binary search:
    The second approach I tried was dividing the solution space into intervals using binary search,
    and using Z3 to determine full and empty intervals, which can be counted all at once.
    (Intervals that are neither full nor empty are split in half for further analysis.)
    Since arbitrary intervals will overlap up to O(log N) binary-search intervals,
    this requires O(I * log N) queries to Z3,
    where I is the number of intervals and N is the size of solution space.
    With I ~ 100K and N ~ 100T, this leads to intractability (est. ~5 days at 0.1 s/query).

    3. Interval endpoint search
    We solve for the endpoints of the intervals, then add them up.
    This is O(I) queries to Z3 (2*I to be precise), which would be about ~6 hours at 0.1 s/query.
    Not fast, but relatively tractable by SMT standards.
    In my testing it unfortunately slows down to more like 1 s/query or worse,
    which gives about ~2-4 days.

    4. Interval solving, all at once
    Solve for all intervals simultaneously, all in one Z3 query.
    This involves creating a large number of variables up front.
    We don't know I, so still have to binary search to find I.
    This is O(log N) queries to Z3 of size
    O(S * I) each, where S is the input size.
    It did not seem to lead to termination in reasonable time in my testing.

    5. Interval solving, one command (or small batch of commands) at a time
    Backwards eval the command, then reduce to a set of intervals using Z3, replacing the formula
    with its solution set.
    This is O(S * I) queries, but each hopefully simpler.
    I used a batch of 10 commands at a time.

    In my testing this initially seemed much faster compared to #3.
    However at the last step it again reduces to model enumeration for O(I) queries,
    and shows similar performance behavior to #3.
    It gets to about ~40K interval endpoints within 8 hours, but like #3, it starts to slow down
    as more models are found.
*/

use z3::{
    SatResult, Solver,
    ast::{Bool, Int},
};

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

impl Command {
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

impl SolutionSet {
    pub fn eval_z3(&self, z3_var: Int) -> Bool {
        let v: Vec<_> = self
            .intervals()
            .map(|&[a, b]| Bool::and(&[z3_var.gt(a), z3_var.le(b)]))
            .collect();
        Bool::or(&v)
    }
}

/*
    Parts 1 and 2 solutions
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

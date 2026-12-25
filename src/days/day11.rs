//!
//! Day 11
//!

/*
    Parsing
*/

use std::str::FromStr;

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

/*
    Z3 solution
*/

use z3::{SatResult, Solver, ast::Int};

impl Command {
    pub fn eval_z3(&self, acc: Int) -> Int {
        match self {
            Self::Add(v) => acc + Int::from_i64(*v),
            Self::SubFrom(v) => Int::from_i64(*v) - acc,
            Self::IfGreater(v, comm) => {
                let body = comm.eval_z3(acc.clone());
                acc.gt(*v).ite(&body, &acc)
            }
            Self::IfLess(v, comm) => {
                let body = comm.eval_z3(acc.clone());
                acc.lt(*v).ite(&body, &acc)
            }
        }
    }
}

pub fn solve(solver: Solver, vars: &[Int]) -> impl Iterator<Item = Vec<Val>> {
    match solver.check() {
        SatResult::Sat => solver.solutions(vars, true).map(|solution| {
            // println!("solution found: {:?}", solution);

            solution
                .iter()
                .map(|x| Int::as_i64(x).expect("non-ground solution"))
                .collect()
        }),
        SatResult::Unsat => {
            panic!("Z3: no solution found (unsat)");
        }
        SatResult::Unknown => {
            panic!("Z3: no solution found (unknown)");
        }
    }
}

pub fn solve_commands(
    commands: &[Command],
    start: Int,
    end: Int,
    solve_for: &[Int],
) -> impl Iterator<Item = Val> {
    let mut acc = start;
    for command in commands {
        // println!("{:?}", command);
        acc = command.eval_z3(acc);
    }

    let solver = Solver::new();
    solver.assert(acc.eq(end));

    // dbg!(solver.get_assertions());

    solve(solver, solve_for).map(|solution| {
        debug_assert_eq!(solution.len(), 1);
        solution[0]
    })
}

pub fn solve_part1(commands: &[Command]) -> Val {
    let start = Int::from_i64(2026);
    let end = Int::new_const("acc_final");
    let solve_for = vec![end.clone()];
    solve_commands(commands, start, end, &solve_for).next().unwrap()
}

pub fn solve_part2(commands: &[Command]) -> usize {
    let start = Int::new_const("acc");
    let end = Int::from_i64(2026);
    let solve_for = vec![start.clone()];
    solve_commands(commands, start, end, &solve_for).count()
}

/*
    Entrypoint
*/

use crate::util;

pub fn main() {
    let commands: Vec<Command> =
        util::get_input_lines_parsed("input/day11.txt").collect();

    println!("Part 1 answer: {}", solve_part1(&commands));
    println!("Part 2 answer: {}", solve_part2(&commands));
}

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

pub fn solve(solver: Solver, vars: &[Int]) -> Vec<Val> {
    if let Some(solution) = solver.solutions(vars, true).next() {
        // println!("solution found: {:?}", solution);
        // println!("x as rational: {:?}", solution[0].as_rational());
        // println!("y as rational: {:?}", solution[1].as_rational());

        return solution
            .iter()
            .map(|x| Int::as_i64(x).expect("non-ground solution"))
            .collect();
    }

    // Failure case
    match solver.check() {
        SatResult::Sat => {
            unreachable!();
        }
        SatResult::Unsat => {
            panic!("Z3: no solution found (unsat)");
        }
        SatResult::Unknown => {
            panic!("Z3: no solution found (unknown)");
        }
    }
}

pub fn solve_part1(commands: &[Command]) -> Val {
    let mut acc = Int::from_i64(2026);
    for command in commands {
        // println!("{:?}", comm);
        acc = command.eval_z3(acc);
    }

    let solver = Solver::new();
    let acc_var = Int::new_const("acc");
    solver.assert(acc_var.eq(acc));
    let result = solve(solver, &[acc_var]);
    debug_assert_eq!(result.len(), 1);
    result[0]
}

pub fn solve_part2(_commands: &[Command]) -> Val {
    todo!()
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

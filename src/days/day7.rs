//!
//! Day 7
//!
//! Solution using Z3
//!

use crate::util;

use z3::{
    SatResult, Solver,
    ast::{Bool, Int},
};

use std::str::FromStr;

type Pos = i64;

#[derive(Clone, Debug)]
pub enum Constraint {
    Eq(String, Pos, Pos),
    Rel(String, Pos, Pos, String),
    Between(String, String, String),
}

impl FromStr for Constraint {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        if let Some((s1, s23)) = s.split_once(" is at ") {
            let (s2, s3) = s23.split_once(",").ok_or(())?;
            let x = s2.parse().map_err(|_| ())?;
            let y = s3.parse().map_err(|_| ())?;
            Ok(Self::Eq(s1.to_string(), x, y))
        } else if let Some((s1, s23)) = s.split_once(" is between ") {
            let (s2, s3) = s23.split_once(" and ").ok_or(())?;
            Ok(Self::Between(s1.to_string(), s2.to_string(), s3.to_string()))
        } else if let Some((s1, s234)) = s.split_once(" is ") {
            let (s23, s4) = s234.split_once(" from ").ok_or(())?;
            let (s2, s3) = s23.split_once(",").ok_or(())?;
            let x = s2.parse().map_err(|_| ())?;
            let y = s3.parse().map_err(|_| ())?;
            Ok(Self::Rel(s1.to_string(), x, y, s4.to_string()))
        } else {
            Err(())
        }
    }
}

fn z3_vars(s: &str) -> (Int, Int) {
    let s_x = format!("{s}_x");
    let s_y = format!("{s}_y");
    (Int::new_const(s_x), Int::new_const(s_y))
}

impl From<Constraint> for Bool {
    fn from(other: Constraint) -> Bool {
        match other {
            Constraint::Eq(p, x, y) => {
                let (p_x, p_y) = z3_vars(&p);
                Bool::and(&[p_x.eq(x), p_y.eq(y)])
            }
            Constraint::Rel(p, x, y, q) => {
                let (p_x, p_y) = z3_vars(&p);
                let (q_x, q_y) = z3_vars(&q);
                let x_constr = p_x.eq(q_x + x);
                let y_constr = p_y.eq(q_y + y);
                Bool::and(&[x_constr, y_constr])
            }
            Constraint::Between(p, q, r) => {
                let (p_x, p_y) = z3_vars(&p);
                let (q_x, q_y) = z3_vars(&q);
                let (r_x, r_y) = z3_vars(&r);
                let x_constr = (&p_x + &p_x).eq(q_x + r_x);
                let y_constr = (&p_y + &p_y).eq(q_y + r_y);
                Bool::and(&[x_constr, y_constr])
            }
        }
    }
}

#[test]
fn test_z3() {
    // example from https://docs.rs/z3/latest/z3/struct.Solver.html
    let s = Solver::new();
    let a = Int::new_const("a");
    s.assert(a.le(4));
    s.assert(a.ge(0));
    let solutions: Vec<_> = s.solutions([a], true).collect();
    let mut solutions: Vec<_> =
        solutions.into_iter().map(|a| a[0].as_i64().unwrap()).collect();
    solutions.sort();
    assert_eq!(vec![0, 1, 2, 3, 4], solutions);
}

pub fn solve_part1() -> (Pos, Pos) {
    let solver = Solver::new();

    for input in util::get_input_lines_parsed::<Constraint>("input/day7.txt") {
        solver.assert::<Bool>(input.into());
    }

    let (shovel_x, shovel_y) = z3_vars("SHOVEL");

    // println!("Assertions: {:?}", solver.get_assertions());

    if let Some(solution) = solver.solutions([shovel_x, shovel_y], true).next()
    {
        // println!("solution found: {:?}", solution);
        let x = solution[0].as_i64().unwrap();
        let y = solution[1].as_i64().unwrap();

        return (x, y);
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

pub fn solve_part2() -> usize {
    todo!()
}

pub fn main() {
    let (x, y) = solve_part1();
    println!("Part 1 answer: {x},{y}");
    // println!("Part 2 answer: {}", solve_part2());
}

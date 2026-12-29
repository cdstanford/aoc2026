//!
//! Day 7:
//! Shovel coordinates
//!
//! Z3: Successful Z3 solution
//!

/*
    Z3 solution

    Nowhere is it stated that coordinates must be integers.
    So we use z3.Real.
    Apparently, only the shovel is guaranteed to be at integer coordinates.
*/

use crate::util;

use z3::{
    SatResult, Solver,
    ast::{Bool, Int, Real},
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

fn z3_vars(s: &str) -> (Real, Real) {
    let s_x = format!("{s}_x");
    let s_y = format!("{s}_y");
    (Real::new_const(s_x), Real::new_const(s_y))
}

fn pos_to_real(pos: Pos) -> Real {
    Real::from_int(&Int::from_i64(pos))
}

// Extract real back to position after get_model
// This is a bit of a poor design in the Z3 crate.
fn real_to_pos(r: &Real) -> Option<Pos> {
    let (p, q) = r.as_rational()?;
    if q != 1 {
        return None;
    }
    Some(p)
}

impl From<Constraint> for Bool {
    fn from(other: Constraint) -> Bool {
        match other {
            Constraint::Eq(p, x, y) => {
                let (p_x, p_y) = z3_vars(&p);
                let x_constr = p_x.eq(pos_to_real(x));
                let y_constr = p_y.eq(pos_to_real(y));
                Bool::and(&[x_constr, y_constr])
            }
            Constraint::Rel(p, x, y, q) => {
                let (p_x, p_y) = z3_vars(&p);
                let (q_x, q_y) = z3_vars(&q);
                let x_constr = p_x.eq(q_x + pos_to_real(x));
                let y_constr = p_y.eq(q_y + pos_to_real(y));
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
    use z3::ast::Int;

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

pub fn read_constraints() -> Solver {
    let solver = Solver::new();

    for input in util::get_input_lines_parsed::<Constraint>("input/day7.txt") {
        solver.assert::<Bool>(input.into());
    }

    solver
}

pub fn solve(solver: Solver, vars: &[Real]) -> Vec<Pos> {
    if let Some(solution) = solver.solutions(vars, true).next() {
        // println!("solution found: {:?}", solution);
        // println!("x as rational: {:?}", solution[0].as_rational());
        // println!("y as rational: {:?}", solution[1].as_rational());

        return solution
            .iter()
            .map(|x| real_to_pos(x).expect("non-integer solution"))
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

pub fn main() {
    // Part 1
    let (shovel_x, shovel_y) = z3_vars("SHOVEL");
    // Part 2
    let (x_x, x_y) = z3_vars("X");

    let solver = read_constraints();
    let solution = solve(solver, &[shovel_x, shovel_y, x_x, x_y]);

    debug_assert_eq!(solution.len(), 4);

    println!("Part 1 answer: {},{}", solution[0], solution[1]);
    println!("Part 2 answer: {},{}", solution[2], solution[3]);
}

//!
//! Z3 utilities
//!

use z3::{SatResult, Solvable, Solver, ast::Int};

pub fn z3_enumerate_solutions<Z, F, GroundT>(
    solver: Solver,
    vars: Z,
    f: F,
) -> impl Iterator<Item = GroundT>
where
    // Z: Z3 solution form (e.g., &[z3::ast::Int])
    // T: base solution form (e.g. Vec<i64>))
    // F: provided conversion from Z to T
    Z: Solvable,
    F: Fn(<Z as Solvable>::ModelInstance) -> GroundT + 'static,
{
    let result = match solver.check() {
        SatResult::Sat => {
            Some(solver.solutions(vars, true).map(move |solution| {
                // println!("solution found: {:?}", solution);

                f(solution)
            }))
        }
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

pub fn z3_enumerate_int_solutions(
    solver: Solver,
    vars: &[Int],
) -> impl Iterator<Item = Vec<i64>> {
    z3_enumerate_solutions(solver, vars, |solution| {
        solution
            .into_iter()
            .map(|x| Int::as_i64(&x).expect("non-ground solution"))
            .collect()
    })
}

pub fn z3_get_solution<Z, F, GroundT>(
    solver: Solver,
    vars: Z,
    f: F,
) -> Option<GroundT>
where
    Z: Solvable,
    F: FnOnce(<Z as Solvable>::ModelInstance) -> GroundT + 'static,
{
    match solver.check() {
        SatResult::Sat => {
            let solution = solver
                .solutions(vars, true)
                .next()
                .expect("error: sat but no model");
            Some(f(solution))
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

#[cfg(test)]
pub mod tests {
    use z3::Solver;
    use z3::ast::Int;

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
}

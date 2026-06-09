use std::time::Instant;

use crate::{board::Grid, solver::Solver};

mod board;
mod solver;
fn main() {
    let grid = Grid::from_encoding(
        "000000010400000000020000000000050407008000300001090000300400200050100000000806000",
    );
    match grid {
        Ok(g) => {
            let count = g.count_fixed();
            println!("Decoded Sudoku with {} inital Symbols", count);
            println!("{}", g);
            let mut solver = Solver::new(g);
            let start = Instant::now();
            let solved = solver.solve();
            let duration = start.elapsed();
            if solved {
                println!("Solved in {:0.4?}!", duration);
            } else {
                println!("Solver failed :( ({:0.4?})", duration);
            }
            println!("{}", solver.grid());
        }
        Err(_) => println!("invalid encoding"),
    }
}

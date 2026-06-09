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
            let solved = solver.solve();
            if solved {
                println!("Solved!");
            } else {
                println!("Solver failed :(");
            }
            println!("{}", solver.grid());
        }
        Err(_) => println!("invalid encoding"),
    }
}

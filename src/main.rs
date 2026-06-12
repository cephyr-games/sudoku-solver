use std::time::Instant;

use crate::{board::Grid, solver::Solver};
use clap::{Parser, Subcommand};
use rayon::prelude::*;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

mod board;
mod lookup;
mod solver;

#[derive(Parser)]
#[command(name = "sudoku")]
#[command(about = "Sudoku solver CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    // Solve a file containing Sudoku puzzles
    Solve { file: String },
    // Display the encoding of a Sudoku puzzle
    Display { encoding: String },
}

fn solve(puzzle: &str) -> String {
    let grid = Grid::from_encoding(puzzle);
    let mut solver = Solver::new(grid);
    solver.solve();
    solver.grid().encode()
}

fn run_display(encoding: &str) {
    let grid = Grid::from_encoding(encoding);
    let filled = grid.count_fixed();
    let solved = grid.is_solved();
    println!("{}", grid);
    if filled == 81 {
        if solved {
            println!("Sudoku is correctly solved :)");
        } else {
            println!("Sudoku is wrong :(");
        }
    }
}

fn run_solve(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    // read file
    let start_read = Instant::now();
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    let count_line = lines.next().ok_or("missing count line")??;
    let expected_count: usize = count_line.trim().parse()?;
    let mut puzzles = Vec::with_capacity(expected_count);
    for line in lines {
        let p = line?;
        if p.len() != 81 {
            return Err("invalid puzzle length".into());
        }
        puzzles.push(p);
    }
    if puzzles.len() != expected_count {
        return Err("puzzle count mismatch".into());
    }
    println!("Read puzzles in {:0.2?}", start_read.elapsed());
    // solve
    let start_solve = Instant::now();
    let solutions: Vec<String> = puzzles.par_iter().map(|p| solve(p)).collect();
    println!("Solved puzzles in {:0.2?}", start_solve.elapsed());
    // write solutions
    let start_write = Instant::now();
    let output = File::create("output.txt")?;
    let mut writer = BufWriter::new(output);
    writeln!(writer, "{}", expected_count)?;
    for (puzzle, solution) in puzzles.iter().zip(solutions.iter()) {
        if solution.len() != 81 {
            return Err("invalid solution length".into());
        }
        writeln!(writer, "{},{}", puzzle, solution)?;
    }
    writer.flush()?;
    println!("Wrote solutions in {:0.2?}", start_write.elapsed());

    Ok(())
}
fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Solve { file } => {
            if let Err(e) = run_solve(&file) {
                eprintln!("error: {}", e);
                std::process::exit(1);
            }
        }
        Commands::Display { encoding } => {
            run_display(&encoding);
        }
    }
}

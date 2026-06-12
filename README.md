# Sudoku Solver
Made for [this Code Golf Challenge](https://codegolf.stackexchange.com/questions/190727/the-fastest-sudoku-solver) (not submitted).
Time to solve 49151 17-clue Sudokus (not on the benchmark machine): ~4.2s

This project was made primarily to learn Rust and have some fun thinking about optimizations.
It is far better then a basic solver, but by no means optimal.
The Code Golf winner has a time of ~0.2s so there is quite some room for improvements.

## How it works
The solver keeps a u16 for every field with 9 bits used to store if each of the numbers is a candidate for this field.
This reduces the cost of determining which candidates to eliminate, reduces cache misses and decreases the copy cost for the backtracking solver.

A first step in each recursion looks for fields with
- Zero candidates, indicating that the Sudoku is unsolvable
- One candidate, filling it in and eliminating it from candidates in the same units

Then a scan is performed for candidates that appear only in the intersection of a row + box, but not
- in the rest of the box: eliminate that candidate from the rest of the row
- in the rest of the row: eliminate that candidate from the rest of the box
And the same for column + box intersections.

These steps eliminate quite a lot of options, allowing the backtracking solver to be efficient enough:
- Try every candidate for the current field, recursivly solve from the next cell
  - When the recursive call returns true, the candidate was correct and the puzzle is solved
  - When no candidate results in a solution, it must be unsolvable -> previous recursion step attempts the next candidate

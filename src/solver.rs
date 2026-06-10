use crate::board::{Digit, Grid};
use crate::lookup::BOX_COL_PEERS;
use crate::lookup::BOX_ROW_PEERS;
use crate::lookup::PEERS;

#[derive(Clone)]
pub struct Solver {
    grid: Grid,
    candidates: [u16; 81],
}
impl Solver {
    pub fn new(grid: Grid) -> Solver {
        let mut candidates = [0b111_111_111; 81];
        for i in 0..81 {
            let cell = grid.get_flat(i);
            if let Some(digit) = cell {
                let mask = !(1 << digit.index());
                for peer in PEERS[i] {
                    candidates[peer] &= mask;
                }
                candidates[i] = 0;
            }
        }
        Self { grid, candidates }
    }
    pub fn grid(&self) -> &Grid {
        &self.grid
    }
    pub fn solve(&mut self) {
        self.solve_from(0);
    }

    fn solve_from(&mut self, index: usize) -> bool {
        // check if the entire board is solved
        if index == 81 {
            return true;
        }
        // check if this cell is already solved
        if self.grid.get_flat(index).is_some() {
            return self.solve_from(index + 1);
        }
        // try to apply human techniques to eliminate options
        if !self.apply_techniques() {
            return false;
        }
        // then check again
        if self.grid.get_flat(index).is_some() {
            return self.solve_from(index + 1);
        }
        // try every possible digit and backtrack
        for d in Digit::ALL {
            if self.is_valid(index, d.index()) {
                let prev = self.clone();
                self.set_cell(index, d);
                if self.solve_from(index + 1) {
                    return true;
                } else {
                    *self = prev;
                }
            }
        }
        false
    }
    fn apply_single_cell_techniques(&mut self) -> bool {
        for i in 0..81 {
            // skip if already filled
            if self.grid.get_flat(i).is_some() {
                continue;
            }
            // unsolvable if candidates has 0 remaining
            if self.candidates[i].count_ones() == 0 {
                return false;
            }
            // apply if only one candidate remains
            if self.candidates[i].count_ones() == 1 {
                let digit = self.candidates[i].trailing_zeros() as usize;
                self.set_cell(i, Digit::ALL[digit]);
            }
        }
        true
    }
    fn apply_techniques(&mut self) -> bool {
        'outer: loop {
            // check every cell
            if !self.apply_single_cell_techniques() {
                return false;
            }
            // check every row
            let row_box_candidates: [u16; 27] =
                std::array::from_fn(|i| self.row_box_candidates(i * 3));
            for i in 0..27 {
                let overlap = row_box_candidates[i];
                let row_only = match i % 3 {
                    0 => row_box_candidates[i + 1] | row_box_candidates[i + 2],
                    1 => row_box_candidates[i - 1] | row_box_candidates[i + 1],
                    2 => row_box_candidates[i - 2] | row_box_candidates[i - 1],
                    _ => unreachable!(),
                };
                let box_only = match (i / 3) % 3 {
                    0 => row_box_candidates[i + 3] | row_box_candidates[i + 6],
                    1 => row_box_candidates[i - 3] | row_box_candidates[i + 3],
                    2 => row_box_candidates[i - 6] | row_box_candidates[i - 3],
                    _ => unreachable!(),
                };
                let mask_box = !(overlap & !row_only);
                if box_only & mask_box != box_only {
                    for peer in BOX_ROW_PEERS[i].in_box_not_row {
                        self.candidates[peer] &= mask_box;
                    }
                    continue 'outer;
                }
                let mask_row = !(overlap & !box_only);
                if row_only & mask_row != row_only {
                    for peer in BOX_ROW_PEERS[i].in_row_not_box {
                        self.candidates[peer] &= mask_row;
                    }
                    continue 'outer;
                }
            }
            // check every column
            let col_box_candidates: [u16; 27] =
                std::array::from_fn(|i| self.col_box_candidates(i % 9 + (i / 9) * 27));
            for i in 0..27 {
                let overlap = col_box_candidates[i];
                let col_only = match i / 9 {
                    0 => col_box_candidates[i + 9] | col_box_candidates[i + 18],
                    1 => col_box_candidates[i - 9] | col_box_candidates[i + 9],
                    2 => col_box_candidates[i - 18] | col_box_candidates[i - 9],
                    _ => unreachable!(),
                };
                let box_only = match i % 3 {
                    0 => col_box_candidates[i + 1] | col_box_candidates[i + 2],
                    1 => col_box_candidates[i - 1] | col_box_candidates[i + 1],
                    2 => col_box_candidates[i - 2] | col_box_candidates[i - 1],
                    _ => unreachable!(),
                };
                let mask_box = !(overlap & !col_only);
                if box_only & mask_box != box_only {
                    for peer in BOX_COL_PEERS[i].in_box_not_col {
                        self.candidates[peer] &= mask_box;
                    }
                    continue 'outer;
                }
                let mask_col = !(overlap & !box_only);
                if col_only & mask_col != col_only {
                    for peer in BOX_COL_PEERS[i].in_col_not_box {
                        self.candidates[peer] &= mask_col;
                    }
                    continue 'outer;
                }
            }
            return true;
        }
    }

    fn row_box_candidates(&self, offset: usize) -> u16 {
        self.candidates[offset] | self.candidates[offset + 1] | self.candidates[offset + 2]
    }

    fn col_box_candidates(&self, offset: usize) -> u16 {
        self.candidates[offset] | self.candidates[offset + 9] | self.candidates[offset + 18]
    }

    fn is_valid(&self, index: usize, digit: u8) -> bool {
        (self.candidates[index] >> digit) & 1 == 1
    }

    fn set_cell(&mut self, index: usize, value: Digit) {
        self.grid.set_flat(index, Some(value));
        let mask = !(1 << value.index());
        for peer in PEERS[index] {
            self.candidates[peer] &= mask;
        }
        self.candidates[index] = 0;
    }
}

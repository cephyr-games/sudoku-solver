use crate::board::{Digit, Grid, BOX_ROW_PEERS, PEERS};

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
        let prev = self.clone();
        // try to apply human techniques to eliminate options
        if !self.apply_techniques() {
            *self = prev;
            return false;
        }
        // then check again
        if self.grid.get_flat(index).is_some() {
            let solvable = self.solve_from(index + 1);
            if !solvable {
                *self = prev;
            }
            return solvable;
        }
        // try every possible digit and backtrack
        for d in Digit::ALL {
            if self.is_valid(index, d.index()) {
                let prev_backtrace = self.clone();
                self.set_cell(index, d);
                if self.solve_from(index + 1) {
                    return true;
                } else {
                    *self = prev_backtrace;
                }
            }
        }
        // the board is not solvable, revert all changes
        *self = prev;
        false
    }
    fn apply_techniques(&mut self) -> bool {
        // check every cell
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
                self.apply_last_candidate(i, self.candidates[i]);
                // continue;
            }
            // let mut candidates_overlap = self.candidates[i];
            // for j in 0..2 {
            //     candidates_overlap |= self.candidates[BOX_ROW_PEERS[i].in_box_and_row[j]];
            // }
            // let mut candidates_row = 0;
            // for j in 0..6 {
            //     candidates_row |= self.candidates[BOX_ROW_PEERS[i].in_row_not_box[j]];
            // }
            // let mut candidates_box = 0;
            // for j in 0..6 {
            //     candidates_box |= self.candidates[BOX_ROW_PEERS[i].in_box_not_row[j]];
            // }
            // let mask_box = !(candidates_overlap & !candidates_row);
            // if candidates_box & mask_box != candidates_box {
            //     for peer in BOX_ROW_PEERS[i].in_box_not_row {
            //         self.candidates[peer] &= mask_box;
            //     }
            // }
            // let mask_row = !(candidates_overlap & !candidates_box);
            // if candidates_row & mask_row != candidates_row {
            //     for peer in BOX_ROW_PEERS[i].in_row_not_box {
            //         self.candidates[peer] &= mask_row;
            //     }
            // }
        }
        // check every row
        let row_box_candidates: [u16; 27] = std::array::from_fn(|i| self.row_box_candidates(i * 3));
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
                for peer in BOX_ROW_PEERS[i * 3].in_box_not_row {
                    self.candidates[peer] &= mask_box;
                }
            }
            let mask_row = !(overlap & !box_only);
            if row_only & mask_row != row_only {
                for peer in BOX_ROW_PEERS[i * 3].in_row_not_box {
                    self.candidates[peer] &= mask_row;
                }
            }
        }
        true
    }
    #[inline(always)]
    fn row_box_candidates(&self, offset: usize) -> u16 {
        self.candidates[offset] | self.candidates[offset + 1] | self.candidates[offset + 2]
    }
    #[inline(always)]
    fn apply_last_candidate(&mut self, index: usize, candidate: u16) {
        let mut digit = 0;
        for d in 0..9 {
            if (candidate >> d) == 1 {
                digit = d;
                break;
            }
        }
        self.set_cell(index, Digit::ALL[digit]);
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

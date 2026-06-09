use crate::board::{Digit, Grid};

// For every index, give the indices that cannot have the same digit.
const PEERS: [[usize; 20]; 81] = {
    let mut result = [[0; 20]; 81];
    let mut next = [0; 81];
    let mut i = 0;
    while i < 81 {
        let (r, c, b) = Grid::rcb_of(i);
        let mut j = 0;
        while j < 9 {
            let row_peer = j + 9 * r;
            let column_peer = j * 9 + c;
            let box_origin = (b % 3) * 3 + (b / 3) * 27;
            let box_peer = box_origin + (j % 3) + (j / 3) * 9;
            if row_peer != i {
                result[i][next[i]] = row_peer;
                next[i] += 1;
            }
            if column_peer != i {
                result[i][next[i]] = column_peer;
                next[i] += 1;
            }
            if box_peer != i && (Grid::row_of(box_peer) != r) && (Grid::col_of(box_peer) != c) {
                result[i][next[i]] = box_peer;
                next[i] += 1;
            }
            j += 1;
        }
        i += 1;
    }
    result
};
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
    pub fn solve(&mut self) -> bool {
        self.solve_from(0)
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
        self.apply_techniques();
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
    fn apply_techniques(&mut self) {
        self.naked_singles();
    }
    fn is_valid(&self, index: usize, digit: u8) -> bool {
        (self.candidates[index] >> digit) & 1 == 1
    }
    fn naked_singles(&mut self) {
        for i in 0..81 {
            if self.grid.get_flat(i).is_some() {
                continue;
            }
            if self.candidates[i].count_ones() == 1 {
                let mut digit = 0;
                for d in 0..9 {
                    if (self.candidates[i] >> d) == 1 {
                        digit = d;
                    }
                }
                self.set_cell(i, Digit::ALL[digit]);
            }
        }
    }
    fn set_cell(&mut self, index: usize, value: Digit) {
        self.grid.set_flat(index, Some(value));
        let mask = !(1 << value.index());
        for peer in PEERS[index] {
            self.candidates[peer] &= mask;
        }
    }
}

use crate::board::{Digit, Grid};

pub struct Solver {
    grid: Grid,
    row_used: [u16; 9],
    col_used: [u16; 9],
    box_used: [u16; 9],
}
impl Solver {
    pub fn new(grid: Grid) -> Solver {
        let mut row_used = [0; 9];
        let mut col_used = [0; 9];
        let mut box_used = [0; 9];
        for i in 0..81 {
            let cell = grid.get_flat(i);
            if let Some(digit) = cell {
                let (r, c, b) = Grid::rcb_of(i);
                row_used[r] |= 1 << digit.index();
                col_used[c] |= 1 << digit.index();
                box_used[b] |= 1 << digit.index();
            }
        }
        Self {
            grid,
            row_used,
            col_used,
            box_used,
        }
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
        // try every possible digit
        for d in Digit::ALL {
            if self.is_valid(index, d.index()) {
                self.set_cell(index, d);
                if self.solve_from(index + 1) {
                    return true;
                }
                self.clear_cell(index);
            }
        }
        // the board is not solvable
        false
    }
    fn set_cell(&mut self, index: usize, value: Digit) {
        self.grid.set_flat(index, Some(value));
        let mask = 1 << value.index();
        let (r, c, b) = Grid::rcb_of(index);
        self.row_used[r] |= mask;
        self.col_used[c] |= mask;
        self.box_used[b] |= mask;
    }
    fn clear_cell(&mut self, index: usize) {
        if let Some(value) = self.grid.get_flat(index) {
            self.grid.set_flat(index, None);
            let (r, c, b) = Grid::rcb_of(index);
            let mask = !(1 << value.index());
            self.row_used[r] &= mask;
            self.col_used[c] &= mask;
            self.box_used[b] &= mask;
        }
    }
    fn is_valid(&self, index: usize, digit: u8) -> bool {
        let mask = 1 << digit;
        let (r, c, b) = Grid::rcb_of(index);
        (self.row_used[r] & mask == 0)
            && (self.col_used[c] & mask == 0)
            && (self.box_used[b] & mask == 0)
    }
}

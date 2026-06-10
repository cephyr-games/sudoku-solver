use std::fmt::Display;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Digit {
    One = 0,
    Two = 1,
    Three = 2,
    Four = 3,
    Five = 4,
    Six = 5,
    Seven = 6,
    Eight = 7,
    Nine = 8,
}
impl Digit {
    pub fn index(&self) -> u8 {
        *self as u8
    }
    pub const ALL: [Digit; 9] = [
        Digit::One,
        Digit::Two,
        Digit::Three,
        Digit::Four,
        Digit::Five,
        Digit::Six,
        Digit::Seven,
        Digit::Eight,
        Digit::Nine,
    ];
}
impl TryFrom<u8> for Digit {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Digit::One),
            2 => Ok(Digit::Two),
            3 => Ok(Digit::Three),
            4 => Ok(Digit::Four),
            5 => Ok(Digit::Five),
            6 => Ok(Digit::Six),
            7 => Ok(Digit::Seven),
            8 => Ok(Digit::Eight),
            9 => Ok(Digit::Nine),
            _ => Err(()),
        }
    }
}
// For every index, give the indices that cannot have the same digit.
pub const PEERS: [[usize; 20]; 81] = {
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
#[derive(Debug)]
pub struct BoxRowPeer {
    pub in_box_and_row: [usize; 2],
    pub in_box_not_row: [usize; 6],
    pub in_row_not_box: [usize; 6],
}
impl BoxRowPeer {
    pub const EMPTY: BoxRowPeer = BoxRowPeer {
        in_box_and_row: [0; 2],
        in_box_not_row: [0; 6],
        in_row_not_box: [0; 6],
    };
}
pub const BOX_ROW_PEERS: [BoxRowPeer; 81] = {
    let mut result = [BoxRowPeer::EMPTY; 81];
    let mut next = [(0, 0, 0); 81];
    let mut i = 0;
    while i < 81 {
        let r = Grid::row_of(i);
        let b = Grid::box_of(i);
        let mut j = 0;
        while j < 9 {
            let row_peer = j + 9 * r;
            let box_origin = (b % 3) * 3 + (b / 3) * 27;
            let box_peer = box_origin + (j % 3) + (j / 3) * 9;
            if row_peer != i {
                if Grid::box_of(row_peer) == b {
                    result[i].in_box_and_row[next[i].0] = row_peer;
                    next[i].0 += 1;
                } else {
                    result[i].in_row_not_box[next[i].1] = row_peer;
                    next[i].1 += 1;
                }
            }
            if Grid::row_of(box_peer) != r {
                result[i].in_box_not_row[next[i].2] = box_peer;
                next[i].2 += 1;
            }
            j += 1;
        }
        i += 1;
    }
    result
};
#[derive(Clone)]
pub struct Grid {
    cells: [Option<Digit>; 81],
}
impl Grid {
    pub fn get(&self, row: usize, col: usize) -> Option<Digit> {
        self.get_flat(col + 9 * row)
    }
    pub fn get_flat(&self, index: usize) -> Option<Digit> {
        self.cells[index]
    }
    pub fn set_flat(&mut self, index: usize, value: Option<Digit>) {
        self.cells[index] = value;
    }
    pub fn from_encoding(s: &str) -> Result<Self, ()> {
        let bytes = s.as_bytes();
        if bytes.len() != 81 {
            return Err(());
        }
        let mut cells = [None; 81];
        for (i, &b) in bytes.iter().enumerate() {
            cells[i] = match b {
                b'0' => None,
                b'1'..=b'9' => Some(Digit::try_from(b - b'0')?),
                _ => return Err(()),
            }
        }
        Ok(Self { cells })
    }
    const ROW: [usize; 81] = {
        let mut result = [0; 81];
        let mut i = 0;
        while i < 81 {
            result[i] = i / 9;
            i += 1;
        }
        result
    };
    const COL: [usize; 81] = {
        let mut result = [0; 81];
        let mut i = 0;
        while i < 81 {
            result[i] = i % 9;
            i += 1;
        }
        result
    };
    const BOX: [usize; 81] = {
        let mut result = [0; 81];
        let mut i = 0;
        while i < 81 {
            let row = Grid::row_of(i);
            let col = Grid::col_of(i);
            result[i] = (row / 3) * 3 + (col / 3);
            i += 1;
        }
        result
    };
    #[inline(always)]
    pub const fn rcb_of(i: usize) -> (usize, usize, usize) {
        (Grid::row_of(i), Grid::col_of(i), Grid::box_of(i))
    }
    #[inline(always)]
    pub const fn row_of(i: usize) -> usize {
        Grid::ROW[i]
    }
    #[inline(always)]
    pub const fn col_of(i: usize) -> usize {
        Grid::COL[i]
    }
    #[inline(always)]
    pub const fn box_of(i: usize) -> usize {
        Grid::BOX[i]
    }
    pub fn count_fixed(&self) -> u8 {
        let mut result = 0;
        for i in 0..81 {
            if self.cells[i].is_some() {
                result += 1;
            }
        }
        result
    }
    pub fn is_solved(&self) -> bool {
        for (i, peers) in PEERS.iter().enumerate() {
            let cell = self.get_flat(i);
            if cell.is_none() {
                return false;
            }
            for peer in peers {
                if self.get_flat(*peer) == cell {
                    return false;
                }
            }
        }
        true
    }
}
impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..9 {
            if row % 3 == 0 && row != 0 {
                writeln!(f, "------+-------+------")?;
            }
            for col in 0..9 {
                if col % 3 == 0 && col != 0 {
                    write!(f, "| ")?;
                }
                let cell = self.get(row, col);
                match cell {
                    Some(d) => write!(f, "{} ", d.index() + 1)?,
                    None => write!(f, ". ")?,
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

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
    pub fn set(&mut self, row: usize, col: usize, value: Option<Digit>) {
        self.set_flat(col + 9 * row, value);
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
    pub fn rcb_of(i: usize) -> (usize, usize, usize) {
        (Self::row_of(i), Self::col_of(i), Self::box_of(i))
    }
    pub fn row_of(i: usize) -> usize {
        i / 9
    }
    pub fn col_of(i: usize) -> usize {
        i % 9
    }
    pub fn box_of(i: usize) -> usize {
        let row = Self::row_of(i);
        let col = Self::col_of(i);
        (row / 3) * 3 + (col / 3)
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

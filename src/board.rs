use crate::lookup::PEERS;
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

#[derive(Clone)]
pub struct Grid {
    pub cells: [Option<Digit>; 81],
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
    pub fn encode(&self) -> String {
        let mut out = String::with_capacity(81);
        for cell in self.cells.iter() {
            match cell {
                Some(d) => {
                    let ch = (d.index() + 1 + b'0') as char;
                    out.push(ch);
                }
                None => {
                    out.push('0');
                }
            }
        }
        out
    }
    pub fn from_encoding(s: &str) -> Self {
        let bytes = s.as_bytes();
        assert_eq!(bytes.len(), 81);
        let mut cells = [None; 81];
        for (i, &b) in bytes.iter().enumerate() {
            cells[i] = match b {
                b'0' => None,
                b'1'..=b'9' => Some(Digit::ALL[(b - b'0' - 1) as usize]),
                _ => panic!("wrong digit"),
            }
        }
        Self { cells }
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

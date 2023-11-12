use std::ops::{BitOr, BitAnd, Not};



#[derive(Copy, Clone)]
pub struct BitBoard {
    pub board : u64
}

impl BitBoard {
    pub fn new (state: u64) -> Self {
        BitBoard {
            board : state,
        }
    }

    pub fn count_ones(&self) -> u32 {
        self.board.count_ones()
    }

    pub fn shift_up(&self, y: u8) -> Self {
        BitBoard{ board : self.board << (y * 8) }
    }

    pub fn shift_down(&self, y: u8) -> Self {
        BitBoard{ board : self.board >> (y * 8) }
    }

    pub fn shift_left(&self, x: u8) -> Self {
        let rank_mask: u64 = 0b11111111;
        
        let rank1 = (((self.board & rank_mask) as u8) >> x) as u64;
        let rank2 = ((((self.board & (rank_mask << 8)) >> 8) as u8) >> x) as u64;
        let rank3 = ((((self.board & (rank_mask << 16)) >> 16) as u8) >> x) as u64;
        let rank4 = ((((self.board & (rank_mask << 24)) >> 24) as u8) >> x) as u64;
        let rank5 = ((((self.board & (rank_mask << 32)) >> 32) as u8) >> x) as u64;
        let rank6 = ((((self.board & (rank_mask << 40)) >> 40) as u8) >> x) as u64;
        let rank7 = ((((self.board & (rank_mask << 48)) >> 48) as u8) >> x) as u64;
        let rank8 = ((((self.board & (rank_mask << 56)) >> 56) as u8) >> x) as u64;
        BitBoard{ board : rank1 | rank2 << 8 | rank3 << 16 | rank4 << 24
            | rank5 << 32 | rank6 << 40 | rank7 << 48 | rank8 << 56 }
    }

    pub fn shift_right(&self, x: u8) -> Self {
        let rank_mask: u64 = 0b11111111;
        
        let rank1 = (((self.board & rank_mask) as u8) << x) as u64;
        let rank2 = ((((self.board & (rank_mask << 8)) >> 8) as u8) << x) as u64;
        let rank3 = ((((self.board & (rank_mask << 16)) >> 16) as u8) << x) as u64;
        let rank4 = ((((self.board & (rank_mask << 24)) >> 24) as u8) << x) as u64;
        let rank5 = ((((self.board & (rank_mask << 32)) >> 32) as u8) << x) as u64;
        let rank6 = ((((self.board & (rank_mask << 40)) >> 40) as u8) << x) as u64;
        let rank7 = ((((self.board & (rank_mask << 48)) >> 48) as u8) << x) as u64;
        let rank8 = ((((self.board & (rank_mask << 56)) >> 56) as u8) << x) as u64;
        BitBoard{ board : rank1 | rank2 << 8 | rank3 << 16 | rank4 << 24
            | rank5 << 32 | rank6 << 40 | rank7 << 48 | rank8 << 56 }
    }

    // Should generally be avoided due to branching
    pub fn shift(&self, x: i8, y: i8) -> Self {
        let new_board = if x < 0 {self.shift_left(x.abs() as u8)} else {self.shift_right(x as u8)};
        if y < 0 {new_board.shift_down(y.abs() as u8)} else {new_board.shift_up(y as u8)}
    }

    #[allow(dead_code)]
    pub fn get_string(&self) -> String {
        let mut s = format!("{:064b}", self.board).chars().rev().collect::<String>();
        for i in (0..64).rev() {
            if i > 0 && i % 8 == 0 {
                s.insert(i, '_');
            }
        }
        s
    }
}

impl BitOr for BitBoard {
    type Output = BitBoard;

    fn bitor(self, rhs: Self) -> Self::Output {
        BitBoard { board: self.board | rhs.board }
    }
}

impl BitAnd for BitBoard {
    type Output = BitBoard;

    fn bitand(self, rhs: Self) -> Self::Output {
        BitBoard { board: self.board & rhs.board }
    }
}

impl Not for BitBoard {
    type Output = BitBoard;

    fn not(self) -> Self::Output {
        BitBoard { board: !self.board }
    }
}
use std::{mem::transmute, ops::Not};


#[repr(u8)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PieceColor {
    White = 0,
    Black = 0b00001000
}

impl PieceColor {
    pub fn from_u8(color: u8) -> Self {
        unsafe { transmute(color) }
    }
}

impl Not for PieceColor {
    type Output = PieceColor;

    fn not(self) -> Self::Output {
        PieceColor::from_u8((self as u8) ^ 0b00001000)
    }
}



#[repr(u8)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum PieceType {
    None,
    King,
    Queen,
    Bishop,
    Rook,
    Knight,
    Pawn
}

impl PieceType {
    pub fn from_u8(piece_type: u8) -> Self {
        unsafe { transmute(piece_type) }
    }
}

#[derive(Copy, Clone)]
pub struct Piece {
    id : u8
}

impl Piece {
    pub fn get_none() -> Self {
        Piece { id : PieceType::None as u8 }
    }

    pub fn set_color(self, color: PieceColor) -> Self {
        let id = self.id & 0b00000111;
        Piece { id : id | (color as u8) }
    }

    pub fn set_piece_type(self, piece_type: PieceType) -> Self {
        let id = self.id & 0b00001000;
        Piece { id : id | (piece_type as u8) }
    }

    pub fn get_color(&self) -> PieceColor {
        let id = self.id & 0b00001000;
        PieceColor::from_u8(id)
    }

    pub fn get_piece_type(&self) -> PieceType {
        let id = self.id & 0b00000111;
        PieceType::from_u8(id)
    }

    pub fn is_none(&self) -> bool {
        return self.id == 0;
    }

    #[allow(dead_code)]
    pub fn get_gui_piece_index(&self) -> usize {
        let ind = if self.id > 7 {6} else {0};
        (ind + (self.id & 0b00000111) - 1) as usize
    }

    pub fn get_piece_val(&self) -> f32 {
        Self::get_piece_type_val(self.get_piece_type())
    }

    pub fn get_piece_type_val(piece_type: PieceType) -> f32 {
        match piece_type {
            PieceType::Queen => {
                return 9.0;
            },
            PieceType::Bishop => {
                return 3.3;
            },
            PieceType::Rook => {
                return 5.0;
            },
            PieceType::Knight => {
                return 3.2;
            },
            PieceType::Pawn => {
                return 1.0;
            },
            _ => {
                return 0.0;
            }
        }
    }

    pub fn get_piece_phase_val(piece_type: PieceType) -> f32 {
        (Self::get_piece_type_val(piece_type) / 2.0).floor()
    }

    #[allow(dead_code)]
    pub fn get_string(&self) -> String {
        let mut s: String = if self.get_color() == PieceColor::White {"White ".to_string()} else {"Black ".to_string()};
        match self.get_piece_type() {
            PieceType::King => {
                s += "King";
            },
            PieceType::Queen => {
                s += "Queen";
            },
            PieceType::Bishop => {
                s += "Bishop";
            },
            PieceType::Rook => {
                s += "Rook";
            },
            PieceType::Knight => {
                s += "Knight";
            },
            PieceType::Pawn => {
                s += "Pawn";
            },
            PieceType::None => {
                panic!();
            }
        }
        s
    }
}
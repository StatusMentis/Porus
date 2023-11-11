use std::{sync::{RwLock, Once}, mem::MaybeUninit, collections::HashMap};

use nannou::rand::{self, RngCore};
use rand_chacha::ChaCha20Rng;

use super::{piece::{Piece, PieceColor, PieceType}, board::Board, chess_move::Move};



/*
 * Singleton that pre-computes Zobrist bases using a platform- and version-stable
 * seeded PRNG.
 */
pub struct ZobristHasher {
    king_pos_keys: RwLock<[u64; 128]>,
    queen_pos_keys: RwLock<[u64; 128]>,
    bishop_pos_keys: RwLock<[u64; 128]>,
    rook_pos_keys: RwLock<[u64; 128]>,
    knight_pos_keys: RwLock<[u64; 128]>,
    pawn_pos_keys: RwLock<[u64; 128]>,
    castle_right_keys: RwLock<[u64; 16]>,
    passantable_keys: RwLock<[u64; 8]>,
    black_turn_key: RwLock<u64>,
}

impl ZobristHasher {
    pub fn get_hasher() -> &'static Self {
        static mut SINGLETON: MaybeUninit<ZobristHasher> = MaybeUninit::uninit();
        static ONCE: Once = Once::new();

        unsafe {
            ONCE.call_once(|| {
                // ChaCha20 for stability of hash and collision performance across platform and version
                let mut rng: ChaCha20Rng = rand::SeedableRng::seed_from_u64(97512765);
                let mut king_pos_keys = [0; 128];
                let mut queen_pos_keys = [0; 128];
                let mut bishop_pos_keys = [0; 128];
                let mut rook_pos_keys = [0; 128];
                let mut knight_pos_keys = [0; 128];
                let mut pawn_pos_keys = [0; 128];
                let mut castle_right_keys = [0; 16];
                let mut passantable_keys = [0; 8];
                for i in 0..128 {
                    king_pos_keys[i] = rng.next_u64();
                    queen_pos_keys[i] = rng.next_u64();
                    bishop_pos_keys[i] = rng.next_u64();
                    rook_pos_keys[i] = rng.next_u64();
                    knight_pos_keys[i] = rng.next_u64();
                    pawn_pos_keys[i] = rng.next_u64();
                }
                for i in 0..8 {
                    passantable_keys[i] = rng.next_u64();
                }
                for i in 0..16 {
                    castle_right_keys[i] = rng.next_u64();
                }
                let singleton = ZobristHasher {
                    king_pos_keys: RwLock::new(king_pos_keys),
                    queen_pos_keys: RwLock::new(queen_pos_keys),
                    bishop_pos_keys: RwLock::new(bishop_pos_keys),
                    rook_pos_keys: RwLock::new(rook_pos_keys),
                    knight_pos_keys: RwLock::new(knight_pos_keys),
                    pawn_pos_keys: RwLock::new(pawn_pos_keys),
                    passantable_keys: RwLock::new(passantable_keys),
                    castle_right_keys: RwLock::new(castle_right_keys),
                    black_turn_key: RwLock::new(rng.next_u64()),
                };
                SINGLETON.write(singleton);
            });
            SINGLETON.assume_init_ref()
        }
    }

    pub fn get_board_key(board: &Board) -> u64 {
        let hasher = Self::get_hasher();
        let mut key = 0;
        for i in 0..64 {
            key ^= Self::get_piece_key(hasher, i, board.get_piece_at_index(i));
        }
        key ^= Self::get_passantable_key(hasher, board.get_passantable());
        key ^= Self::get_castle_rights_key(hasher, board.get_raw_castle_rights());
        if board.get_player_turn() == PieceColor::Black {
            key ^= Self::get_black_turn_key(hasher);
        }

        key
    }

    pub fn get_piece_key(hasher: &Self, loc: u8, piece: Piece) -> u64 {
        let piece_color_offset = if piece.get_color() == PieceColor::White {0} else {64};
        match piece.get_piece_type() {
            PieceType::King => {
                return hasher.king_pos_keys.read().unwrap()[(loc + piece_color_offset) as usize];
            },
            PieceType::Queen => {
                return hasher.queen_pos_keys.read().unwrap()[(loc + piece_color_offset) as usize];
            },
            PieceType::Bishop => {
                return hasher.bishop_pos_keys.read().unwrap()[(loc + piece_color_offset) as usize];
            },
            PieceType::Rook => {
                return hasher.rook_pos_keys.read().unwrap()[(loc + piece_color_offset) as usize];
            },
            PieceType::Knight => {
                return hasher.knight_pos_keys.read().unwrap()[(loc + piece_color_offset) as usize];
            },
            PieceType::Pawn => {
                return hasher.pawn_pos_keys.read().unwrap()[(loc + piece_color_offset) as usize];
            },
            PieceType::None => {
                return 0;
            }
        }
    }

    pub fn get_passantable_key(hasher: &Self, passantable: u8) -> u64 {
        if passantable == 64 {
            return 0;
        }
        hasher.passantable_keys.read().unwrap()[(passantable % 8) as usize]
    }

    pub fn get_castle_rights_key(hasher: &Self, castle_rights: u8) -> u64 {
        hasher.castle_right_keys.read().unwrap()[castle_rights as usize]
    }

    pub fn get_black_turn_key(hasher: &Self) -> u64 {
        hasher.black_turn_key.read().unwrap().clone()
    }
}


#[allow(dead_code)]
pub struct TranspositionTable {
    hash_size: u64,

    table: HashMap<u32, TranspositionEntry>,
    repitition_table: HashMap<u64, u8>,

    hits: u64,
    requests: u64,

    replacements: u64,
    in_fail: u64,
    inserts: u64,
}

#[allow(dead_code)]
impl TranspositionTable {
    pub fn new(size_in_bytes: u64) -> Self {
        let entry_size = std::mem::size_of::<TranspositionEntry>() + 4 + 8;

        TranspositionTable {
            hash_size: size_in_bytes / entry_size as u64,
            table: HashMap::new(),
            repitition_table: HashMap::with_capacity(size_in_bytes as usize / (4 * entry_size as usize)),
            hits: 0, requests: 0,
            replacements: 0, inserts: 0, in_fail: 0
        }
    }

    pub fn insert(&mut self, entry: TranspositionEntry) -> bool {
        self.inserts += 1;

        let hash_code: u32 = (entry.full_zobrist_key % self.hash_size) as u32;
        let existing_entry_opt = self.table.get(&hash_code);
        if existing_entry_opt.is_none() {
            self.table.insert(hash_code, entry);
            return true;
        }

        if entry.depth > existing_entry_opt.unwrap().depth ||
                existing_entry_opt.unwrap().fullmove_clock + 2 < entry.fullmove_clock {
            self.table.insert(hash_code, entry);
            self.replacements += 1;
            return true;
        }
        self.in_fail += 1;
        return false;
    }

    pub fn get(&mut self, zobrist_key: u64) -> Option<TranspositionEntry> {
        self.requests += 1;

        let hash_code: u32 = (zobrist_key % self.hash_size) as u32;
        let existing_entry_opt = self.table.get(&hash_code);

        if existing_entry_opt.is_none() {
            return None;
        }

        if existing_entry_opt.unwrap().full_zobrist_key == zobrist_key {
            self.hits += 1;
            return Some(existing_entry_opt.unwrap().clone());
        }
        None
    }

    pub fn record_seen_position(&mut self, zobrist_key: u64) {
        let opt_cnt = self.repitition_table.get(&zobrist_key);
        if opt_cnt.is_none() {
            self.repitition_table.insert(zobrist_key, 1);
        } else {
            self.repitition_table.insert(zobrist_key, opt_cnt.unwrap() + 1);
        }
    }

    pub fn unsee_position(&mut self, zobrist_key: u64) {
        let opt_cnt = self.repitition_table.get(&zobrist_key);
        if opt_cnt.is_none() {
            panic!("Tried to unsee unseen position");
        } else {
            self.repitition_table.insert(zobrist_key, opt_cnt.unwrap() - 1);
        }
    }

    pub fn get_seen_count(&self, zobrist_key: u64) -> u8 {
        let opt_cnt = self.repitition_table.get(&zobrist_key);
        if opt_cnt.is_none() {
            return 0;
        } else {
            return opt_cnt.unwrap().clone();
        }
    }

    pub fn get_size(&self) -> u32 {
        (self.table.capacity() * (std::mem::size_of::<TranspositionEntry>()
            + std::mem::size_of::<u32>() + std::mem::size_of::<u64>())) as u32
    }

    pub fn get_hitrate(&self) -> f64 {
        self.hits as f64 / self.requests as f64
    }

    pub fn get_replacerate(&self) -> f64 {
        self.replacements as f64 / self.inserts as f64
    }

    pub fn get_insert_failrate(&self) -> f64 {
        self.in_fail as f64 / self.inserts as f64
    }

    pub fn clear_stats(&mut self) {
        self.hits = 0;
        self.replacements = 0;
        self.requests = 0;
        self.inserts = 0;
        self.in_fail = 0;
    }

    pub fn clear_table(&mut self) {
        self.table.clear();
        self.repitition_table.clear();
    }

    pub fn clear_seen(&mut self) {
        self.repitition_table.clear();
    }
}


#[allow(dead_code)]
#[repr(u8)]
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum ValueFlag {
    Exact,
    LowerBnd,
    UpperBnd,
}


pub struct TranspositionEntry {
    pub full_zobrist_key: u64,
    pub depth: u8,
    pub eval: f32,
    pub flag: ValueFlag,
    pub best_mv: Option<Move>,
    pub fullmove_clock: u16,
}

impl Clone for TranspositionEntry {
    fn clone(&self) -> Self {
        Self {
            full_zobrist_key: self.full_zobrist_key,
            depth: self.depth,
            eval: self.eval,
            flag: self.flag,
            best_mv: self.best_mv.clone(),
            fullmove_clock: self.fullmove_clock,
        }
    }
}
use std::{mem::MaybeUninit, sync::Once};

use nannou::rand;
use rand_chacha::{ChaCha20Rng, rand_core::RngCore};

use crate::engine::bitboard::BitBoard;



pub struct BlockerMasks {
    rook_masks: [BitBoard; 64],
    bishop_masks: [BitBoard; 64],
}

impl BlockerMasks {
    pub fn get_blocker_masks() -> &'static Self {
        static mut BLOCKERS: MaybeUninit<BlockerMasks> = MaybeUninit::uninit();
        static BLOCKER_SETUP: Once = Once::new();

        unsafe {
            BLOCKER_SETUP.call_once(|| {
                let mut rook_masks = [BitBoard::new(0); 64];
                let mut bishop_masks = [BitBoard::new(0); 64];
                for piece_loc in 0..64 {
                    let mut bishop_attacks = BitBoard::new(0);
                    for dir in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                        for i in 1..8 {
                            let attack_pos = ((piece_loc as i8) % 8 + i * dir.0, (piece_loc as i8) / 8 + i * dir.1);
                            if attack_pos.0 < 1 || attack_pos.0 > 6 || attack_pos.1 < 1 || attack_pos.1 > 6 {
                                break;
                            }
                            let attack_index = (attack_pos.1 * 8 + attack_pos.0) as u8;
                            bishop_attacks = BitBoard { board: bishop_attacks.board | (0b1 << attack_index)};
                        }
                    }

                    let mut rook_attacks = BitBoard::new(0);
                    for dir in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                        for i in 1..8 {
                            let attack_pos = ((piece_loc as i8) % 8 + i * dir.0, (piece_loc as i8) / 8 + i * dir.1);
                            if (attack_pos.0 < 0) || attack_pos.0 > 7 || attack_pos.1 < 0 || attack_pos.1 > 7 {
                                break;
                            }
                            if ((attack_pos.0 < 1 || attack_pos.0 > 6) && dir.0 != 0) || ((attack_pos.1 < 1 || attack_pos.1 > 6) && dir.1 != 0) {
                                break;
                            }
                            let attack_index = (attack_pos.1 * 8 + attack_pos.0) as u8;
                            rook_attacks = BitBoard { board: rook_attacks.board | (0b1 << attack_index)};
                        }
                    }

                    bishop_masks[piece_loc] = bishop_attacks;
                    rook_masks[piece_loc] = rook_attacks;
                }
            
                let singleton = BlockerMasks { rook_masks, bishop_masks };
                BLOCKERS.write(singleton);
            });
            BLOCKERS.assume_init_ref()
        }
    }

    pub fn get_rook_mask(masks: &Self, loc: u8) -> BitBoard {
        masks.rook_masks[loc as usize]
    }

    pub fn get_bishop_mask(masks: &Self, loc: u8) -> BitBoard {
        masks.bishop_masks[loc as usize]
    }
}

pub struct MagicBoards {
    rook_magics: [u64; 64],
    bishop_magics: [u64; 64],
    rook_attacks: Vec<Vec<BitBoard>>,
    bishop_attacks: Vec<Vec<BitBoard>>,
    rook_shift: u32,
    bishop_shift: u32,

    king_attacks: [BitBoard; 64],
    knight_attacks: [BitBoard; 64],
    white_pawn_attacks: [BitBoard; 64],
    black_pawn_attacks: [BitBoard; 64],
}

impl MagicBoards {
    pub fn get_magic_boards() -> &'static Self {
        static mut M_BOARDS: MaybeUninit<MagicBoards> = MaybeUninit::uninit();
        static M_BOARD_SETUP: Once = Once::new();
        unsafe {
            M_BOARD_SETUP.call_once(|| {
                let masks = BlockerMasks::get_blocker_masks();
                let mut rng: ChaCha20Rng = rand::SeedableRng::seed_from_u64(6421987241);

                let rook_shift = 64 - 12;
                let bishop_shift = 64 - 9;

                let mut rook_magics = [0; 64];
                let mut bishop_magics = [0; 64];
                let mut rook_attacks = vec![vec![BitBoard::new(0); 4096]; 64];
                let mut bishop_attacks = vec![vec![BitBoard::new(0); 4096]; 64];

                // Rook
                for i in 0..64 {
                    loop { // Over random magic search
                        let magic = rng.next_u64() & rng.next_u64() & rng.next_u64();

                        let mut table_valid = true;
                        let mut rook_pos_table = vec![!BitBoard::new(0); 4096];
                        let mask = BlockerMasks::get_rook_mask(masks, i);
                        let mut subset: u64 = 0;
                        loop { // Over all blocker subsets
                            let hash = subset.wrapping_mul(magic) >> rook_shift;
                            let moves = get_rook_attack_map(BitBoard::new(subset), i);
                            if !rook_pos_table[hash as usize].board == 0 {
                                rook_pos_table[hash as usize] = moves;
                            } else if rook_pos_table[hash as usize].board != moves.board {
                                table_valid = false;
                                break;
                            }
                            subset = subset.wrapping_sub(mask.board) & mask.board;
                            if subset == 0 {
                                break;
                            }
                        }

                        if table_valid {
                            rook_attacks[i as usize] = rook_pos_table;
                            rook_magics[i as usize] = magic;
                            break;
                        }
                    }
                }

                // Bishop
                for i in 0..64 {
                    loop { // Over random magic search
                        let magic = rng.next_u64() & rng.next_u64() & rng.next_u64();

                        let mut table_valid = true;
                        let mut bishop_pos_table = vec![!BitBoard::new(0); 512];
                        let mask = BlockerMasks::get_bishop_mask(masks, i);
                        let mut subset: u64 = 0;
                        loop { // Over all blocker subsets
                            let hash = subset.wrapping_mul(magic) >> bishop_shift;
                            let moves = get_bishop_attack_map(BitBoard::new(subset), i);
                            if !bishop_pos_table[hash as usize].board == 0 {
                                bishop_pos_table[hash as usize] = moves;
                            } else if bishop_pos_table[hash as usize].board != moves.board {
                                table_valid = false;
                                break;
                            }
                            subset = subset.wrapping_sub(mask.board) & mask.board;
                            if subset == 0 {
                                break;
                            }
                        }

                        if table_valid {
                            bishop_attacks[i as usize] = bishop_pos_table;
                            bishop_magics[i as usize] = magic;
                            break;
                        }
                    }
                }

                let mut king_attacks = [BitBoard::new(0); 64];
                let mut knight_attacks = [BitBoard::new(0); 64];
                let mut white_pawn_attacks = [BitBoard::new(0); 64];
                let mut black_pawn_attacks = [BitBoard::new(0); 64];

                for i in 0..64 {
                    let pawn_attack_pattern = BitBoard::new(0b00000000_00000000_00010100_00000000_00000000_00000000_00000000_00000000);
                    white_pawn_attacks[i] = pawn_attack_pattern.shift((i % 8) as i8 - 3, (i / 8) as i8 - 4);
                    black_pawn_attacks[i] = pawn_attack_pattern.shift((i % 8) as i8 - 3, (i / 8) as i8 - 6);

                    let knight_attack_pattern = BitBoard::new(0b00000000_00010100_00100010_00000000_00100010_00010100_00000000_00000000);
                    knight_attacks[i] = knight_attack_pattern.shift((i % 8) as i8 - 3, (i / 8) as i8 - 4);

                    let king_attack_pattern = BitBoard::new(0b00000000_00000000_00011100_00010100_00011100_00000000_00000000_00000000);
                    king_attacks[i] = king_attack_pattern.shift((i % 8) as i8 - 3, (i / 8) as i8 - 4);
                }

                let singleton = MagicBoards {
                    rook_magics,
                    bishop_magics,
                    rook_attacks,
                    bishop_attacks,
                    rook_shift,
                    bishop_shift,

                    king_attacks,
                    knight_attacks,
                    white_pawn_attacks,
                    black_pawn_attacks,
                };
                M_BOARDS.write(singleton);
            });
            M_BOARDS.assume_init_ref()
        }
    }

    pub fn get_bishop_attacks(loc: u8, occupancy_map: BitBoard, masks: &BlockerMasks, m_boards: &Self) -> BitBoard {
        let bishop_blocker = occupancy_map & BlockerMasks::get_bishop_mask(&masks, loc);
        let hash = bishop_blocker.board.wrapping_mul(m_boards.bishop_magics[loc as usize]) >> m_boards.bishop_shift;
        m_boards.bishop_attacks[loc as usize][hash as usize]
    }

    pub fn get_rook_attacks(loc: u8, occupancy_map: BitBoard, masks: &BlockerMasks, m_boards: &Self) -> BitBoard {
        let rook_blocker = occupancy_map & BlockerMasks::get_rook_mask(&masks, loc);
        let hash = rook_blocker.board.wrapping_mul(m_boards.rook_magics[loc as usize]) >> m_boards.rook_shift;
        m_boards.rook_attacks[loc as usize][hash as usize]
    }

    pub fn get_king_attacks(loc: u8, m_boards: &Self) -> BitBoard {
        m_boards.king_attacks[loc as usize]
    }

    pub fn get_knight_attacks(loc: u8, m_boards: &Self) -> BitBoard {
        m_boards.knight_attacks[loc as usize]
    }

    pub fn get_white_pawn_attacks(loc: u8, m_boards: &Self) -> BitBoard {
        m_boards.white_pawn_attacks[loc as usize]
    }

    pub fn get_black_pawn_attacks(loc: u8, m_boards: &Self) -> BitBoard {
        m_boards.black_pawn_attacks[loc as usize]
    }
}

fn get_rook_attack_map(blockers: BitBoard, loc: u8) -> BitBoard {
    let mut rook_attacks = BitBoard::new(0);
    for dir in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
        for i in 1..8 {
            let attack_pos = ((loc as i8) % 8 + i * dir.0, (loc as i8) / 8 + i * dir.1);
            if attack_pos.0 < 0 || attack_pos.0 > 7 || attack_pos.1 < 0 || attack_pos.1 > 7 {
                break;
            }
            let attack_target_mask = 0b1 << (attack_pos.1 * 8 + attack_pos.0) as u8;
            rook_attacks = BitBoard { board: rook_attacks.board | attack_target_mask};
            if blockers.board & attack_target_mask != 0 {
                break;
            }
        }
    }
    rook_attacks
}

fn get_bishop_attack_map(blockers: BitBoard, loc: u8) -> BitBoard {
    let mut bishop_attacks = BitBoard::new(0);
    for dir in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
        for i in 1..8 {
            let attack_pos = ((loc as i8) % 8 + i * dir.0, (loc as i8) / 8 + i * dir.1);
            if attack_pos.0 < 0 || attack_pos.0 > 7 || attack_pos.1 < 0 || attack_pos.1 > 7 {
                break;
            }
            let attack_target_mask = 0b1 << (attack_pos.1 * 8 + attack_pos.0) as u8;
            bishop_attacks = BitBoard { board: bishop_attacks.board | attack_target_mask};
            if blockers.board & attack_target_mask != 0 {
                break;
            }
        }
    }
    bishop_attacks
}

#[cfg(test)]
mod magic_board_test {
    use crate::engine::{board::Board, board_serdes::BoardSerDes, piece::PieceColor, bitboard::BitBoard};

    use super::{MagicBoards, BlockerMasks};

    #[test]
    fn rook_edge_mask_test() {
        let masks = BlockerMasks::get_blocker_masks();
        let rook_edge_mask = BlockerMasks::get_rook_mask(masks, 31);
        assert_eq!(rook_edge_mask.board, 0b00000000_10000000_10000000_10000000_01111110_10000000_10000000_00000000);
    }

    #[ignore]
    #[test]
    fn build_tables_test() {
        let b = Board::from_fen("8/3k4/8/5P2/3R2BR/8/3K4/8 w - -".to_string());
        let oc_map = (b.get_player_occupancy_map(PieceColor::White)
                    | b.get_player_occupancy_map(PieceColor::Black))
                    & !BitBoard::new(0b1 << b.get_piece_loc_by_index(16));
        let masks = BlockerMasks::get_blocker_masks();
        let m_boards = MagicBoards::get_magic_boards();
        let rook_attack = MagicBoards::get_rook_attacks(27, oc_map, &masks, m_boards);
        let bishop_attack = MagicBoards::get_bishop_attacks(30, oc_map, masks, m_boards);
        let far_rook_attack = MagicBoards::get_rook_attacks(31, oc_map, masks, m_boards);
        assert_eq!(rook_attack.board, 0b00001000_00001000_00001000_00001000_01110111_00001000_00001000_00000000);
        assert_eq!(bishop_attack.board, 0b00000000_00000000_00000000_10100000_00000000_10100000_00010000_00001000);
        assert_eq!(far_rook_attack.board, 0b10000000_10000000_10000000_10000000_01000000_10000000_10000000_10000000);
    }
}
use crate::engine::{board::Board, bitboard::BitBoard, piece::{PieceType, Piece, PieceColor}, chess_move::Move};

pub struct Rules;

impl Rules {
    #[allow(dead_code)]
    pub fn get_has_won(board: &Board) -> i8 {
        if board.get_halfmove_clock() > 100 {
            return -2;
        }
        let mvs = Rules::get_all_moves(board);
        if mvs.is_empty() {
            if Rules::is_in_check(board) {
                return if board.get_player_turn() == PieceColor::White {1} else {-1};
            }
            // Stalemate
            return -2;
        }
        0
    }

    pub fn is_in_check(board: &Board) -> bool {
        let king_loc = board.get_piece_loc_by_index(if board.get_player_turn() == PieceColor::White {0u8} else {16u8});
        let (push_mask, cap_mask) = Rules::get_push_capture_masks(board, king_loc);
        !(cap_mask.board == 0xFFFFFFFFFFFFFFFF && push_mask.board == 0xFFFFFFFFFFFFFFFF)
    }

    pub fn get_all_moves(board: &Board) -> Vec<Move> {
        let piece_index_start = if board.get_player_turn() == PieceColor::White {0u8} else {16u8};
        let opponent_attack_map = board.get_player_attack_map(!board.get_player_turn());
        let friendly_occupancy = board.get_player_occupancy_map(board.get_player_turn());
        let opponent_occupancy = board.get_player_occupancy_map(!board.get_player_turn());

        let king_loc = board.get_piece_loc_by_index(piece_index_start);
        let (push_mask, cap_mask) = Rules::get_push_capture_masks(board, king_loc);
        let push_or_cap = push_mask | cap_mask;

        let pin_masks = Rules::get_pin_masks(board, friendly_occupancy, opponent_occupancy, king_loc);

        let mut moves: Vec<Move> = vec![];
        for p_ind in piece_index_start..(piece_index_start + 16) {
            
            let loc = board.get_piece_loc_by_index(p_ind);
            if loc == 64 {
                continue;
            }
            let piece = board.get_piece_at_index(loc);
            let naive_am = board.get_attack_map_by_index(p_ind);

            match piece.get_piece_type() {
                PieceType::King => {
                    let valid_moves = naive_am & !opponent_attack_map & !friendly_occupancy;
                    moves.append(&mut Rules::build_moves_from_bitboard(valid_moves, p_ind, 8));
                    //println!("{} at {} moves: {}", piece.get_string(), loc, valid_moves.get_string());

                    if push_mask.board == 0 && cap_mask.board == 0 {
                        // Double check, only king moves are valid
                        return moves;
                    }
                },
                PieceType::Queen => {
                    let valid_moves = naive_am & !friendly_occupancy & push_or_cap & pin_masks[(p_ind - piece_index_start) as usize];
                    moves.append(&mut Rules::build_moves_from_bitboard(valid_moves, p_ind, 8));
                    //println!("{} at {} moves: {}", piece.get_string(), loc, valid_moves.get_string());
                },
                PieceType::Bishop => {
                    let valid_moves = naive_am & !friendly_occupancy & push_or_cap & pin_masks[(p_ind - piece_index_start) as usize];
                    moves.append(&mut Rules::build_moves_from_bitboard(valid_moves, p_ind, 8));
                    //println!("{} at {} moves: {}", piece.get_string(), loc, valid_moves.get_string());
                },
                PieceType::Rook => {
                    let valid_moves = naive_am & !friendly_occupancy & push_or_cap & pin_masks[(p_ind - piece_index_start) as usize];
                    moves.append(&mut Rules::build_moves_from_bitboard(valid_moves, p_ind, 8));
                    //println!("{} at {} moves: {}", piece.get_string(), loc, valid_moves.get_string());
                },
                PieceType::Knight => {
                    let valid_moves = naive_am & !friendly_occupancy & push_or_cap & pin_masks[(p_ind - piece_index_start) as usize];
                    moves.append(&mut Rules::build_moves_from_bitboard(valid_moves, p_ind, 8));
                    //println!("{} at {} moves: {}", piece.get_string(), loc, valid_moves.get_string());
                },
                PieceType::Pawn => {
                    let mut naive_push = BitBoard::new(0b1 << loc).shift(0, 1 - piece_index_start as i8 / 8);
                    let pawn_double_push_rank = (loc / 8 == 1 && board.get_player_turn() == PieceColor::White)
                        || (loc / 8 == 6 && board.get_player_turn() == PieceColor::Black);
                    if (naive_push & !friendly_occupancy & !opponent_occupancy).board != 0 && pawn_double_push_rank {
                        naive_push = naive_push | BitBoard::new(0b1 << loc).shift(0, 2 - piece_index_start as i8 / 4);
                    }
                    //println!("Naive push board: {}", naive_push.get_string());
                    //println!("Pin mask board: {}", pin_masks[(p_ind - piece_index_start) as usize].get_string());
                    let valid_pushes = naive_push & !friendly_occupancy & !opponent_occupancy & push_mask & pin_masks[(p_ind - piece_index_start) as usize];
                    //println!("Valid push board: {}", valid_pushes.get_string());
                    let valid_captures = naive_am & opponent_occupancy & cap_mask & pin_masks[(p_ind - piece_index_start) as usize];
                    //println!("Valid cap board: {}", valid_captures.get_string());
                    let valid_moves = valid_pushes | valid_captures;
                    moves.append(&mut Rules::build_moves_from_bitboard(valid_moves, p_ind, if board.get_player_turn() == PieceColor::White {7} else {0}));
                    //println!("{} at {} moves: {}", piece.get_string(), loc, valid_moves.get_string());
                    // TODO: promotion
                },
                PieceType::None => {
                    panic!()
                }
            }
        }

        // Castling
        if cap_mask.board == 0xFFFFFFFFFFFFFFFF && push_mask.board == 0xFFFFFFFFFFFFFFFF {
            if board.get_right_castle_rights() {
                let castle_mask = if board.get_player_turn() == PieceColor::White
                    {BitBoard::new(0b1100000)} else {BitBoard::new(0b1100000 << (7*8))};
                if (castle_mask & (friendly_occupancy | opponent_occupancy | opponent_attack_map)).board == 0 {
                    moves.push(Move { moving_piece_index: piece_index_start,
                        to_loc_index: if board.get_player_turn() == PieceColor::White {6} else {62},
                        promote_to: PieceType::None,
                        is_passante: false,
                        is_left_castle: false,
                        is_right_castle: true });
                    //println!("Can castle right");
                }
            }
            if board.get_left_castle_rights() {
                let castle_mask = if board.get_player_turn() == PieceColor::White
                    {BitBoard::new(0b1110)} else {BitBoard::new(0b1110 << (7*8))};
                let king_mask = if board.get_player_turn() == PieceColor::White
                    {BitBoard::new(0b1100)} else {BitBoard::new(0b1100 << (7*8))};
                if (castle_mask & (friendly_occupancy | opponent_occupancy)).board == 0
                        && (king_mask & opponent_attack_map).board == 0 {
                    moves.push(Move { moving_piece_index: piece_index_start,
                        to_loc_index: if board.get_player_turn() == PieceColor::White {2} else {58},
                        promote_to: PieceType::None,
                        is_passante: false,
                        is_left_castle: true,
                        is_right_castle: false });
                    //println!("Can castle left");
                }
            }
        }
        
        // En Passante
        let passantable = board.get_passantable();
        //println!("Passantable: {}", passantable);
        if passantable != 64 {
            let passante_mask = BitBoard::new(0b1 << passantable);
            let capture_piece_loc = if board.get_player_turn() == PieceColor::White {passantable - 8} else {passantable + 8};

            if (BitBoard::new(0b1 << capture_piece_loc) & cap_mask).board == 0 && (passante_mask & push_mask).board == 0 {
                // Passante would leave existing check
                //println!("Can't passant due to check");
                //println!("Push mask: {}", push_mask.get_string());
                //println!("Capture mask: {}", cap_mask.get_string());
                //println!("Passant capture: {}", BitBoard::new(0b1 << capture_piece_loc).get_string());
                return moves;
            }

            let left_passantable_loc = if capture_piece_loc % 8 > 0 {capture_piece_loc - 1} else {64};
            let right_passantable_loc = if capture_piece_loc % 8 < 7 {capture_piece_loc + 1} else {64};

            if left_passantable_loc != 64 {
                let left_passantable_piece = board.get_piece_at_index(left_passantable_loc);
                if left_passantable_piece.get_piece_type() == PieceType::Pawn && left_passantable_piece.get_color() == board.get_player_turn() {
                    let left_ind = board.get_piece_index_by_loc(left_passantable_loc);
                    let would_discover_check = Rules::would_passante_discover_check(board, capture_piece_loc, left_passantable_loc, king_loc);
                    let valid_move = passante_mask & pin_masks[(left_ind - piece_index_start) as usize];
                    if !would_discover_check && valid_move.board != 0 {
                        moves.push(Move {
                            moving_piece_index: left_ind,
                            to_loc_index: passantable,
                            promote_to: PieceType::None,
                            is_passante: true,
                            is_left_castle: false,
                            is_right_castle: false });
                        //println!("{} at {} can en passante to {}", left_passantable_piece.get_string(), left_passantable_loc, passantable);
                    } else {
                        //println!("Can't passante due to discovered check or existing pin");
                    }
                }
            }
            if right_passantable_loc != 64 {
                let right_passantable_piece = board.get_piece_at_index(right_passantable_loc);
                if right_passantable_piece.get_piece_type() == PieceType::Pawn && right_passantable_piece.get_color() == board.get_player_turn() {
                    let right_ind = board.get_piece_index_by_loc(right_passantable_loc);
                    let would_discover_check = Rules::would_passante_discover_check(board, capture_piece_loc, right_passantable_loc, king_loc);
                    let valid_move = passante_mask & pin_masks[(right_ind - piece_index_start) as usize];
                    if !would_discover_check && valid_move.board != 0 {
                        moves.push(Move {
                            moving_piece_index: right_ind,
                            to_loc_index: passantable,
                            promote_to: PieceType::None,
                            is_passante: true,
                            is_left_castle: false,
                            is_right_castle: false });
                        //println!("{} at {} can en passante to {}", right_passantable_piece.get_string(), right_passantable_loc, passantable);
                    } else {
                        //println!("Can't passante due to discovered check or existing pin");
                    }
                }
            }
        }

        moves
    }

    fn build_moves_from_bitboard(mut valid_move_tos: BitBoard, moving_piece_index: u8, promotion_rank: u8) -> Vec<Move> {
        let mut moves: Vec<Move> = vec![];
        while valid_move_tos.board != 0 {
            let move_to_loc = valid_move_tos.board.trailing_zeros() as u8;
            valid_move_tos = valid_move_tos & BitBoard::new(!(0b1 << move_to_loc));
            if move_to_loc / 8 == promotion_rank {
                moves.push(Move {
                    moving_piece_index,
                    promote_to: PieceType::Queen,
                    to_loc_index: move_to_loc,
                    is_passante: false,
                    is_left_castle: false,
                    is_right_castle: false,
                });
                moves.push(Move {
                    moving_piece_index,
                    promote_to: PieceType::Rook,
                    to_loc_index: move_to_loc,
                    is_passante: false,
                    is_left_castle: false,
                    is_right_castle: false,
                });
                moves.push(Move {
                    moving_piece_index,
                    promote_to: PieceType::Bishop,
                    to_loc_index: move_to_loc,
                    is_passante: false,
                    is_left_castle: false,
                    is_right_castle: false,
                });
                moves.push(Move {
                    moving_piece_index,
                    promote_to: PieceType::Knight,
                    to_loc_index: move_to_loc,
                    is_passante: false,
                    is_left_castle: false,
                    is_right_castle: false,
                });
            } else {
                moves.push(Move {
                    moving_piece_index,
                    promote_to: PieceType::None,
                    to_loc_index: move_to_loc,
                    is_passante: false,
                    is_left_castle: false,
                    is_right_castle: false,
                });
            }
        }
        moves
    }

    fn would_passante_discover_check(board: &Board, pawn1_loc: u8, pawn2_loc: u8, king_loc: u8) -> bool {
        if king_loc / 8 != pawn1_loc / 8 {
            return false;
        }
        let king_pos = ((king_loc % 8) as i8, (king_loc / 8) as i8);
        let x_dir = ((pawn1_loc % 8) as i8 - (king_loc % 8) as i8).signum();
        for i in 1..8 {
            let ray_pos = (king_pos.0 + i * x_dir, king_pos.1);
            if ray_pos.0 < 0 || ray_pos.1 > 7 {
                break;
            }
            let ray_loc = ray_pos.1 as u8 * 8 + ray_pos.0 as u8;
            if ray_loc == pawn1_loc || ray_loc == pawn2_loc {
                continue;
            }
            let hit_piece = board.get_piece_at_index(ray_loc);
            if hit_piece.get_piece_type() == PieceType::None {
                continue;
            }
            if (hit_piece.get_piece_type() == PieceType::Rook || hit_piece.get_piece_type() == PieceType::Queen)
                    && hit_piece.get_color() != board.get_player_turn() {
                return true;
            }
            //println!("Hit piece that isn't enemy rook or queen");
            return false;
        }
        //println!("Completed ray without hits");
        false
    }

    fn get_push_capture_masks(board: &Board, king_loc: u8) -> (BitBoard, BitBoard) {
        let attacker_index_iterator = if board.get_player_turn() == PieceColor::White {16..32} else {0..16};
        let king_bb = BitBoard::new(0b1 << king_loc);
        let mut checker_ind = 33;
        for attacker_index in attacker_index_iterator {
            if (king_bb & board.get_attack_map_by_index(attacker_index)).board > 0 {
                if checker_ind != 33 {
                    // Double check, no valid push or capture
                    return (BitBoard::new(0), BitBoard::new(0));
                }
                checker_ind = attacker_index;
            }
        }
        if checker_ind == 33 {
            // No check, other piece moves unrestricted
            return (BitBoard::new(0xFFFFFFFFFFFFFFFF), BitBoard::new(0xFFFFFFFFFFFFFFFF));
        }
        // Return capture BB one-hot at checker pos, push along ray if applicable
        let cap_loc = board.get_piece_loc_by_index(checker_ind);
        let cap_piece = board.get_piece_at_index(cap_loc);
        let cap_bb = BitBoard::new(0b1 << cap_loc);
        let cap_type = cap_piece.get_piece_type();
        if cap_type == PieceType::Bishop || cap_type == PieceType::Rook || cap_type == PieceType::Queen {
            return (Rules::get_ray(cap_loc, king_loc), cap_bb);
        }
        // If checker isn't a slider, no pushing possible
        (BitBoard::new(0), cap_bb)
    }

    fn get_ray(loc1: u8, loc2: u8) -> BitBoard {
        let pos1 = (loc1 as i8 % 8, loc1 as i8 / 8);
        let pos2 = (loc2 as i8 % 8, loc2 as i8 / 8);
        let dir = ((pos2.0 - pos1.0).signum(), (pos2.1 - pos1.1).signum());
        let ray_len = (pos2.0 - pos1.0).abs().max((pos2.1 - pos1.1).abs());

        let mut ray_bb = BitBoard::new(0);
        for i in 1..ray_len {
            let ray_pos = (pos1.0 + dir.0 * i, pos1.1 + dir.1 * i);
            //println!("{}, {}", ray_pos.0, ray_pos.1);
            ray_bb = ray_bb | BitBoard { board: 0b1 << (ray_pos.1 as u8 * 8 + ray_pos.0 as u8) }
        }
        //println!("Ray bb: {}", ray_bb.get_string());
        ray_bb
    }

    fn attack_vector_exists(king_loc: u8, attacker_loc: u8, attacker_type: PieceType) -> bool {
        let king_pos = (king_loc as i8 % 8, king_loc as i8 / 8);
        let attacker_pos = (attacker_loc as i8 % 8, attacker_loc as i8 / 8);
        let ray = (attacker_pos.0 - king_pos.0, attacker_pos.1 - king_pos.1);
        ((ray.0 == 0 || ray.1 == 0) && (attacker_type == PieceType::Rook || attacker_type == PieceType::Queen))
            || (ray.0.abs() == ray.1.abs() && (attacker_type == PieceType::Bishop || attacker_type == PieceType::Queen))
    }

    fn get_pin_masks(board: &Board, friendly_occupancy: BitBoard, opponent_occupancy: BitBoard, king_loc: u8) -> [BitBoard; 16] {
        let mut pin_masks = [BitBoard::new(0xFFFFFFFFFFFFFFFF); 16];
        let attacker_index_start = if board.get_player_turn() == PieceColor::White {16} else {0};
        for attacker_index in attacker_index_start..(attacker_index_start + 16) {
            let attacker_loc = board.get_piece_loc_by_index(attacker_index);
            if attacker_loc == 64 {
                continue;
            }
            let attacker = board.get_piece_at_index(attacker_loc);

            if Rules::attack_vector_exists(king_loc, attacker_loc, attacker.get_piece_type()) {
                //println!("Found potential pin ray");
                let potential_pin_ray = Rules::get_ray(king_loc, attacker_loc);
                if (potential_pin_ray & opponent_occupancy).board != 0 {
                    //println!("Pin ray blocked by opponent's piece");
                    continue;
                }
                let pins = potential_pin_ray & friendly_occupancy;
                if pins.board.count_ones() != 1 {
                    //println!("Pin ray doesn't contain one friendly");
                    continue;
                }
                let pin_loc = pins.board.trailing_zeros();
                let pin_index = board.get_piece_index_by_loc(pin_loc as u8);
                //println!("Adding pin ray to pinned piece at {}", pin_loc);
                pin_masks[(pin_index - (attacker_index_start ^ 0b00010000)) as usize] = potential_pin_ray | BitBoard::new(0b1 << attacker_loc)
            }
        }
        pin_masks
    }

    pub fn generate_attack_bitboard(board: &Board, piece: Piece, loc: u8) -> BitBoard {
        match piece.get_piece_type() {
            PieceType::King => {
                let king_attack_pattern = BitBoard::new(0b00000000_00000000_00011100_00010100_00011100_00000000_00000000_00000000);
                return king_attack_pattern.shift((loc % 8) as i8 - 3, (loc / 8) as i8 - 4);
            },
            PieceType::Queen => {
                let eq_rook = Piece::get_none().set_piece_type(PieceType::Rook).set_color(piece.get_color());
                let eq_bish = Piece::get_none().set_piece_type(PieceType::Bishop).set_color(piece.get_color());
                return Rules::generate_attack_bitboard(board, eq_bish, loc)
                    | Rules::generate_attack_bitboard(board, eq_rook, loc);
            },
            PieceType::Bishop => {
                let mut bishop_attacks = BitBoard::new(0);
                for dir in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                    for i in 1..8 {
                        let attack_pos = ((loc as i8) % 8 + i * dir.0, (loc as i8) / 8 + i * dir.1);
                        if attack_pos.0 < 0 || attack_pos.0 > 7 || attack_pos.1 < 0 || attack_pos.1 > 7 {
                            break;
                        }
                        let attack_index = (attack_pos.1 * 8 + attack_pos.0) as u8;
                        bishop_attacks = BitBoard { board: bishop_attacks.board | (0b1 << attack_index)};
                        let targeted_piece = board.get_piece_at_index(attack_index);
                        if !(targeted_piece.is_none() ||
                                (targeted_piece.get_piece_type() == PieceType::King)
                                && targeted_piece.get_color() != piece.get_color()) {
                            break;
                        }
                    }
                }
                return bishop_attacks;
            },
            PieceType::Rook => {
                let mut rook_attacks = BitBoard::new(0);
                for dir in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                    for i in 1..8 {
                        let attack_pos = ((loc as i8) % 8 + i * dir.0, (loc as i8) / 8 + i * dir.1);
                        if attack_pos.0 < 0 || attack_pos.0 > 7 || attack_pos.1 < 0 || attack_pos.1 > 7 {
                            break;
                        }
                        let attack_index = (attack_pos.1 * 8 + attack_pos.0) as u8;
                        rook_attacks = BitBoard { board: rook_attacks.board | (0b1 << attack_index)};
                        let targeted_piece = board.get_piece_at_index(attack_index);
                        if !(targeted_piece.is_none() ||
                                (targeted_piece.get_piece_type() == PieceType::King)
                                && targeted_piece.get_color() != piece.get_color()) {
                            break;
                        }
                    }
                }
                return rook_attacks;
            },
            PieceType::Knight => {
                let knight_attack_pattern = BitBoard::new(0b00000000_00010100_00100010_00000000_00100010_00010100_00000000_00000000);
                return knight_attack_pattern.shift((loc % 8) as i8 - 3, (loc / 8) as i8 - 4);
            },
            PieceType::Pawn => {
                let pawn_attack_pattern = BitBoard::new(0b00000000_00000000_00010100_00000000_00000000_00000000_00000000_00000000);
                match piece.get_color() {
                    PieceColor::White => {
                        return pawn_attack_pattern.shift((loc % 8) as i8 - 3, (loc / 8) as i8 - 4);
                    },
                    PieceColor::Black => {
                        return pawn_attack_pattern.shift((loc % 8) as i8 - 3, (loc / 8) as i8 - 6);
                    }
                }
            },
            _ => {
                panic!()
            }
        }
    }
}
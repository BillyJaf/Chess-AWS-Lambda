use shakmaty::{Chess, Color, Position, Role};

use crate::{types::GameOver, utils::game_over};

pub const WIN_SCORE: i32 = 1_000_000;
pub const LOSS_SCORE: i32 = -1_000_000;
pub const DRAW_SCORE: i32 = 0;

const ENDGAME_MATERIAL_THRESHOLD: i32 = 30;

const PAWN_VALUE: i32 = 100;
const KNIGHT_VALUE: i32 = 320;
const BISHOP_VALUE: i32 = 330;
const ROOK_VALUE: i32 = 500;
const QUEEN_VALUE: i32 = 900;
const KING_VALUE: i32 = 20_000;

pub fn heuristic(pos: &Chess, bot_colour: Color, ply: u8) -> i32 {
    if let Some(outcome) = game_over(pos) {
        let ply = i32::from(ply);
        return match outcome {
            GameOver::Stalemate | GameOver::InsufficientMaterial | GameOver::FiftyMoveRule => {
                DRAW_SCORE
            }
            GameOver::White => {
                if bot_colour == Color::White {
                    WIN_SCORE - ply
                } else {
                    LOSS_SCORE + ply
                }
            }
            GameOver::Black => {
                if bot_colour == Color::Black {
                    WIN_SCORE - ply
                } else {
                    LOSS_SCORE + ply
                }
            }
        };
    }

    // Count the pieces on board by traditional evaluation.
    // This is used to determine if the game is early or end (for king evaluation).
    // We discard kings from this evaluation.
    let mut traditional_piece_value = 0;

    for (_, piece) in pos.board().iter() {
        match piece.role {
            Role::Pawn => traditional_piece_value += 1,
            Role::Knight | Role::Bishop => traditional_piece_value += 3,
            Role::Rook => traditional_piece_value += 5,
            Role::Queen => traditional_piece_value += 9,
            Role::King => continue,
        }
    }

    // Threshold for the game to be considered endgame.
    // This is subject to scrutiny / changing.
    let is_endgame = traditional_piece_value <= ENDGAME_MATERIAL_THRESHOLD;

    let mut evaluation = 0;

    for (sq, piece) in pos.board().iter() {
        let square_index = usize::from(sq);
        evaluation += match piece.role {
            Role::Pawn => pawn_value(piece.color, bot_colour, square_index),
            Role::Knight => knight_value(piece.color, bot_colour, square_index),
            Role::Bishop => bishop_value(piece.color, bot_colour, square_index),
            Role::Rook => rook_value(piece.color, bot_colour, square_index),
            Role::Queen => queen_value(piece.color, bot_colour, square_index),
            Role::King => {
                if is_endgame {
                    king_end_value(piece.color, bot_colour, square_index)
                } else {
                    king_early_value(piece.color, bot_colour, square_index)
                }
            }
        };
    }

    evaluation
}

fn pawn_value(piece_colour: Color, bot_colour: Color, square_index: usize) -> i32 {
    let pawn_square_evaluation = if piece_colour == Color::Black {
        BLACK_PAWN_EVALUATION[square_index] as i32
    } else {
        WHITE_PAWN_EVALUATION[square_index] as i32
    };

    if piece_colour == bot_colour {
        PAWN_VALUE + pawn_square_evaluation
    } else {
        -(PAWN_VALUE + pawn_square_evaluation)
    }
}

fn knight_value(piece_colour: Color, bot_colour: Color, square_index: usize) -> i32 {
    let knight_square_evaluation = if piece_colour == Color::Black {
        BLACK_KNIGHT_EVALUATION[square_index] as i32
    } else {
        WHITE_KNIGHT_EVALUATION[square_index] as i32
    };

    if piece_colour == bot_colour {
        KNIGHT_VALUE + knight_square_evaluation
    } else {
        -(KNIGHT_VALUE + knight_square_evaluation)
    }
}

fn bishop_value(piece_colour: Color, bot_colour: Color, square_index: usize) -> i32 {
    let bishop_square_evaluation = if piece_colour == Color::Black {
        BLACK_BISHOP_EVALUATION[square_index] as i32
    } else {
        WHITE_BISHOP_EVALUATION[square_index] as i32
    };

    if piece_colour == bot_colour {
        BISHOP_VALUE + bishop_square_evaluation
    } else {
        -(BISHOP_VALUE + bishop_square_evaluation)
    }
}

fn rook_value(piece_colour: Color, bot_colour: Color, square_index: usize) -> i32 {
    let rook_square_evaluation = if piece_colour == Color::Black {
        BLACK_ROOK_EVALUATION[square_index] as i32
    } else {
        WHITE_ROOK_EVALUATION[square_index] as i32
    };

    if piece_colour == bot_colour {
        ROOK_VALUE + rook_square_evaluation
    } else {
        -(ROOK_VALUE + rook_square_evaluation)
    }
}

fn queen_value(piece_colour: Color, bot_colour: Color, square_index: usize) -> i32 {
    let queen_square_evaluation = if piece_colour == Color::Black {
        BLACK_QUEEN_EVALUATION[square_index] as i32
    } else {
        WHITE_QUEEN_EVALUATION[square_index] as i32
    };

    if piece_colour == bot_colour {
        QUEEN_VALUE + queen_square_evaluation
    } else {
        -(QUEEN_VALUE + queen_square_evaluation)
    }
}

fn king_early_value(piece_colour: Color, bot_colour: Color, square_index: usize) -> i32 {
    let king_square_evaluation = if piece_colour == Color::Black {
        BLACK_KING_EARLY_EVALUATION[square_index] as i32
    } else {
        WHITE_KING_EARLY_EVALUATION[square_index] as i32
    };

    if piece_colour == bot_colour {
        KING_VALUE + king_square_evaluation
    } else {
        -(KING_VALUE + king_square_evaluation)
    }
}

fn king_end_value(piece_colour: Color, bot_colour: Color, square_index: usize) -> i32 {
    let king_square_evaluation = if piece_colour == Color::Black {
        BLACK_KING_END_EVALUATION[square_index] as i32
    } else {
        WHITE_KING_END_EVALUATION[square_index] as i32
    };

    if piece_colour == bot_colour {
        KING_VALUE + king_square_evaluation
    } else {
        -(KING_VALUE + king_square_evaluation)
    }
}

// The following value arrays are from: https://www.chessprogramming.org/Simplified_Evaluation_Function
// Note, the rows in the board are setup in reverse order, but not the columns.
// i.e. the first eight entries in the array are the last eight from the website (the columns remain unchanged).
//
// The setup of the board is:           A1,  B1,  C1,  D1,  E1,  F1,  G1,  H1,
//                                      A2,  B2,  C2,  D2,  E2,  F2,  G2,  H2,
//                                      A3,  B3,  C3,  D3,  E3,  F3,  G3,  H3,
//                                      A4,  B4,  C4,  D4,  E4,  F4,  G4,  H4,
//                                      A5,  B5,  C5,  D5,  E5,  F5,  G5,  H5,
//                                      A6,  B6,  C6,  D6,  E6,  F6,  G6,  H6,
//                                      A7,  B7,  C7,  D7,  E7,  F7,  G7,  H7,
//                                      A8,  B8,  C8,  D8,  E8,  F8,  G8,  H8,
//
// The reasoning for this decision is that shakmaty indexes square A1 = 0, B1 = 1...
// If the board was setup normally, then the square A8 would be indexed with 0.
// This arrangement allows for shakmaty square indexes to be used directly into the evaluation table.
// This is true for every evaluation. The black evaluation is the reverse of the white evaluation.

#[rustfmt::skip]
static WHITE_PAWN_EVALUATION: [i8; 64] = [
     0,   0,   0,   0,   0,   0,   0,   0,
     5,  10,  10, -20, -20,  10,  10,   5,
     5,  -5, -10,   0,   0, -10,  -5,   5,
     0,   0,   0,  20,  20,   0,   0,   0,
     5,   5,  10,  25,  25,  10,   5,   5,
    10,  10,  20,  30,  30,  20,  10,  10,
    50,  50,  50,  50,  50,  50,  50,  50,
     0,   0,   0,   0,   0,   0,   0,   0,
];

#[rustfmt::skip]
static BLACK_PAWN_EVALUATION: [i8; 64] = [
     0,   0,   0,   0,   0,   0,   0,   0,
    50,  50,  50,  50,  50,  50,  50,  50,
    10,  10,  20,  30,  30,  20,  10,  10,
     5,   5,  10,  25,  25,  10,   5,   5,
     0,   0,   0,  20,  20,   0,   0,   0,
     5,  -5, -10,   0,   0, -10,  -5,   5,
     5,  10,  10, -20, -20,  10,  10,   5,
     0,   0,   0,   0,   0,   0,   0,   0,
];

#[rustfmt::skip]
static WHITE_KNIGHT_EVALUATION: [i8; 64] = [
    -50, -40, -30, -30, -30, -30, -40, -50,
    -40, -20,   0,   5,   5,   0, -20, -40,
    -30,   5,  10,  15,  15,  10,   5, -30,
    -30,   0,  15,  20,  20,  15,   0, -30,
    -30,   5,  15,  20,  20,  15,   5, -30,
    -30,   0,  10,  15,  15,  10,   0, -30,
    -40, -20,   0,   0,   0,   0, -20, -40,
    -50, -40, -30, -30, -30, -30, -40, -50,
];

#[rustfmt::skip]
static BLACK_KNIGHT_EVALUATION: [i8; 64] = [
    -50, -40, -30, -30, -30, -30, -40, -50,
    -40, -20,   0,   0,   0,   0, -20, -40,
    -30,   0,  10,  15,  15,  10,   0, -30,
    -30,   5,  15,  20,  20,  15,   5, -30,
    -30,   0,  15,  20,  20,  15,   0, -30,
    -30,   5,  10,  15,  15,  10,   5, -30,
    -40, -20,   0,   5,   5,   0, -20, -40,
    -50, -40, -30, -30, -30, -30, -40, -50,
];

#[rustfmt::skip]
static WHITE_BISHOP_EVALUATION: [i8; 64] = [
    -20, -10, -10, -10, -10, -10, -10, -20,
    -10,   5,   0,   0,   0,   0,   5, -10,
    -10,  10,  10,  10,  10,  10,  10, -10,
    -10,   0,  10,  10,  10,  10,   0, -10,
    -10,   5,   5,  10,  10,   5,   5, -10,
    -10,   0,   5,  10,  10,   5,   0, -10,
    -10,   0,   0,   0,   0,   0,   0, -10,
    -20, -10, -10, -10, -10, -10, -10, -20,
];

#[rustfmt::skip]
static BLACK_BISHOP_EVALUATION: [i8; 64] = [
    -20, -10, -10, -10, -10, -10, -10, -20,
    -10,   0,   0,   0,   0,   0,   0, -10,
    -10,   0,   5,  10,  10,   5,   0, -10,
    -10,   5,   5,  10,  10,   5,   5, -10,
    -10,   0,  10,  10,  10,  10,   0, -10,
    -10,  10,  10,  10,  10,  10,  10, -10,
    -10,   5,   0,   0,   0,   0,   5, -10,
    -20, -10, -10, -10, -10, -10, -10, -20,
];

#[rustfmt::skip]
static WHITE_ROOK_EVALUATION: [i8; 64] = [
     0,  0,  0,  5,  5,  0,  0,  0,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     5, 10, 10, 10, 10, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0,
];

#[rustfmt::skip]
static BLACK_ROOK_EVALUATION: [i8; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10, 10, 10, 10, 10,  5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     0,  0,  0,  5,  5,  0,  0,  0,
];

#[rustfmt::skip]
static WHITE_QUEEN_EVALUATION: [i8; 64] = [
    -20, -10, -10, -5, -5, -10, -10, -20,
    -10,   0,   5,  0,  0,   0,   0, -10,
    -10,   5,   5,  5,  5,   5,   0, -10,
      0,   0,   5,  5,  5,   5,   0,  -5,
     -5,   0,   5,  5,  5,   5,   0,  -5,
    -10,   0,   5,  5,  5,   5,   0, -10,
    -10,   0,   0,  0,  0,   0,   0, -10,
    -20, -10, -10, -5, -5, -10, -10, -20,
];

#[rustfmt::skip]
static BLACK_QUEEN_EVALUATION: [i8; 64] = [
    -20, -10, -10, -5, -5, -10, -10, -20,
    -10,   0,   0,  0,  0,   0,   0, -10,
    -10,   0,   5,  5,  5,   5,   0, -10,
     -5,   0,   5,  5,  5,   5,   0,  -5,
      0,   0,   5,  5,  5,   5,   0,  -5,
    -10,   5,   5,  5,  5,   5,   0, -10,
    -10,   0,   5,  0,  0,   0,   0, -10,
    -20, -10, -10, -5, -5, -10, -10, -20,
];

#[rustfmt::skip]
static WHITE_KING_EARLY_EVALUATION: [i8; 64] = [
     20,  30,  10,   0,   0,  10,  30,  20,
     20,  20,   0,   0,   0,   0,  20,  20,
    -10, -20, -20, -20, -20, -20, -20, -10,
    -20, -30, -30, -40, -40, -30, -30, -20,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
];

#[rustfmt::skip]
static BLACK_KING_EARLY_EVALUATION: [i8; 64] = [
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -30, -40, -40, -50, -50, -40, -40, -30,
    -20, -30, -30, -40, -40, -30, -30, -20,
    -10, -20, -20, -20, -20, -20, -20, -10,
     20,  20,   0,   0,   0,   0,  20,  20,
     20,  30,  10,   0,   0,  10,  30,  20,
];

#[rustfmt::skip]
static WHITE_KING_END_EVALUATION: [i8; 64] = [
    -50, -30, -30, -30, -30, -30, -30, -50,
    -30, -30,   0,   0,   0,   0, -30, -30,
    -30, -10,  20,  30,  30,  20, -10, -30,
    -30, -10,  30,  40,  40,  30, -10, -30,
    -30, -10,  30,  40,  40,  30, -10, -30,
    -30, -10,  20,  30,  30,  20, -10, -30,
    -30, -20, -10,   0,   0, -10, -20, -30,
    -50, -40, -30, -20, -20, -30, -40, -50,
];

#[rustfmt::skip]
static BLACK_KING_END_EVALUATION: [i8; 64] = [
    -50, -40, -30, -20, -20, -30, -40, -50,
    -30, -20, -10,   0,   0, -10, -20, -30,
    -30, -10,  20,  30,  30,  20, -10, -30,
    -30, -10,  30,  40,  40,  30, -10, -30,
    -30, -10,  30,  40,  40,  30, -10, -30,
    -30, -10,  20,  30,  30,  20, -10, -30,
    -30, -30,   0,   0,   0,   0, -30, -30,
    -50, -30, -30, -30, -30, -30, -30, -50,
];

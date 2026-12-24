use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, Position, fen::Fen, san::SanPlus};

use crate::types::{GameOver, ResultingGameState};

pub fn parse_position(fen: &str) -> Result<Chess, String> {
    let fen_obj = Fen::from_ascii(fen.as_bytes()).map_err(|e| e.to_string())?;
    fen_obj
        .into_position(CastlingMode::Standard)
        .map_err(|e| e.to_string())
}

pub fn position_to_fen(pos: &Chess) -> String {
    Fen::from_position(pos, EnPassantMode::Always).to_string()
}

pub fn game_over(pos: &Chess) -> Option<GameOver> {
    if pos.is_checkmate() {
        return match pos.turn() {
            Color::White => Some(GameOver::Black),
            Color::Black => Some(GameOver::White),
        };
    }
    if pos.is_stalemate() {
        return Some(GameOver::Stalemate);
    }
    if pos.is_insufficient_material() {
        return Some(GameOver::InsufficientMaterial);
    }
    if pos.halfmoves() >= 100 {
        return Some(GameOver::FiftyMoveRule);
    }
    None
}

pub fn get_resulting_game_states(pos: &Chess) -> Vec<ResultingGameState> {
    let legal_moves = pos.legal_moves();
    let mut moves = Vec::with_capacity(legal_moves.len());

    for mv in legal_moves {
        let uci_move = mv.to_uci(CastlingMode::Standard).to_string();
        let mut next = pos.clone();
        let san_move = SanPlus::from_move_and_play_unchecked(&mut next, mv).to_string();

        moves.push(ResultingGameState {
            uci_move,
            san_move,
            resulting_fen: position_to_fen(&next),
            game_over: game_over(&next),
        });
    }

    moves
}

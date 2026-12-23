use pleco::{Board, Player};
use shakmaty::{CastlingMode, Chess, fen::Fen, san::San, uci::UciMove};

use crate::types::{GameOver, ResultingGameState};

pub fn parse_board(fen: &str) -> Result<Board, String> {
    let board = Board::from_fen(fen).map_err(|e| format!("{e:?}"))?;
    parse_shakmaty_position(fen)?;
    Ok(board)
}

fn parse_shakmaty_position(fen: &str) -> Result<Chess, String> {
    let fen_obj = Fen::from_ascii(fen.as_bytes()).map_err(|e| e.to_string())?;
    fen_obj
        .into_position(CastlingMode::Standard)
        .map_err(|e| e.to_string())
}

pub fn game_over(board: &Board) -> Option<GameOver> {
    if board.stalemate() {
        return Some(GameOver::Stalemate);
    }
    if board.checkmate() {
        return match board.turn() {
            Player::White => Some(GameOver::Black),
            Player::Black => Some(GameOver::White),
        };
    }
    None
}

pub fn get_resulting_game_states(board: &mut Board) -> Result<Vec<ResultingGameState>, String> {
    let legal_moves = board.generate_moves();
    let mut moves = Vec::with_capacity(legal_moves.len());

    if legal_moves.is_empty() {
        return Ok(moves);
    }

    let position = parse_shakmaty_position(&board.fen())?;

    for mv in legal_moves.iter() {
        let uci_move = mv.stringify();
        let san_move = move_to_san(&position, &uci_move)?;

        board.apply_move(*mv);
        moves.push(ResultingGameState {
            uci_move,
            san_move,
            resulting_fen: board.fen(),
            game_over: game_over(board),
        });
        board.undo_move();
    }

    Ok(moves)
}

pub fn move_to_san(position: &Chess, uci_move: &str) -> Result<String, String> {
    let uci = UciMove::from_ascii(uci_move.as_bytes()).map_err(|e| e.to_string())?;
    let mv = uci.to_move(position).map_err(|e| e.to_string())?;
    Ok(San::from_move(position, mv).to_string())
}

pub fn uci_to_san(fen: &str, uci_move: &str) -> Result<String, String> {
    let position = parse_shakmaty_position(fen)?;
    move_to_san(&position, uci_move)
}

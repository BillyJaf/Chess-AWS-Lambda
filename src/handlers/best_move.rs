use crate::{
    bot::engine::Engine,
    types::{BestMoveResponse, ResponseError},
    utils::{game_over, get_resulting_game_states},
};
use pleco::Board;

pub fn best_move(fen: &str) -> Result<BestMoveResponse, ResponseError> {
    let board = Board::from_fen(fen).map_err(|e| ResponseError {
        error: format!("{:?}", e),
    })?;

    let engine = Engine::new(board);

    match engine.best_move() {
        None => Err(ResponseError {
            error: String::from("No Legal Moves."),
        }),

        Some(best_move) => {
            let mut new_board = best_move.resulting_board;
            let resulting_legal_moves = get_resulting_game_states(&mut new_board);

            Ok(BestMoveResponse {
                game_over: game_over(&new_board),
                uci_move: best_move.uci_move,
                san_move: best_move.san_move,
                resulting_fen: new_board.fen(),
                resulting_legal_moves,
            })
        }
    }
}

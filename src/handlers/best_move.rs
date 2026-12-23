use crate::{
    bot::engine::Engine,
    types::{BestMoveResponse, ResponseError},
    utils::{game_over, get_resulting_game_states, parse_board},
};

pub fn best_move(fen: &str) -> Result<BestMoveResponse, ResponseError> {
    let board = parse_board(fen).map_err(|error| ResponseError { error })?;
    let engine = Engine::new(board);

    let Some(best_move) = engine
        .best_move()
        .map_err(|error| ResponseError { error })?
    else {
        return Err(ResponseError {
            error: String::from("No Legal Moves."),
        });
    };

    let mut new_board = best_move.resulting_board;
    let resulting_legal_moves =
        get_resulting_game_states(&mut new_board).map_err(|error| ResponseError { error })?;

    Ok(BestMoveResponse {
        game_over: game_over(&new_board),
        uci_move: best_move.uci_move,
        san_move: best_move.san_move,
        resulting_fen: new_board.fen(),
        resulting_legal_moves,
    })
}

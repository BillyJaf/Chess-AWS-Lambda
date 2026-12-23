use crate::{
    types::{LegalMoves, ResponseError},
    utils::{game_over, get_resulting_game_states, parse_board},
};

pub fn legal_moves(fen: &str) -> Result<LegalMoves, ResponseError> {
    let mut board = parse_board(fen).map_err(|error| ResponseError { error })?;
    let legal_moves =
        get_resulting_game_states(&mut board).map_err(|error| ResponseError { error })?;

    Ok(LegalMoves {
        game_over: game_over(&board),
        legal_moves,
    })
}

use crate::{
    types::{LegalMoves, ResponseError},
    utils::{game_over, get_resulting_game_states, parse_position},
};

pub fn legal_moves(fen: &str) -> Result<LegalMoves, ResponseError> {
    let position = parse_position(fen).map_err(|error| ResponseError { error })?;
    let legal_moves = get_resulting_game_states(&position);

    Ok(LegalMoves {
        game_over: game_over(&position),
        legal_moves,
    })
}

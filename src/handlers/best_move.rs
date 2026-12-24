use crate::{
    bot::engine::Engine,
    types::{BestMoveResponse, BotModel, ResponseError},
    utils::{game_over, get_resulting_game_states, parse_position, position_to_fen},
};

pub fn best_move(fen: &str, model: BotModel) -> Result<BestMoveResponse, ResponseError> {
    let position = parse_position(fen).map_err(|error| ResponseError { error })?;
    let engine = Engine::new(position, model);

    let Some(best_move) = engine.best_move() else {
        return Err(ResponseError {
            error: String::from("No Legal Moves."),
        });
    };

    let new_position = best_move.resulting_position;
    let resulting_legal_moves = get_resulting_game_states(&new_position);

    Ok(BestMoveResponse {
        game_over: game_over(&new_position),
        uci_move: best_move.uci_move,
        san_move: best_move.san_move,
        resulting_fen: position_to_fen(&new_position),
        resulting_legal_moves,
    })
}

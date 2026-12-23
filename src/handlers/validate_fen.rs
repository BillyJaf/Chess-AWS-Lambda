use crate::{types::ValidateFenResponse, utils::parse_board};

pub fn validate_fen(fen: &str) -> ValidateFenResponse {
    match parse_board(fen) {
        Ok(_) => ValidateFenResponse {
            valid: true,
            error: None,
        },
        Err(error) => ValidateFenResponse {
            valid: false,
            error: Some(error),
        },
    }
}

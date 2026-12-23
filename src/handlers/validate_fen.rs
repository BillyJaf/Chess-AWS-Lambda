use crate::{types::ValidateFenResponse, utils::parse_position};

pub fn validate_fen(fen: &str) -> ValidateFenResponse {
    match parse_position(fen) {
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

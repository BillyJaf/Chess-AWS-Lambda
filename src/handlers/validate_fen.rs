use pleco::Board;

use crate::types::{ResponseError, ValidateFenResponse};

pub fn validate_fen(fen: &str) -> Result<ValidateFenResponse, ResponseError> {
    match Board::from_fen(fen) {
        Ok(_) => Ok(ValidateFenResponse {
            valid: true,
            error: None,
        }),
        Err(e) => {
            let error = format!("{:?}", e);
            Ok(ValidateFenResponse {
                valid: false,
                error: Some(error),
            })
        }
    }
}

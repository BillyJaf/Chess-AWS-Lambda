use serde::{Deserialize, Serialize};
use shakmaty::{Chess, Move};

/// Represents a search evaluation score along with the root candidate move that produced it.
#[derive(Debug, Eq, Clone, Copy, PartialEq)]
pub struct MoveGenerationData {
    pub evaluation: i32,
    pub chess_move: Option<Move>,
}

impl MoveGenerationData {
    pub fn worst_evaluation() -> Self {
        Self {
            evaluation: i32::MIN,
            chess_move: None,
        }
    }

    pub fn best_evaluation() -> Self {
        Self {
            evaluation: i32::MAX,
            chess_move: None,
        }
    }
}

pub struct BestMove {
    pub uci_move: String,
    pub san_move: String,
    pub resulting_position: Chess,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum GameOver {
    White,
    Black,
    Stalemate,
    InsufficientMaterial,
    FiftyMoveRule,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ResultingGameState {
    pub uci_move: String,
    pub san_move: String,
    pub resulting_fen: String,
    pub game_over: Option<GameOver>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct BestMoveResponse {
    pub game_over: Option<GameOver>,
    pub uci_move: String,
    pub san_move: String,
    pub resulting_fen: String,
    pub resulting_legal_moves: Vec<ResultingGameState>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct HealthResponse {
    pub status: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct LegalMoves {
    pub game_over: Option<GameOver>,
    pub legal_moves: Vec<ResultingGameState>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ValidateFenResponse {
    pub valid: bool,
    pub error: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ResponseError {
    pub error: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BotModel {
    Beginner,
    Intermediate,
    Advanced,
}

#[derive(Deserialize)]
pub struct FenInput {
    pub fen: String,
}

#[derive(Deserialize)]
pub struct BestMoveInput {
    pub fen: String,
    pub model: BotModel,
}

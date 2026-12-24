use std::cmp::Ordering;

use serde::{Deserialize, Serialize};
use shakmaty::{Chess, Move};

/// Represents an evaluation score along with its height in the game tree.
/// Height refers to the number of levels a node is from the deepest leaf.
///
/// - `evaluation` is the evaluation score.
/// - `height` is the height of the node in the search tree.
/// - `chess_move` is the best move to make after consideration.
#[derive(Debug, Eq, Clone, Copy, PartialEq)]
pub struct MoveGenerationData {
    pub evaluation: i32,
    pub height: u8,
    pub chess_move: Option<Move>,
}

impl MoveGenerationData {
    pub fn worst_evaluation() -> Self {
        Self {
            evaluation: i32::MIN,
            height: u8::MAX,
            chess_move: None,
        }
    }

    pub fn best_evaluation() -> Self {
        Self {
            evaluation: i32::MAX,
            height: u8::MAX,
            chess_move: None,
        }
    }
}

/// Order first by the evaluation.
/// If the evaluations are equal, break ties by height so winning lines prefer
/// faster mates (higher height) and losing lines delay mate (lower height).
impl Ord for MoveGenerationData {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.evaluation.cmp(&other.evaluation) {
            Ordering::Equal if self.evaluation < 0 => other.height.cmp(&self.height),
            Ordering::Equal => self.height.cmp(&other.height),
            ord => ord,
        }
    }
}

impl PartialOrd for MoveGenerationData {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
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

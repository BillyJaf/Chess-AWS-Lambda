use shakmaty::{CastlingMode, Chess, Move, Position, san::SanPlus};

use crate::{
    bot::heuristics::{heuristic, is_game_over},
    types::{BestMove, MoveGenerationData},
};

const DEFAULT_SEARCH_DEPTH: u8 = 4;

pub struct Engine {
    position: Chess,
    search_depth: u8,
}

impl Engine {
    pub fn new(position: Chess) -> Self {
        Self {
            position,
            search_depth: DEFAULT_SEARCH_DEPTH,
        }
    }

    pub fn best_move(&self) -> Option<BestMove> {
        if is_game_over(&self.position) {
            return None;
        }

        let move_gen = self.search(&self.position, None, self.search_depth, i32::MIN, i32::MAX);
        let mv = move_gen.chess_move?;

        let uci_move = mv.to_uci(CastlingMode::Standard).to_string();
        let mut resulting_position = self.position.clone();
        let san_move =
            SanPlus::from_move_and_play_unchecked(&mut resulting_position, mv).to_string();

        Some(BestMove {
            uci_move,
            san_move,
            resulting_position,
        })
    }

    fn search(
        &self,
        pos: &Chess,
        move_made: Option<Move>,
        node_height: u8,
        mut alpha: i32,
        mut beta: i32,
    ) -> MoveGenerationData {
        let bot_colour = self.position.turn();

        if node_height == 0 {
            return MoveGenerationData {
                evaluation: heuristic(pos, bot_colour),
                height: 0,
                chess_move: move_made,
            };
        }

        let legal_moves = pos.legal_moves();

        if legal_moves.is_empty() {
            return MoveGenerationData {
                evaluation: heuristic(pos, bot_colour),
                height: node_height,
                chess_move: move_made,
            };
        }

        // If it is the bot's move, we pass up the maximum score, otherwise we pass up the minimum:
        if bot_colour == pos.turn() {
            let mut value = MoveGenerationData::worst_evaluation();

            for mv in legal_moves {
                let mut next = pos.clone();
                next.play_unchecked(mv);

                // We only want to propagate the moves from the original vector of legal_moves.
                // If we are at the first iteration, we propagate the move we just made.
                // If not, then we propagate our parent's move.
                let next_move = if node_height == self.search_depth {
                    Some(mv)
                } else {
                    move_made
                };

                value = std::cmp::max(
                    value,
                    self.search(&next, next_move, node_height - 1, alpha, beta),
                );

                if value.evaluation > beta {
                    break;
                }

                alpha = i32::max(alpha, value.evaluation);
            }
            value
        } else {
            let mut value = MoveGenerationData::best_evaluation();

            for mv in legal_moves {
                let mut next = pos.clone();
                next.play_unchecked(mv);

                // We only want to propagate the moves from the original vector of legal_moves.
                // If we are at the first iteration, we propagate the move we just made.
                // If not, then we propagate our parent's move.
                let next_move = if node_height == self.search_depth {
                    Some(mv)
                } else {
                    move_made
                };

                value = std::cmp::min(
                    value,
                    self.search(&next, next_move, node_height - 1, alpha, beta),
                );

                if value.evaluation < alpha {
                    break;
                }

                beta = i32::min(beta, value.evaluation);
            }
            value
        }
    }
}

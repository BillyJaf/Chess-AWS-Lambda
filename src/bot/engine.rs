use shakmaty::{CastlingMode, Chess, Move, Position, san::SanPlus};

use crate::{
    bot::heuristics::heuristic,
    types::{BestMove, BotModel, MoveGenerationData},
    utils::game_over,
};

const BEGINNER_DEPTH: u8 = 2;
const INTERMEDIATE_DEPTH: u8 = 4;
const ADVANCED_DEPTH: u8 = 6;
const HALFMOVE_MAX: u32 = 100;

pub struct Engine {
    position: Chess,
    model: BotModel,
}

impl Engine {
    pub fn new(position: Chess, model: BotModel) -> Self {
        Self { position, model }
    }

    pub fn best_move(&self) -> Option<BestMove> {
        if game_over(&self.position).is_some() {
            return None;
        }

        let mv = match self.model {
            BotModel::Beginner => self.beginner_move(),
            BotModel::Intermediate => self.intermediate_move(),
            BotModel::Advanced => self.advanced_move(),
        }?;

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

    fn beginner_move(&self) -> Option<Move> {
        self.alpha_beta_search(BEGINNER_DEPTH)
    }

    fn intermediate_move(&self) -> Option<Move> {
        self.alpha_beta_search(INTERMEDIATE_DEPTH)
    }

    fn advanced_move(&self) -> Option<Move> {
        self.alpha_beta_search(ADVANCED_DEPTH)
    }

    fn alpha_beta_search(&self, depth: u8) -> Option<Move> {
        self.search(&self.position, None, depth, 0, i32::MIN, i32::MAX)
            .chess_move
    }

    fn search(
        &self,
        pos: &Chess,
        move_made: Option<Move>,
        depth_remaining: u8,
        ply: u8,
        mut alpha: i32,
        mut beta: i32,
    ) -> MoveGenerationData {
        let bot_colour = self.position.turn();

        if depth_remaining == 0 || pos.is_insufficient_material() || pos.halfmoves() >= HALFMOVE_MAX
        {
            return MoveGenerationData {
                evaluation: heuristic(pos, bot_colour, ply),
                chess_move: move_made,
            };
        }

        let legal_moves = pos.legal_moves();

        if legal_moves.is_empty() {
            return MoveGenerationData {
                evaluation: heuristic(pos, bot_colour, ply),
                chess_move: move_made,
            };
        }

        // If it is the bot's move, we pass up the maximum score, otherwise we pass up the minimum:
        if bot_colour == pos.turn() {
            let mut value = MoveGenerationData::worst_evaluation();

            for mv in legal_moves {
                let mut next = pos.clone();
                next.play_unchecked(mv);

                // Propagate only moves from the root list of legal moves.
                let next_move = if ply == 0 { Some(mv) } else { move_made };

                let candidate =
                    self.search(&next, next_move, depth_remaining - 1, ply + 1, alpha, beta);
                if candidate.evaluation > value.evaluation {
                    value = candidate;
                }

                if value.evaluation >= beta {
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

                let candidate =
                    self.search(&next, move_made, depth_remaining - 1, ply + 1, alpha, beta);
                if candidate.evaluation < value.evaluation {
                    value = candidate;
                }

                if value.evaluation <= alpha {
                    break;
                }

                beta = i32::min(beta, value.evaluation);
            }
            value
        }
    }
}

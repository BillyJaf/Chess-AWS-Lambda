use chess_lambda::{
    bot::{
        engine::Engine,
        heuristics::{DRAW_SCORE, LOSS_SCORE, WIN_SCORE, heuristic},
    },
    types::{BotModel, GameOver, MoveGenerationData},
    utils::{game_over, parse_position},
};
use shakmaty::{Chess, Color, Position};

#[test]
fn start_position_heuristic_is_symmetric() {
    let start = Chess::default();
    assert_eq!(heuristic(&start, Color::White), DRAW_SCORE);
    assert_eq!(heuristic(&start, Color::Black), DRAW_SCORE);
}

#[test]
fn material_advantage_flips_sign_by_bot_colour() {
    let pos = parse_position("4k3/8/8/8/8/8/3Q4/4K3 w - - 0 1").unwrap();
    let white_score = heuristic(&pos, Color::White);
    let black_score = heuristic(&pos, Color::Black);

    assert!(white_score > DRAW_SCORE);
    assert_eq!(black_score, -white_score);
}

#[test]
fn terminal_positions_have_expected_scores() {
    // Fool's mate: White is checkmated.
    let checkmate =
        parse_position("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
    assert_eq!(game_over(&checkmate), Some(GameOver::Black));
    assert_eq!(heuristic(&checkmate, Color::White), LOSS_SCORE);
    assert_eq!(heuristic(&checkmate, Color::Black), WIN_SCORE);

    // Stalemate: Black to move with no legal moves.
    let stalemate = parse_position("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(game_over(&stalemate), Some(GameOver::Stalemate));
    assert_eq!(heuristic(&stalemate, Color::White), DRAW_SCORE);
    assert_eq!(heuristic(&stalemate, Color::Black), DRAW_SCORE);
}

#[test]
fn move_ordering_prefers_faster_win_and_slower_loss() {
    let fast_win = MoveGenerationData {
        evaluation: WIN_SCORE,
        height: 3,
        chess_move: None,
    };
    let slow_win = MoveGenerationData {
        evaluation: WIN_SCORE,
        height: 1,
        chess_move: None,
    };
    assert!(fast_win > slow_win);

    let fast_loss = MoveGenerationData {
        evaluation: LOSS_SCORE,
        height: 3,
        chess_move: None,
    };
    let slow_loss = MoveGenerationData {
        evaluation: LOSS_SCORE,
        height: 1,
        chess_move: None,
    };
    assert!(slow_loss > fast_loss);

    assert!(MoveGenerationData::worst_evaluation() < fast_loss);
    assert!(fast_win < MoveGenerationData::best_evaluation());
}

#[test]
fn engine_finds_mate_in_one_across_all_models() {
    let fen = "6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1";

    for model in [
        BotModel::Beginner,
        BotModel::Intermediate,
        BotModel::Advanced,
    ] {
        let pos = parse_position(fen).unwrap();
        let best = Engine::new(pos, model)
            .best_move()
            .expect("expected a legal move");

        assert_eq!(best.uci_move, "a1a8");
        assert_eq!(best.san_move, "Ra8#");
        assert!(best.resulting_position.is_checkmate());
    }
}

#[test]
fn engine_finds_mate_in_two() {
    // 1. Qxe8+ Rxe8 2. Rxe8#
    let pos = parse_position("r3r1k1/5ppp/8/8/8/8/4Q3/4R1K1 w - - 0 1").unwrap();
    let first = Engine::new(pos, BotModel::Intermediate)
        .best_move()
        .expect("expected a legal move");
    assert_eq!(first.uci_move, "e2e8");
    assert_eq!(first.san_move, "Qxe8+");

    let replies = first.resulting_position.legal_moves();
    assert_eq!(replies.len(), 1);

    let mut after_reply = first.resulting_position.clone();
    after_reply.play_unchecked(replies[0]);

    let second = Engine::new(after_reply, BotModel::Intermediate)
        .best_move()
        .expect("expected mating move");
    assert_eq!(second.uci_move, "e1e8");
    assert_eq!(second.san_move, "Rxe8#");
    assert!(second.resulting_position.is_checkmate());
}

#[test]
fn engine_returns_none_when_game_is_over() {
    let checkmate =
        parse_position("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
    assert!(
        Engine::new(checkmate, BotModel::Intermediate)
            .best_move()
            .is_none()
    );

    let stalemate = parse_position("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert!(
        Engine::new(stalemate, BotModel::Intermediate)
            .best_move()
            .is_none()
    );
}
